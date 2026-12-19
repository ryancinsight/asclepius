//! Measures the public thermal history paths using preallocated fixtures.

use std::{hint::black_box, time::Instant};

use aequitas::systems::si::quantities::{
    MolarEnergy, MolarHeatCapacity, ReciprocalTime, ThermodynamicTemperature, Time,
};
use asclepius::{
    BiologicalResponse, DamageIntegral, EquivalentExposure,
    response::thermal::{ArrheniusDamage, Cem43, TemperatureHistory, TemperatureSamples},
};
use eunomia::{RealField, UnitScalar};

const SAMPLES_PER_BATCH: usize = 1 << 20;
const BATCHES: usize = 9;

fn measure<T>(scalar: &str, samples: usize, path: &str, mut evaluate: impl FnMut() -> T) {
    let iterations = SAMPLES_PER_BATCH / samples;
    for _ in 0..iterations {
        black_box(evaluate());
    }

    for batch in 0..BATCHES {
        let start = Instant::now();
        for _ in 0..iterations {
            black_box(evaluate());
        }
        let nanoseconds_per_sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(1 << 20);
        println!("{scalar},{samples},{path},{batch},{nanoseconds_per_sample:.4}");
    }
}

fn measure_histories<T: RealField + UnitScalar>(scalar: &str, samples: usize) {
    let cem = Cem43::<T>::canonical();
    let damage = ArrheniusDamage::with_gas_constant(
        ReciprocalTime::from_base(T::from_f64(1_000.0)),
        MolarEnergy::from_base(T::from_f64(20_000.0)),
        MolarHeatCapacity::from_base(T::from_f64(8.0)),
    )
    .expect("positive benchmark parameters");
    // Synthetic unit-bearing observations exercise both sides of the CEM43
    // reference and a wide range of fractional exponents. Samples span 4 K
    // below the reference to just under 8 K above it.
    let offsets: Vec<_> = (-32_i32..64).cycle().take(samples).collect();
    let to_temperature = |&offset| {
        ThermodynamicTemperature::from_base(
            cem.reference().into_base() + T::from_f64(f64::from(offset) / 8.0),
        )
    };
    let temperatures: Vec<_> = offsets.iter().map(to_temperature).collect();
    let step = Time::from_base(T::from_f64(0.125));
    let borrowed = TemperatureHistory::new(&temperatures, step).expect("positive time step");
    let stream = || {
        TemperatureSamples::new(black_box(&offsets).iter().map(to_temperature), step)
            .expect("positive time step")
    };
    let mut exposures = vec![EquivalentExposure::zero(); samples];
    let mut damages = vec![DamageIntegral::zero(); samples];

    measure(scalar, samples, "cem_borrowed_final", || {
        cem.evaluate(black_box(borrowed))
            .expect("valid observation")
    });
    measure(scalar, samples, "arrhenius_borrowed_final", || {
        damage
            .evaluate(black_box(borrowed))
            .expect("valid observation")
    });
    measure(scalar, samples, "cem_streamed_cumulative", || {
        cem.cumulative_into(stream(), black_box(&mut exposures))
            .expect("valid observation");
        black_box(&exposures);
    });
    measure(scalar, samples, "arrhenius_streamed_cumulative", || {
        damage
            .cumulative_into(stream(), black_box(&mut damages))
            .expect("valid observation");
        black_box(&damages);
    });
}

fn main() {
    println!("scalar,samples,path,batch,ns_per_sample");
    for samples in [512, 32_768] {
        measure_histories::<f32>("f32", samples);
        measure_histories::<f64>("f64", samples);
    }
}
