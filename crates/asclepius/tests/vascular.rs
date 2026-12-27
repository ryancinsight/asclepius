//! Synthetic research-model contracts. No inferred animal amplitudes.

use aequitas::systems::si::quantities::{Dimensionless, Pressure, Time};
use asclepius::{
    BiologicalResponse,
    response::vascular::{DoseIncrement, Segment, VascularError, regional_flow},
};

fn minutes(value: f64) -> Time<f64> {
    Time::from_base(value * 60.0)
}

fn fraction(value: f64) -> Dimensionless<f64> {
    Dimensionless::from_base(value)
}

fn dose(value: f64) -> DoseIncrement<f64> {
    DoseIncrement::new(fraction(value)).expect("valid dose")
}

fn resting() -> Segment<f64> {
    Segment::new(minutes(12.0), fraction(0.84)).expect("fixture")
}

fn close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() <= 2e-14, "{actual} vs {expected}");
}

#[test]
fn pressure_scenarios_have_ordered_nadirs_and_recover_asymptotically() {
    // Independent 70-digit decimal convolution, rounded once per output.
    let mut previous = (1.0, 1.0);
    for (pa, expected) in [
        (
            250_000.0,
            (0.966_705_472_547_139_2, 0.873_326_641_028_792_8),
        ),
        (350_000.0, (0.956_969_372_580_800_7, 0.838_672_020_206_211)),
        (
            450_000.0,
            (0.948_622_755_904_757_5, 0.809_793_252_631_029_9),
        ),
    ] {
        let pressure = Pressure::from_base(pa);
        let reference = Pressure::from_base(350_000.0);
        let input = DoseIncrement::relative_to(pressure, reference).expect("pressure proxy");
        let mut single = resting();
        single.expose(minutes(0.0), input).expect("single");
        let mut multi = [(resting(), fraction(1.0)), (resting(), fraction(3.0))];
        for (segment, _) in &mut multi {
            segment.expose(minutes(0.0), input).expect("local event");
        }
        let mut low = (1.0, 1.0);
        let mut timing = (0, 0);
        for minute in 0..=180 {
            let at = minutes(f64::from(minute));
            let sample = single.evaluate(at).expect("time");
            let d = sample.diameter.ratio().into_base();
            let q = sample.flow.ratio().into_base();
            let regional = regional_flow(&multi, at).expect("region");
            close(q, regional.ratio().into_base());
            close(
                d,
                multi[1].0.diameter_at(at).expect("d").ratio().into_base(),
            );
            if d < low.0 {
                low.0 = d;
                timing.0 = minute;
            }
            if q < low.1 {
                low.1 = q;
                timing.1 = minute;
            }
            if minute == 120 {
                assert!((0.999..1.0).contains(&d));
                assert!((0.999..1.0).contains(&q));
            }
        }
        assert_eq!(timing, (12, 12));
        assert!(low.0 < previous.0 && low.1 < previous.1);
        close(low.0, expected.0);
        close(low.1, expected.1);
        previous = low;
    }
}

#[test]
fn staggered_events_match_direct_convolution_and_weight_flows_after_conversion() {
    let mut segment = resting();
    for (start, increment) in [(0.0, 0.5), (5.0, 1.25), (18.0, 0.75)] {
        segment
            .expose(minutes(start), dose(increment))
            .expect("add");
    }
    for (minute, d, q) in [
        (18.0, 0.938_419_976_970_488_3, 0.775_512_813_083_252_5),
        (27.0, 0.931_393_507_744_519_5, 0.752_545_608_013_713_5),
        (144.0, 0.999_937_838_141_469_4, 0.999_751_375_749_496_6),
    ] {
        let at = minutes(minute);
        let sample = segment.evaluate(at).expect("sample");
        close(sample.diameter.ratio().into_base(), d);
        close(sample.flow.ratio().into_base(), q);
        let region = [
            (segment, fraction(f64::MAX)),
            (resting(), fraction(f64::MAX / 2.0)),
        ];
        let mean = regional_flow(&region, at).expect("weighted");
        close(mean.ratio().into_base(), (2.0 * q + 1.0) / 3.0);
    }
}

#[test]
fn parameter_sensitivity_and_coincident_exposures() {
    let mut slow = Segment::new(minutes(24.0), fraction(0.84)).expect("slow");
    let mut split = slow;
    let at = minutes(0.0);
    slow.expose(at, dose(9.0 / 7.0)).expect("once");
    for _ in 0..2 {
        split.expose(at, dose(4.5 / 7.0)).expect("split");
    }
    assert_eq!(slow, split);
    let flow = slow.evaluate(minutes(120.0)).expect("late").flow;
    close(flow.ratio().into_base(), 0.973_692_674_277_630_3);
}

#[test]
fn invalid_events_do_not_mutate_and_zero_stays_exact() {
    let mut segment = resting();
    segment.expose(minutes(2.0), dose(0.0)).expect("zero");
    for at in [2.0, 24.0, 120.0, 1e300] {
        let sample = segment.evaluate(minutes(at)).expect("sample");
        assert_eq!(
            sample.diameter.ratio().into_base().to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(sample.flow.ratio().into_base().to_bits(), 1.0_f64.to_bits());
    }
    let tiny = fraction(f64::MIN_POSITIVE);
    assert_eq!(Segment::new(minutes(1.0), tiny), Err(VascularError::Range));
    let before = segment;
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        assert!(DoseIncrement::new(fraction(bad)).is_err());
        assert!(Segment::new(minutes(bad), fraction(0.84)).is_err());
        assert!(Segment::new(minutes(12.0), fraction(bad)).is_err());
        assert!(regional_flow(&[(segment, fraction(bad))], minutes(2.0)).is_err());
        assert_eq!(
            segment.expose(minutes(bad), dose(1.0)),
            Err(VascularError::Clock)
        );
    }
    assert!(segment.evaluate(minutes(1.0)).is_err());
    assert_eq!(segment, before);
    assert!(regional_flow(&[], minutes(5.0)).is_err());
    assert!(regional_flow(&[(segment, fraction(0.0))], minutes(5.0)).is_err());
    assert!(DoseIncrement::relative_to(fraction(1.0), fraction(0.0)).is_err());
    assert!(Segment::new(minutes(0.0), fraction(0.8)).is_err());
    assert!(Segment::new(minutes(1.0), fraction(1.0)).is_err());
    segment.expose(minutes(3.0), dose(f64::MAX)).expect("large");
    let full = segment;
    assert_eq!(
        segment.expose(minutes(3.0), dose(f64::MAX)),
        Err(VascularError::Range)
    );
    assert_eq!(segment, full);
    let tail = segment.evaluate(minutes(12_003.0)).expect("large tail");
    close(tail.flow.ratio().into_base(), 1.0);
}

#[test]
fn single_precision_extreme_decay_keeps_resolvable_tone() {
    let tau = Time::from_base(1.0_f32);
    let mut segment = Segment::new(tau, Dimensionless::from_base(0.84)).expect("valid");
    let increment = DoseIncrement::new(Dimensionless::from_base(f32::MAX)).expect("finite");
    segment
        .expose(Time::from_base(0.0), increment)
        .expect("add");
    let sample = segment.evaluate(Time::from_base(105.0)).expect("tail");
    let tone = f64::from(f32::MAX) * 105.0 * (-105.0_f64).exp();
    let expected = (1.0 + 0.84 * tone) / (1.0 + tone);
    assert!((f64::from(sample.diameter.ratio().into_base()) - expected).abs() < 1.5e-7);
}

#[test]
fn offset_targets_use_absolute_time_instead_of_resetting_both_clocks() {
    let mut region = [(resting(), fraction(1.0)); 2];
    let input = dose(9.0 / 7.0);
    region[0].0.expose(minutes(0.0), input).expect("first");
    region[1].0.expose(minutes(2.0), input).expect("second");
    assert!(regional_flow(&region, minutes(1.0)).is_err());
    for (minute, expected) in [
        (2.0, 0.952_648_635_450_304_6),
        (13.0, 0.810_208_057_524_516_7),
        (122.0, 0.999_652_698_806_788_5),
    ] {
        let flow = regional_flow(&region, minutes(minute)).expect("shared clock");
        close(flow.ratio().into_base(), expected);
    }
}
