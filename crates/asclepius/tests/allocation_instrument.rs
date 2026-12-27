//! Allocation-instrumentation windows.
//!
//! The measurement window counts allocations made by the calling thread
//! only. A process-wide counter is invalid here: libtest runs the test
//! body on a spawned thread while its main thread keeps inserting the
//! running test into its bookkeeping collections, and parallel tests
//! allocate concurrently, so a process-wide window occasionally absorbs
//! allocations unrelated to the response law under measurement. The
//! per-thread counter keeps both windows exact under the threaded
//! `cargo test` harness as well as under `cargo nextest run`, which
//! isolates every test into its own process anyway.

use aequitas::systems::si::{
    quantities::{
        AbsorbedDose, MolarEnergy, MolarHeatCapacity, ReciprocalTime, ThermodynamicTemperature,
        Time,
    },
    units::{DegreeCelsius, Second},
};
use asclepius::{
    BiologicalResponse, DamageIntegral, EquivalentExposure, Gamma50, Tissue,
    response::{
        radiation::LogisticControlProbability,
        thermal::{ArrheniusDamage, Cem43, TemperatureHistory, TemperatureSamples},
    },
};
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use mnemosyne::counting::{AllocationDelta, CountingAllocator, measure};
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

#[global_allocator]
static ALLOCATOR: CountingAllocator<std::alloc::System> =
    CountingAllocator::new(std::alloc::System);

#[test]
fn allocation_measurement_windows_are_free_of_foreign_allocations() {
    borrowed_tissue_window();
    lazy_temperature_window();
}

/// Borrowed tissue evaluation at the logistic midpoint: value-exact, name
/// borrowed in place, and no allocation, reallocation, or deallocation.
fn borrowed_tissue_window() {
    let model = LogisticControlProbability::new(
        AbsorbedDose::from_base(50.0_f64),
        Gamma50::new(0.2).expect("positive gamma50"),
    )
    .expect("positive midpoint");
    let name = "reference tissue";

    let ((tissue, response), delta) = measure(|| {
        let tissue = Tissue::borrowed(name, model);
        let response = tissue
            .evaluate(AbsorbedDose::from_base(50.0))
            .expect("valid midpoint");
        (tissue, response)
    });

    assert_eq!(response.get().to_bits(), 0.5_f64.to_bits());
    assert_eq!(tissue.name().as_ptr(), name.as_ptr());
    assert_eq!(delta, AllocationDelta::default(), "borrowed tissue window");
}

/// Lazily consumed Celsius temperature stream: single-step conversion and
/// the canonical CEM43 integral without allocating inside the window.
fn lazy_temperature_window() {
    let celsius = [42.0_f64, 43.0, 44.0];

    let (exposure, delta) = measure(|| {
        let observation = TemperatureSamples::new(
            celsius
                .iter()
                .copied()
                .map(ThermodynamicTemperature::from_affine_unit::<DegreeCelsius>),
            Time::from_unit::<Second>(60.0),
        )
        .expect("valid stream");
        Cem43::canonical()
            .evaluate_uniform(observation)
            .expect("valid temperature stream")
    });

    assert_eq!(exposure.get().into_base().to_bits(), 195.0_f64.to_bits());
    assert_eq!(delta, AllocationDelta::default(), "temperature window");
}

#[test]
fn thermal_integration_writes_caller_storage_without_allocating() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let (cem, damage, samples, step) = info_span!("arrange").in_scope(|| {
            let cem = Cem43::<f64>::canonical();
            let damage = ArrheniusDamage::with_gas_constant(
                ReciprocalTime::from_base(32.0),
                MolarEnergy::from_base(1000.0),
                MolarHeatCapacity::from_base(8.0),
            )
            .expect("positive kinetic parameters");
            let reference = cem.reference().into_base();
            let samples = [reference - 1.0, reference, reference + 1.0]
                .map(ThermodynamicTemperature::from_base);
            (cem, damage, samples, Time::from_base(4.0))
        });

        let ((exposures, damages, exposure, integral), delta) = info_span!("act").in_scope(|| {
            let mut exposures = [EquivalentExposure::zero(); 3];
            let mut damages = [DamageIntegral::zero(); 3];
            measure(|| {
                let history = TemperatureHistory::new(&samples, step).expect("positive step");
                let stream = || {
                    TemperatureSamples::new(samples.iter().copied(), step).expect("positive step")
                };
                cem.cumulative_into(stream(), &mut exposures)
                    .expect("valid exposure");
                damage
                    .cumulative_into(stream(), &mut damages)
                    .expect("valid damage");
                (
                    exposures,
                    damages,
                    cem.evaluate(history).expect("valid exposure"),
                    damage.evaluate(history).expect("valid damage"),
                )
            })
        });

        info_span!("assert").in_scope(|| {
            assert_eq!(
                exposures.map(|value| value.get().into_base().to_bits()),
                [1.0_f64, 5.0, 13.0].map(f64::to_bits)
            );
            assert_eq!(exposure, exposures[2]);
            let mut expected = 0.0;
            for (temperature, prefix) in samples.into_iter().zip(damages) {
                // Independent scalar evaluation of the finite rectangle sum.
                let term = 128.0 * (-125.0 / temperature.into_base()).exp();
                expected += term;
                assert!((prefix.get() - expected).abs() <= 8.0 * f64::EPSILON * expected);
            }
            assert_eq!(integral, damages[2]);
            assert_eq!(delta, AllocationDelta::default());
        });
    });
}

/// Allocations made by another thread inside this thread's window are not
/// counted. This is the oracle that the per-thread instrument can replace
/// the former one-test-per-process workaround: a process-global counter
/// (`stats_alloc`) would absorb the worker's allocation and fail.
#[test]
fn allocations_on_another_thread_are_not_counted() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        let (measure_started, worker_finished) =
            info_span!("arrange").in_scope(|| (AtomicBool::new(false), AtomicBool::new(false)));

        // Spawning and joining can allocate on the parent thread. Only the
        // acquire/release handshake runs inside its measurement window.
        thread::scope(|scope| {
            let worker = info_span!("arrange").in_scope(|| {
                scope.spawn(|| {
                    while !measure_started.load(Ordering::Acquire) {
                        thread::yield_now();
                    }
                    let ((), own) = measure(|| drop(black_box(Vec::<u8>::with_capacity(1024))));
                    worker_finished.store(true, Ordering::Release);
                    own
                })
            });

            let (observed, worker_delta) = info_span!("act").in_scope(|| {
                let ((), observed) = measure(|| {
                    measure_started.store(true, Ordering::Release);
                    while !worker_finished.load(Ordering::Acquire) {
                        thread::yield_now();
                    }
                });
                let worker_delta = worker.join().expect("the worker does not panic");
                (observed, worker_delta)
            });

            info_span!("assert").in_scope(|| {
                assert_eq!(observed, AllocationDelta::default(), "foreign thread zero");
                assert_eq!(
                    worker_delta,
                    AllocationDelta {
                        allocations: 1,
                        deallocations: 1,
                        bytes_allocated: 1024,
                        bytes_deallocated: 1024,
                        ..AllocationDelta::default()
                    }
                );
            });
        });
    });
}

#[test]
fn vascular_storage_is_constant_with_history_length() {
    use aequitas::systems::si::quantities::Dimensionless;
    use asclepius::response::vascular::{DoseIncrement, Segment, regional_flow};

    assert_eq!(size_of::<Segment<f64>>(), 5 * size_of::<f64>());
    assert_eq!(size_of::<Segment<f32>>(), 5 * size_of::<f32>());
    let weight = Dimensionless::from_base(1.0_f64);
    let ((), delta) = measure(|| {
        let tau = Time::from_base(720.0);
        let vessel = Segment::new(tau, Dimensionless::from_base(0.84)).expect("fixture");
        let mut region = [(vessel, weight); 8];
        let input = DoseIncrement::new(weight).expect("dose");
        for index in 0..4096 {
            let at = Time::from_base(f64::from(index));
            let slot = usize::try_from(index % 8).expect("bounded");
            region[slot].0.expose(at, input).expect("event");
            black_box(regional_flow(&region, at).expect("sample"));
        }
    });
    assert_eq!(delta, AllocationDelta::default());
}
