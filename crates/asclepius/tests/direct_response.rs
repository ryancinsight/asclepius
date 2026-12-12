//! Public direct-response qualification across native precisions.
use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use asclepius::{
    BiologicalResponse, Probability,
    response::pharmacology::{Hill, HillError},
};
use eunomia::RealField;
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

fn traced(body: impl FnOnce()) {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, body);
}

fn law<T: RealField>(mid: T, slope: T, limit: T) -> Result<Hill<T>, HillError> {
    info_span!("arrange", scalar = core::any::type_name::<T>()).in_scope(|| {
        Hill::new(
            MolarConcentration::from_base(mid),
            Dimensionless::from_base(slope),
            Probability::new(limit).expect("valid asymptote"),
        )
    })
}
fn effect<T: RealField>(fit: &Hill<T>, c: T) -> Result<T, HillError> {
    info_span!("act", ?c).in_scope(|| {
        fit.evaluate(MolarConcentration::from_base(c))
            .map(Probability::get)
    })
}

fn anchors<T: RealField>(least: T) {
    let one = T::ONE;
    let two = one + one;
    let half = one / two;
    let max = T::max_value();
    for mid in [least, one, max] {
        let fit = law(mid, max, half).expect("positive midpoint");
        let control = effect(&fit, -T::ZERO);
        let center = effect(&fit, mid);
        info_span!("assert").in_scope(|| {
            assert_eq!(control, Ok(T::ZERO));
            assert_eq!(center, Ok(half * half));
        });
    }
    // At a slope of 1/epsilon the next representable concentration
    // above the midpoint has log odds within epsilon of 1.
    let steep = law(one, one / T::EPSILON, one).expect("steep fit");
    let actual = effect(&steep, one + T::EPSILON).expect("resolved");
    let reference = T::E / (one + T::E);
    let wide = law(max, T::from_f64(0.125), one).expect("shallow fit");
    let tail = effect(&wide, least).expect("representable eighth root");
    let root = least.sqrt().sqrt().sqrt() / max.sqrt().sqrt().sqrt();
    let expected = root / (one + root);
    let tie = law(one, one, least).expect("subnormal asymptote");
    let above = law(one, one, least + least + least).expect("three units");
    let halfway = effect(&tie, one);
    let rounded = effect(&above, one);
    info_span!("assert").in_scope(|| {
        assert!((actual - reference).abs() <= T::from_integer(4) * T::EPSILON);
        // Logarithms have magnitude below 2^10 and the slope is 1/8.
        assert!((tail / expected - one).abs() <= T::from_integer(512) * T::EPSILON);
        assert_eq!(halfway, Err(HillError::UnresolvedPositive));
        assert_eq!(rounded, Ok(least + least));
    });
}

#[test]
fn controls_midpoints_extreme_ratios_and_rounding() {
    traced(|| {
        anchors(f32::from_bits(1));
        anchors(f64::from_bits(1));
    });
}

fn invalid<T: RealField>() {
    for x in [-T::ONE, T::NAN, T::INFINITY, -T::INFINITY, T::ZERO] {
        let midpoint = law(x, T::ONE, T::ONE);
        let slope = law(T::ONE, x, T::ONE);
        let fit = law(T::ONE, T::ONE, T::ONE).expect("valid fit");
        let observed = effect(&fit, x);
        info_span!("assert").in_scope(|| {
            assert_eq!(midpoint, Err(HillError::Midpoint));
            assert_eq!(slope, Err(HillError::Slope));
            if x != T::ZERO {
                assert_eq!(observed, Err(HillError::Exposure));
            }
        });
    }
    assert_eq!(law(T::ONE, T::ONE, T::ZERO), Err(HillError::Ceiling));
}
#[test]
fn rejects_invalid_fit_and_observation() {
    traced(|| {
        invalid::<f32>();
        invalid::<f64>();
    });
}

fn grid<T: RealField>(a: i64, b: i64, n: u32) {
    let fit = law(
        T::from_integer(b),
        T::from_integer(i64::from(n)),
        T::from_f64(0.75),
    )
    .expect("valid");
    let observed = effect(&fit, T::from_integer(a)).expect("bounded");
    // Integer powers and the scaled numerator and denominator fit into 24 bits.
    let expected = T::from_integer(3 * a.pow(n)) / T::from_integer(4 * (a.pow(n) + b.pow(n)));
    info_span!("assert").in_scope(|| {
        assert!(
            (observed - expected).abs() <= T::from_integer(8) * T::EPSILON,
            "{a} {b} {n} {observed:?} {expected:?}"
        );
    });
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config {
        cases: 128, rng_seed: proptest::test_runner::RngSeed::Fixed(0x4849_4c4c),
        ..proptest::test_runner::Config::default()
    })]
    #[test]
    fn matches_exact_integer_powers(a in 1_i64..=32,b in 1_i64..=32,n in 1_u32..=4) {
        traced(|| {grid::<f32>(a,b,n); grid::<f64>(a,b,n);});
    }
}
