//! Rounding and range contracts for the Arrhenius response probabilities.

use asclepius::{DamageIntegral, response::thermal::ArrheniusDamage};
use eunomia::{NumericElement, RealField};
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

fn assert_kill_probability<T: RealField>(subnormal: T, small: T) {
    let zero = <T as NumericElement>::ZERO;
    let one = <T as NumericElement>::ONE;

    let (tiny, ordinary, large) = info_span!("arrange").in_scope(|| {
        // For x > 0, 0 < x - (1 - exp(-x)) < x²/2. For the chosen
        // subnormals and small normal powers of two, the bound is below half
        // the distance to the preceding float. Their exact probabilities
        // therefore round to x, including the adjacent subnormal.
        let tiny = [zero, subnormal, subnormal + subnormal, small]
            .map(|value| DamageIntegral::new(value).expect("valid nonnegative damage"));
        let ordinary = DamageIntegral::new(one).expect("unit damage");
        // Since e > 2, exp(-128) < 2^-128, below half an ULP at one
        // in both IEEE formats under test.
        let large = DamageIntegral::new(T::from_f64(128.0)).expect("large finite damage");
        (tiny, ordinary, large)
    });

    let (near_zero, kill, survival, saturated) = info_span!("act").in_scope(|| {
        (
            tiny.map(|damage| ArrheniusDamage::kill_probability(damage).get()),
            ArrheniusDamage::kill_probability(ordinary).get(),
            ArrheniusDamage::survival(ordinary).get(),
            ArrheniusDamage::kill_probability(large).get(),
        )
    });

    info_span!("assert").in_scope(|| {
        assert_eq!(near_zero, tiny.map(DamageIntegral::get));
        assert!(!near_zero[0].is_sign_negative());
        assert!(near_zero[3] < kill && kill < saturated);
        // The decimal intervals come from the alternating series for exp(-1).
        // Truncating at 18 terms leaves less than 1/18!, and the bounds allow
        // rounding of the reference and provider's scalar transcendental.
        let survival_reference = T::from_f64(0.367_879_441_171_442_33);
        let kill_reference = T::from_f64(0.632_120_558_828_557_7);
        assert!((survival - survival_reference).abs() <= T::EPSILON);
        assert!((kill - kill_reference).abs() <= T::EPSILON);
        assert_eq!(saturated, one);
    });
}

#[test]
fn kill_probability_preserves_small_and_adjacent_representable_values() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        assert_kill_probability(f32::from_bits(1), 2.0_f32.powi(-30));
        assert_kill_probability(f64::from_bits(1), 2.0_f64.powi(-60));

        let negative_zero = info_span!("arrange")
            .in_scope(|| DamageIntegral::new(-0.0_f64).expect("signed zero is nonnegative"));
        let kill =
            info_span!("act").in_scope(|| ArrheniusDamage::kill_probability(negative_zero).get());
        info_span!("assert").in_scope(|| assert_eq!(kill.to_bits(), 0.0_f64.to_bits()));
    });
}
