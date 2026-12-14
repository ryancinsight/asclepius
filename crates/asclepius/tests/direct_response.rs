//! Public direct-response qualification across native precisions and
//! observation dimensions.
use aequitas::{
    Quantity,
    systems::si::{dimensions, quantities::Dimensionless, units::Pascal},
};
use asclepius::{
    BiologicalResponse, HillSlope, InvalidValue, Probability, ResponseError, ValueConstraint,
    ValueKind, response::pharmacology::Hill,
};
use eunomia::RealField;
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

type Concentration = dimensions::MolarConcentration;

fn traced(body: impl FnOnce()) {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, body);
}

fn fit<T: RealField, D>(mid: T, slope: T, limit: T) -> Result<Hill<T, D>, InvalidValue<T>> {
    info_span!("arrange", scalar = core::any::type_name::<T>()).in_scope(|| {
        Hill::new(
            Quantity::from_base(mid),
            HillSlope::new(slope)?,
            Probability::new(limit).expect("valid asymptote"),
        )
    })
}
fn law<T: RealField>(
    mid: T,
    slope: T,
    limit: T,
) -> Result<Hill<T, Concentration>, InvalidValue<T>> {
    fit(mid, slope, limit)
}
fn effect<T: RealField, D>(fit: &Hill<T, D>, x: T) -> Result<T, ResponseError<T>> {
    info_span!("act", ?x).in_scope(|| fit.evaluate(Quantity::from_base(x)).map(Probability::get))
}

const UNRESOLVED: ValueKind = ValueKind::Probability;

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
        assert_eq!(
            halfway,
            Err(ResponseError::UnresolvedPositive { kind: UNRESOLVED })
        );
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

// `InvalidValue` compares its scalar with `==`, which a NaN never meets, so
// the rejected scalar is compared by identity of value or of NaN-ness.
fn assert_rejected<T: RealField>(
    error: &InvalidValue<T>,
    kind: ValueKind,
    value: T,
    constraint: ValueConstraint,
) {
    assert_eq!(error.kind(), kind);
    assert_eq!(error.constraint(), constraint);
    let rejected = *error.value();
    assert!(
        rejected == value || (rejected.is_nan() && value.is_nan()),
        "{kind:?} rejected {rejected:?}, expected {value:?}"
    );
}

fn invalid<T: RealField>() {
    for x in [-T::ONE, T::NAN, T::INFINITY, -T::INFINITY, T::ZERO] {
        let midpoint = law(x, T::ONE, T::ONE).expect_err("invalid midpoint");
        let slope = law(T::ONE, x, T::ONE).expect_err("invalid slope");
        let fit = law(T::ONE, T::ONE, T::ONE).expect("valid fit");
        let observed = effect(&fit, x);
        info_span!("assert").in_scope(|| {
            let positive = ValueConstraint::FinitePositive;
            assert_rejected(&midpoint, ValueKind::HillMidpoint, x, positive);
            assert_rejected(&slope, ValueKind::HillSlope, x, positive);
            if x == T::ZERO {
                assert_eq!(observed, Ok(T::ZERO));
            } else {
                let Err(ResponseError::InvalidValue(source)) = observed else {
                    panic!("observation {x:?} accepted: {observed:?}");
                };
                let domain = ValueConstraint::FiniteNonNegative;
                assert_rejected(&source, ValueKind::HillObservation, x, domain);
            }
        });
    }
    let ceiling = law(T::ONE, T::ONE, T::ZERO).expect_err("zero ceiling");
    let domain = ValueConstraint::PositiveUnitInterval;
    assert_rejected(&ceiling, ValueKind::HillCeiling, T::ZERO, domain);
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

// Every instantiation shares the scalar kernel, so a pressure law agrees
// with a concentration law of the same base-unit parameters bit for bit.
fn same_kernel<T: RealField + eunomia::UnitScalar>() {
    let pressure: Hill<T, dimensions::Pressure> =
        fit(T::from_f64(1.0e5), T::from_f64(1.5), T::from_f64(0.75)).expect("pressure fit");
    let concentration =
        law(T::from_f64(1.0e5), T::from_f64(1.5), T::from_f64(0.75)).expect("concentration fit");
    for x in [0.0, 1.0, 2.5e4, 1.0e5, 3.0e5, 1.0e9].map(T::from_f64) {
        let observed = pressure
            .evaluate(Quantity::from_unit::<Pascal>(x))
            .map(Probability::get);
        assert_eq!(observed, effect(&concentration, x));
    }
    assert_eq!(*pressure.midpoint().as_base(), T::from_f64(1.0e5));
    assert_eq!(pressure.slope().get(), T::from_f64(1.5));
    assert_eq!(pressure.ceiling().get(), T::from_f64(0.75));
}
#[test]
fn pressure_law_shares_the_concentration_kernel() {
    traced(|| {
        same_kernel::<f32>();
        same_kernel::<f64>();
    });
}

// The issue #153 table: inputs on which naive x^n / (k^n + x^n) copies
// returned NaN or zero.
#[test]
fn steep_and_extreme_ratios_stay_bounded() {
    traced(|| {
        // A dimensionless dose index: 1e200^2 overflows, so the naive form
        // is inf/inf. The ratio form saturates at the ceiling.
        let dose: Hill<f64, dimensions::Dimensionless> = fit(1.0, 2.0, 0.75).expect("dose fit");
        assert!(1.0e200_f64.powi(2).is_infinite());
        assert_eq!(effect(&dose, 1.0e200), Ok(0.75));
        assert_eq!(
            dose.evaluate(Dimensionless::from_base(1.0e300))
                .map(Probability::get),
            Ok(0.75)
        );

        // p = 1e7 Pa against a 1e5 Pa threshold at n = 50 is one minus
        // 1e-100: one in both precisions, never the overflowed zero.
        let narrow: Hill<f32, dimensions::Pressure> = fit(1.0e5, 50.0, 1.0).expect("f32 fit");
        let wide: Hill<f64, dimensions::Pressure> = fit(1.0e5, 50.0, 1.0).expect("f64 fit");
        assert!(1.0e7_f32.powi(50).is_infinite());
        assert_eq!(effect(&narrow, 1.0e7), Ok(1.0));
        assert_eq!(effect(&wide, 1.0e7), Ok(1.0));

        // A 1e7 Pa threshold at n = 45 overflows p_th^n in binary64, yet
        // every response is well defined.
        let threshold: Hill<f64, dimensions::Pressure> = fit(1.0e7, 45.0, 1.0).expect("fit");
        assert!(1.0e7_f64.powi(45).is_infinite());
        assert_eq!(effect(&threshold, 1.0e7), Ok(0.5));
        let below = effect(&threshold, 1.0e6).expect("resolved tail");
        // |45 ln 10| < 2^7, so log and exp rounding stay within 256 ulps.
        assert!(
            (below / 1.0e-45 - 1.0).abs() <= 256.0 * f64::EPSILON,
            "{below:e}"
        );
        let above = effect(&threshold, 2.0e7).expect("near saturation");
        let expected = 1.0 / (1.0 + 2.0_f64.powi(-45));
        assert!(
            (above - expected).abs() <= 4.0 * f64::EPSILON,
            "{above} {expected}"
        );

        // A positive response below the smallest subnormal fails loudly
        // rather than reporting no activation.
        let unresolved: Hill<f64, dimensions::Pressure> = fit(1.0e7, 200.0, 1.0).expect("fit");
        assert_eq!(
            effect(&unresolved, 1.0e5),
            Err(ResponseError::UnresolvedPositive { kind: UNRESOLVED })
        );
    });
}

#[test]
fn reports_hill_failures_through_the_crate_error() {
    traced(|| {
        let channel: Hill<f64, dimensions::Pressure> = fit(1.0e5, 2.0, 1.0).expect("fit");
        let negative = channel.evaluate(Quantity::from_unit::<Pascal>(-1.0));
        assert_eq!(
            negative.map_err(|error| error.to_string()),
            Err("HillObservation value -1 violates FiniteNonNegative".to_owned())
        );
        let unresolved = ResponseError::<f64>::UnresolvedPositive { kind: UNRESOLVED };
        assert_eq!(
            unresolved.to_string(),
            "Probability evaluation rounded a strictly positive value to zero"
        );
        // The dimension is the caller's, so the kind names no unit.
        for kind in [
            ValueKind::HillMidpoint,
            ValueKind::HillSlope,
            ValueKind::HillCeiling,
            ValueKind::HillObservation,
        ] {
            assert_eq!(kind.base_unit(), None);
        }
    });
}

#[test]
fn slope_is_a_validated_parameter_of_its_own() {
    traced(|| {
        let slope = HillSlope::new(2.5_f64).expect("positive slope");
        assert_eq!(slope.get().to_bits(), 2.5_f64.to_bits());
        assert_eq!(slope.as_dimensionless(), Dimensionless::from_base(2.5));
        assert_eq!(
            HillSlope::from_dimensionless(Dimensionless::from_base(2.5)),
            Ok(slope)
        );
        for x in [-1.0, 0.0, -0.0, f64::NAN, f64::INFINITY, -f64::INFINITY] {
            let error = HillSlope::new(x).expect_err("non-positive or non-finite");
            assert_rejected(
                &error,
                ValueKind::HillSlope,
                x,
                ValueConstraint::FinitePositive,
            );
            let error = HillSlope::from_dimensionless(Dimensionless::from_base(x))
                .expect_err("same domain");
            assert_rejected(
                &error,
                ValueKind::HillSlope,
                x,
                ValueConstraint::FinitePositive,
            );
        }
        let smallest = HillSlope::new(f64::from_bits(1)).expect("subnormal slope");
        assert_eq!(smallest.get().to_bits(), 1);
    });
}
