//! Numerical regression tests for `LogisticControlProbability` (#188).

use aequitas::systems::si::quantities::AbsorbedDose;
use asclepius::{
    BiologicalResponse, Gamma50, Probability, ResponseError, ValueKind,
    response::radiation::LogisticControlProbability,
};
use eunomia::RealField;

fn tcp<T: RealField>(midpoint: T, gamma50: T, dose: T) -> Result<Probability<T>, ResponseError<T>> {
    LogisticControlProbability::new(
        AbsorbedDose::from_base(midpoint),
        Gamma50::new(gamma50).expect("positive gamma50"),
    )
    .expect("positive midpoint")
    .evaluate(AbsorbedDose::from_base(dose))
}

#[test]
fn steep_positive_tails_and_huge_gamma50_stay_well_defined() {
    fn check<T: RealField>(max: T, midpoint: T, steep_dose: T, steep_gamma: T) {
        let unresolved = Err(ResponseError::UnresolvedPositive {
            kind: ValueKind::Probability,
        });
        assert_eq!(tcp(midpoint, steep_gamma, steep_dose), unresolved);

        let two = T::ONE + T::ONE;
        let half = T::ONE / two;
        let huge_gamma = max / two;
        assert_eq!(
            tcp(midpoint, huge_gamma, midpoint).map(Probability::get),
            Ok(half)
        );
        assert_eq!(tcp(midpoint, huge_gamma, midpoint.next_down()), unresolved);
        assert_eq!(
            tcp(midpoint, huge_gamma, midpoint.next_up()).map(Probability::get),
            Ok(T::ONE)
        );
    }

    check(f32::MAX, 50.0_f32, 1.0_f32, 50.0_f32);
    check(f64::MAX, 50.0_f64, 1.0_f64, 50.0_f64);
}

#[test]
fn extreme_dose_ratios_avoid_premature_zero_or_one() {
    let expected64 = 1.0_f64 / (1.0 + 1.0e8);
    let low64 = tcp(1.0e200_f64, 0.005, 1.0e-200).expect("low tail").get();
    assert!((low64 / expected64 - 1.0).abs() <= 1.0e-12, "{low64:e}");
    let high64 = tcp(1.0e-200_f64, 0.005, 1.0e200).expect("high tail").get();
    assert!((high64 - (1.0 - expected64)).abs() <= 1.0e-12, "{high64}");

    let expected32 = 1.0_f32 / 101.0;
    let low32 = tcp(1.0e25_f32, 0.01, 1.0e-25).expect("low tail").get();
    assert!((low32 / expected32 - 1.0).abs() <= 1.0e-5, "{low32:e}");
    let high32 = tcp(1.0e-25_f32, 0.01, 1.0e25).expect("high tail").get();
    assert!((high32 - (100.0_f32 / 101.0)).abs() <= 1.0e-5, "{high32}");
}

#[test]
fn near_midpoint_preserves_sterbenz_accuracy() {
    let d50_64 = 50.0_f64;
    let d_down_64 = d50_64.next_down();
    let g64 = 1.0e15_f64;
    let actual64 = tcp(d50_64, g64, d_down_64).expect("near midpoint").get();
    let oracle64 = 1.0 / (1.0 + (4.0 * g64 * (d50_64 - d_down_64) / d50_64).exp());
    assert!(
        (actual64 - oracle64).abs() <= 1.0e-14,
        "{actual64} vs {oracle64}"
    );

    let d50_32 = 50.0_f32;
    let d_down_32 = d50_32.next_down();
    let g32 = 1.0e6_f32;
    let actual32 = tcp(d50_32, g32, d_down_32).expect("near midpoint").get();
    let oracle32 = 1.0_f64
        / (1.0
            + (4.0 * f64::from(g32) * (f64::from(d50_32) - f64::from(d_down_32))
                / f64::from(d50_32))
            .exp());
    assert!(
        (f64::from(actual32) - oracle32).abs() <= 1.0e-5,
        "{actual32} vs {oracle32}"
    );
}
