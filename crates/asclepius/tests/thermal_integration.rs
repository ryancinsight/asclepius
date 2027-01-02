//! Public contracts of uniform thermal sampling and caller-owned output.

use aequitas::systems::si::quantities::{
    MolarEnergy, MolarHeatCapacity, ReciprocalTime, ThermodynamicTemperature, Time,
};
use asclepius::{
    BiologicalResponse, DamageIntegral, EquivalentExposure, ResponseError, ValueConstraint,
    ValueKind,
    response::thermal::{ArrheniusDamage, Cem43, TemperatureHistory, TemperatureSamples},
};
use eunomia::{NumericElement, RealField, UnitScalar};
use proptest::prelude::*;
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

fn traced(body: impl FnOnce()) {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, body);
}

fn arrhenius<T: RealField>(frequency: T, energy: T) -> ArrheniusDamage<T> {
    ArrheniusDamage::with_gas_constant(
        ReciprocalTime::from_base(frequency),
        MolarEnergy::from_base(energy),
        MolarHeatCapacity::from_base(<T as NumericElement>::ONE),
    )
    .expect("positive kinetic parameters")
}

fn check_prefixes<T: RealField + UnitScalar>(offsets: &[i16], step: u8) {
    let (cem, damage, temperatures, step) = info_span!("arrange").in_scope(|| {
        let cem = Cem43::<T>::canonical();
        let kelvin = cem.reference().into_base();
        let temperatures = offsets
            .iter()
            .map(|&offset| {
                ThermodynamicTemperature::from_base(kelvin + T::from_f64(f64::from(offset) / 8.0))
            })
            .collect::<Vec<_>>();
        let step = Time::from_base(T::from_f64(f64::from(step) / 8.0));
        (
            cem,
            arrhenius(T::from_f64(32.0), T::from_f64(1140.0)),
            temperatures,
            step,
        )
    });

    let (exposures, damages, total_exposure, total_damage) = info_span!("act").in_scope(|| {
        let history = TemperatureHistory::new(&temperatures, step).expect("positive step");
        let stream =
            TemperatureSamples::new(temperatures.iter().copied(), step).expect("valid stream");
        let mut exposures = vec![EquivalentExposure::zero(); temperatures.len()];
        let mut damages = vec![DamageIntegral::zero(); temperatures.len()];
        cem.cumulative_into(stream.clone(), &mut exposures)
            .expect("valid exposure history");
        damage
            .cumulative_into(stream, &mut damages)
            .expect("valid damage history");
        (
            exposures,
            damages,
            cem.evaluate(history).expect("valid exposure history"),
            damage.evaluate(history).expect("valid damage history"),
        )
    });

    info_span!("assert").in_scope(|| {
        // Independent reference: the law's own single-step increments summed
        // in binary64. At most 129 terms keep its relative error below
        // 129 * 2^-53, so for both scalars a compensated prefix must lie
        // within `(1 + n) eps_T` of it (2u from compensation plus the
        // reference's own bound, which is negligible for binary32).
        let tolerance = T::EPSILON.to_f64() * (1.0 + count_f64(temperatures.len()));
        let mut exposure = 0.0_f64;
        let mut accumulated_damage = 0.0_f64;
        let mut previous = (<T as NumericElement>::ZERO, <T as NumericElement>::ZERO);
        for ((&temperature, actual_exposure), actual_damage) in
            temperatures.iter().zip(exposures).zip(damages)
        {
            exposure += cem
                .increment(temperature, step)
                .expect("valid increment")
                .get()
                .into_base()
                .to_f64();
            accumulated_damage += damage
                .increment(temperature, step)
                .expect("valid increment")
                .get()
                .to_f64();
            let actual = (actual_exposure.get().into_base(), actual_damage.get());
            assert!((actual.0.to_f64() - exposure).abs() <= tolerance * exposure);
            assert!(
                (actual.1.to_f64() - accumulated_damage).abs() <= tolerance * accumulated_damage
            );
            assert!(
                actual.0 >= previous.0 && actual.1 >= previous.1,
                "monotone prefixes"
            );
            previous = actual;
        }
        // The final value is the last written prefix for borrowed and streamed
        // observations alike: one kernel, one rounding sequence.
        assert_eq!(total_exposure.get().into_base(), previous.0);
        assert_eq!(total_damage.get(), previous.1);
    });
}

fn count_f64(count: usize) -> f64 {
    f64::from(u32::try_from(count).expect("short fixture"))
}

proptest! {
    #[test]
    fn cumulative_storage_writes_monotone_compensated_prefixes(
        offsets in prop::collection::vec(-32_i16..=48, 1..=129),
        step in 1_u8..=64
    ) {
        traced(|| {
            check_prefixes::<f32>(&offsets, step);
            check_prefixes::<f64>(&offsets, step);
        });
    }
}

fn assert_invalid_observation(error: ResponseError<f64>) {
    match error {
        ResponseError::InvalidObservation { index, source } => {
            assert_eq!(index, 1);
            assert_eq!(source.kind(), ValueKind::Temperature);
            assert_eq!(source.constraint(), ValueConstraint::FinitePositive);
            assert!(source.value().is_nan());
        }
        other => panic!("expected the first invalid sample, got {other:?}"),
    }
}

#[test]
fn thermal_errors_preserve_only_the_completed_output_prefix() {
    traced(|| {
        let (samples, cem, damage, step, exposure_marker, damage_marker) = info_span!("arrange")
            .in_scope(|| {
                let cem = Cem43::<f64>::canonical();
                (
                    [
                        cem.reference(),
                        ThermodynamicTemperature::from_base(f64::NAN),
                        cem.reference(),
                    ],
                    cem,
                    arrhenius(3.0, 1000.0),
                    Time::from_base(2.0),
                    EquivalentExposure::new(Time::from_base(9.0)).expect("valid prior exposure"),
                    DamageIntegral::new(9.0).expect("valid prior damage"),
                )
            });
        let (exposures, damages, errors) = info_span!("act").in_scope(|| {
            let history = TemperatureHistory::new(&samples, step).expect("positive step");
            let mut exposures = [exposure_marker; 3];
            let mut damages = [damage_marker; 3];
            let errors = [
                cem.cumulative_into(history, &mut exposures)
                    .expect_err("NaN sample"),
                damage
                    .cumulative_into(history, &mut damages)
                    .expect_err("NaN sample"),
            ];
            (exposures, damages, errors)
        });
        info_span!("assert").in_scope(|| {
            errors.into_iter().for_each(assert_invalid_observation);
            assert_eq!(exposures[0].get().into_base().to_bits(), 2.0_f64.to_bits());
            assert_eq!(
                damages[0],
                damage.increment(samples[0], step).expect("valid prefix")
            );
            assert_eq!(exposures[1..], [exposure_marker; 2]);
            assert_eq!(damages[1..], [damage_marker; 2]);
        });
    });
}

#[test]
fn overflowing_thermal_sums_preserve_the_last_finite_prefix() {
    traced(|| {
        let (cem, damage) = info_span!("arrange")
            .in_scope(|| (Cem43::<f64>::canonical(), arrhenius(f64::MAX / 2.0, 1.0)));
        let (exposures, damages, errors) = info_span!("act").in_scope(|| {
            let mut exposures = [EquivalentExposure::zero(); 2];
            let mut damages = [DamageIntegral::zero(); 2];
            // At reference the rate is 1. For the damage case, each increment
            // is MAX * 2/e. Since 2 < e < 4, each term fits but its sum overflows.
            let temperatures = [cem.reference(); 2];
            let cem_history = TemperatureHistory::new(&temperatures, Time::from_base(f64::MAX))
                .expect("positive step");
            let temperatures = [ThermodynamicTemperature::from_base(1.0); 2];
            let damage_history = TemperatureHistory::new(&temperatures, Time::from_base(4.0))
                .expect("positive step");
            let errors = [
                cem.cumulative_into(cem_history, &mut exposures)
                    .expect_err("exposure overflows"),
                damage
                    .cumulative_into(damage_history, &mut damages)
                    .expect_err("damage overflows"),
            ];
            (exposures, damages, errors)
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(
                errors,
                [ValueKind::EquivalentExposure, ValueKind::DamageIntegral].map(|kind| {
                    ResponseError::NonFiniteResult {
                        kind,
                        value: f64::INFINITY,
                    }
                })
            );
            assert_eq!(exposures[0].get().into_base().to_bits(), f64::MAX.to_bits());
            assert_eq!(
                damages[0],
                damage
                    .increment(
                        ThermodynamicTemperature::from_base(1.0),
                        Time::from_base(4.0)
                    )
                    .expect("one increment is finite")
            );
            assert_eq!(exposures[1], EquivalentExposure::zero());
            assert_eq!(damages[1], DamageIntegral::zero());
        });
    });
}

#[test]
fn block_closing_cem43_overflow_reports_infinity_not_stale_max_or_nan() {
    fn assert_overflow<T: RealField + UnitScalar>(hot: T, warm: T, cold: T, max: T, inf: T) {
        let cem = Cem43::<T>::canonical();
        // Block 1 contributes T::MAX; block 2 leaves a negative Kahan correction
        // just under half an ulp of T::MAX; block 3 pushes blocks.total() past
        // T::MAX while base + block still rounds down to finite T::MAX; block 4
        // closes cleanly and must report +inf rather than stale T::MAX or NaN.
        let mut samples = [ThermodynamicTemperature::from_base(cold); 33];
        samples[0] = ThermodynamicTemperature::from_base(hot);
        samples[8] = ThermodynamicTemperature::from_base(warm);
        samples[16] = ThermodynamicTemperature::from_base(warm);
        samples[24] = ThermodynamicTemperature::from_base(warm);
        let step = Time::from_base(max);
        for len in [32, 33] {
            let history = TemperatureHistory::new(&samples[..len], step).expect("positive step");
            let error = cem.evaluate(history).expect_err("sum overflows");
            assert_eq!(
                error,
                ResponseError::NonFiniteResult {
                    kind: ValueKind::EquivalentExposure,
                    value: inf,
                },
                "len={len}"
            );
        }
    }

    assert_overflow::<f32>(316.15, 303.65, 1.0, f32::MAX, f32::INFINITY);
    assert_overflow::<f64>(316.15, 288.65, 1.0, f64::MAX, f64::INFINITY);
}
