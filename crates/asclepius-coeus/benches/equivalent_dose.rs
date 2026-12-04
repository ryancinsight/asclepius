//! Release-mode throughput and allocation measurements for the gEUD tape.

use std::{hint::black_box, time::Instant};

use aequitas::systems::si::quantities::AbsorbedDose;
use asclepius::{
    BiologicalResponse, VolumeEffect, response::radiation::GeneralizedEquivalentUniformDose,
};
use asclepius_coeus::response::radiation::generalized_equivalent_uniform_dose;
use coeus_autograd::Var;
use coeus_core::{
    CpuAddressableStorage, CpuAddressableStorageMut, MoiraiBackend, SequentialBackend,
};
use coeus_ops::BackendOps;
use coeus_tensor::Tensor;
use mnemosyne::counting::{CountingAllocator, measure};

#[global_allocator]
static ALLOCATOR: CountingAllocator<std::alloc::System> =
    CountingAllocator::new(std::alloc::System);

fn evaluate<B>(doses: &Var<f64, B>, exponent: VolumeEffect<f64>, backward: bool) -> f64
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    let result = generalized_equivalent_uniform_dose(black_box(doses), black_box(exponent))
        .expect("positive dose history");
    if backward {
        result.backward().expect("tracked result");
        let gradient = doses.grad().expect("tracked input");
        black_box(gradient.as_slice());
        doses.zero_grad().expect("gradients are writable");
    }
    result.tensor.as_slice()[0]
}

fn benchmark<B>(backend: &str, samples: usize)
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    let fixture: Vec<_> = (0_u32..129)
        .map(|offset| 30.0 + f64::from(offset) * 0.25)
        .cycle()
        .take(samples)
        .collect();
    let exponent = VolumeEffect::new(2.5).expect("nonzero exponent");
    let iterations = 131_072 / samples;

    for (mode, backward) in [("forward", false), ("forward_and_backward", true)] {
        let tensor = Tensor::<f64, B>::from_slice([samples], &fixture).expect("matching shape");
        let doses = Var::new(tensor, backward).expect("benchmark input");
        for _ in 0..iterations {
            black_box(evaluate(&doses, exponent, backward));
        }

        let (_, allocation) = measure(|| black_box(evaluate(&doses, exponent, backward)));
        let operations = allocation.allocations + allocation.reallocations;
        for batch in 0..7 {
            let start = Instant::now();
            for _ in 0..iterations {
                black_box(evaluate(&doses, exponent, backward));
            }
            let time = start.elapsed().as_secs_f64() * 1e9 / 131_072.0;
            println!(
                "{backend},{samples},{mode},{batch},{time:.4},{operations},{}",
                allocation.bytes_allocated,
            );
        }
    }
}

fn benchmark_core(samples: usize) {
    let doses: Vec<_> = (0_u32..129)
        .map(|offset| AbsorbedDose::from_base(30.0 + f64::from(offset) * 0.25))
        .cycle()
        .take(samples)
        .collect();
    let law = GeneralizedEquivalentUniformDose::new(VolumeEffect::new(2.5).expect("valid power"));
    let evaluate = || {
        law.evaluate(black_box(&doses))
            .expect("positive doses")
            .into_base()
    };
    let iterations = 131_072 / samples;
    for _ in 0..iterations {
        black_box(evaluate());
    }
    let (_, allocation) = measure(|| black_box(evaluate()));
    for batch in 0..7 {
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(evaluate());
        }
        let time = start.elapsed().as_secs_f64() * 1e9 / 131_072.0;
        println!(
            "core,{samples},forward,{batch},{time:.4},{},{}",
            allocation.allocations + allocation.reallocations,
            allocation.bytes_allocated,
        );
    }
}

fn main() {
    println!("backend,samples,mode,batch,ns_per_sample,alloc_ops,allocated_bytes");
    for samples in [512, 32_768] {
        benchmark_core(samples);
        benchmark::<SequentialBackend>("sequential", samples);
        benchmark::<MoiraiBackend>("moirai", samples);
    }
}
