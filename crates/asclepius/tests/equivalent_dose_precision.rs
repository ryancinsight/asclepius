//! Independent numerical references for the gEUD power mean.

use aequitas::systems::si::quantities::AbsorbedDose;
use asclepius::{
    BiologicalResponse, ResponseError, ValueConstraint, ValueKind, VolumeEffect,
    response::radiation::GeneralizedEquivalentUniformDose,
};
use eunomia::{NumericElement, RealField};
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

fn traced(body: impl FnOnce()) {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, body);
}

fn near_zero_cases<T: RealField>(exponents: &[T]) {
    let (doses, models) = info_span!("arrange").in_scope(|| {
        (
            [T::from_f64(1.0), T::from_f64(4.0)].map(AbsorbedDose::from_base),
            exponents
                .iter()
                .flat_map(|&exponent| [exponent, -exponent])
                .map(|exponent| {
                    GeneralizedEquivalentUniformDose::new(
                        VolumeEffect::new(exponent).expect("nonzero finite exponent"),
                    )
                })
                .collect::<Vec<_>>(),
        )
    });
    let values = info_span!("act").in_scope(|| {
        models
            .iter()
            .map(|model| {
                model
                    .evaluate(&doses)
                    .expect("positive finite doses")
                    .into_base()
            })
            .collect::<Vec<_>>()
    });
    info_span!("assert").in_scope(|| {
        // For [1, 4], M_a = 2 exp(log(cosh(a ln 2))/a).
        // 0 <= log(cosh x) <= x^2/2 since tanh(x) <= x for x >= 0.
        // At these exponents the exact result rounds to 2. A bound of
        // eight epsilon accounts for log, exp and normalized arithmetic.
        let expected = T::from_f64(2.0);
        let bound = T::from_f64(8.0) * T::EPSILON * expected;
        for actual in values {
            assert!((actual - expected).abs() <= bound, "actual {actual:?}");
        }
    });
}

#[test]
fn opposite_exponents_near_zero_approach_the_same_geometric_mean() {
    traced(|| {
        let small = 2.0_f64.powi(-60);
        near_zero_cases(&[small, small.next_up(), f64::from_bits(1)]);
        let small = 2.0_f32.powi(-30);
        near_zero_cases(&[small, small.next_up(), f32::from_bits(1)]);
    });
}

#[test]
fn nonzero_exponents_keep_zero_dose_and_wide_dynamic_range_contracts() {
    traced(|| {
        let width = 1000;
        let (wide, mixed, zero, close, half, negative_half) =
            info_span!("arrange").in_scope(|| {
                let doses = |values: [f64; 2]| values.map(AbsorbedDose::from_base);
                let model = |exponent| {
                    GeneralizedEquivalentUniformDose::new(
                        VolumeEffect::new(exponent).expect("valid exponent"),
                    )
                };
                (
                    doses([2.0_f64.powi(-width), 2.0_f64.powi(width)]),
                    doses([0.0, 9.0]),
                    doses([0.0, 0.0]),
                    model(2.0_f64.powi(-80)),
                    model(0.5),
                    model(-0.5),
                )
            });
        let results = info_span!("act").in_scope(|| {
            [
                close.evaluate(&wide),
                half.evaluate(&mixed),
                negative_half.evaluate(&mixed),
                half.evaluate(&zero),
            ]
        });
        info_span!("assert").in_scope(|| {
            // The exact positive pair's centered logs are ±1000 ln 2.
            // The correction log is below |a| (1000 ln 2)^2/2. The
            // absolute error from native log work scales with that width.
            let spread = f64::from(width) * core::f64::consts::LN_2;
            let bound = 16.0 * f64::EPSILON * spread;
            let value = results[0].expect("wide positive pair").into_base();
            assert!((value - 1.0).abs() <= bound, "wide gEUD {value}");
            let mixed = results[1]
                .expect("zeros allowed at positive exponent")
                .into_base();
            assert!((mixed - 2.25).abs() <= 8.0 * f64::EPSILON * 2.25);
            let Err(ResponseError::InvalidObservation { index, source }) = results[2] else {
                panic!("negative exponent must reject the zero sample");
            };
            assert_eq!(index, 0);
            assert_eq!(source.kind(), ValueKind::AbsorbedDose);
            assert_eq!(source.constraint(), ValueConstraint::FinitePositive);
            assert_eq!(source.value().to_bits(), 0.0_f64.to_bits());
            assert_eq!(
                results[3]
                    .expect("all-zero positive domain")
                    .into_base()
                    .to_bits(),
                <f64 as NumericElement>::ZERO.to_bits()
            );
        });
    });
}

#[test]
fn normalization_routes_agree_with_the_independent_two_dose_mean() {
    traced(|| {
        let (doses, powers) = info_span!("arrange").in_scope(|| {
            (
                [1.0, 4.0].map(AbsorbedDose::from_base),
                [
                    1.0_f64.next_down(),
                    1.0,
                    1.0_f64.next_up(),
                    4.0_f64.next_down(),
                    4.0,
                    4.0_f64.next_up(),
                ],
            )
        });
        for a in powers.into_iter().flat_map(|a| [a, -a]) {
            let actual = info_span!("act").in_scope(|| {
                let exponent = VolumeEffect::new(a).expect("nonzero power");
                GeneralizedEquivalentUniformDose::new(exponent)
                    .evaluate(&doses)
                    .expect("positive doses")
                    .into_base()
            });
            info_span!("assert").in_scope(|| {
                // At |a| >= 1 - ulp the cosh/log formulation is
                // well-conditioned. This fixture uses at most two
                // summed weights and small logarithmic arguments.
                let expected = 2.0 * (((a * core::f64::consts::LN_2).cosh().ln()) / a).exp();
                let bound = 16.0 * f64::EPSILON * expected;
                assert!(
                    (actual - expected).abs() <= bound,
                    "{a}: {actual} vs {expected}"
                );
            });
        }
    });
}

#[cfg(target_pointer_width = "64")]
#[test]
fn evaluate_mapped_rejects_observations_longer_than_u32_max() {
    use asclepius::response::radiation::ScalarDoseMath;

    let length = usize::try_from(u64::from(u32::MAX) + 1).expect("fits in 64-bit usize");
    // Zero-sized element vector allocates no heap memory and sets length in O(1).
    let too_long = vec![(); length];
    let law = GeneralizedEquivalentUniformDose::new(VolumeEffect::new(1.0_f64).expect("non-zero"));
    let error = law
        .evaluate_mapped(&too_long, |()| AbsorbedDose::from_base(1.0), ScalarDoseMath)
        .expect_err("exceeds u32::MAX");
    assert_eq!(
        error,
        ResponseError::ObservationTooLong {
            length,
            maximum: u32::MAX,
        }
    );
}
