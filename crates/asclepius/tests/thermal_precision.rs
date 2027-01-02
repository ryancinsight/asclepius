//! Long binary32 histories keep compensated-sum accuracy (issue #152).
//!
//! Plain left-to-right accumulation in `f32` rounds every constant increment
//! the same way, so its error grows like `N 2^-24` and freezes once the
//! increment falls below half an ulp of the running sum. The reference values
//! below are the ones reported in #152 for that kernel; each test states the
//! compensated bound it checks instead.
//!
//! Bound: the shared blocked accumulator sums blocks of eight plainly and
//! the block subtotals with Kahan compensation, so the total is within
//! `(gamma_7 + 3u + O(N u^2 / 8)) S` of the exact sum `S` of the `f32`
//! increments, `u = 2^-24`, whatever the ratio of increment to total. The
//! leading terms are about five ulp of `S` in the worst case. The tests pin a
//! two-ulp tolerance; on the reference host every total is within one ulp.
//! The reference is `N * increment` in binary64, which is exact to far below
//! one `f32` ulp because every increment is the same `f32` value.

use aequitas::systems::si::quantities::{
    MolarEnergy, MolarHeatCapacity, ReciprocalTime, ThermodynamicTemperature, Time,
};
use asclepius::{
    EquivalentExposure,
    response::thermal::{ArrheniusDamage, Cem43, TemperatureSamples},
};

/// One hour of samples at 0.1 ms.
const FINE_SAMPLES: usize = 36_000_000;
/// One hour of samples at 1 ms.
const COARSE_SAMPLES: usize = 3_600_000;
/// 43 degrees Celsius and 45 degrees Celsius in kelvin.
const KELVIN_43: f32 = 316.15;
const KELVIN_45: f32 = 318.15;

fn constant(
    kelvin: f32,
    samples: usize,
    step: f32,
) -> TemperatureSamples<core::iter::RepeatN<ThermodynamicTemperature<f32>>, f32> {
    TemperatureSamples::new(
        core::iter::repeat_n(ThermodynamicTemperature::from_base(kelvin), samples),
        Time::from_base(step),
    )
    .expect("positive time step")
}

fn count(samples: usize) -> f64 {
    f64::from(u32::try_from(samples).expect("fixture fits u32"))
}

/// Spacing of binary32 values at a positive normal `value`.
fn ulp(value: f64) -> f64 {
    (value.log2().floor() - 23.0).exp2()
}

fn assert_within_ulps(actual: f32, expected: f64, ulps: f64) {
    let error = (f64::from(actual) - expected).abs();
    assert!(
        error <= ulps * ulp(expected),
        "actual {actual} expected {expected}: error {error} exceeds {ulps} ulp"
    );
}

fn cem_increment(kelvin: f32, step: f32) -> f64 {
    let increment = Cem43::<f32>::canonical()
        .increment(
            ThermodynamicTemperature::from_base(kelvin),
            Time::from_base(step),
        )
        .expect("valid observation");
    f64::from(increment.get().into_base())
}

#[test]
fn one_hour_at_43_c_with_fine_steps_is_sixty_minutes() {
    // #152: the plain f32 sum froze at 2048 s (34.13 CEM43 min), 43.1 % low.
    let expected = count(FINE_SAMPLES) * cem_increment(KELVIN_43, 1.0e-4);
    let exposure = Cem43::<f32>::canonical()
        .evaluate_uniform(constant(KELVIN_43, FINE_SAMPLES, 1.0e-4))
        .expect("valid observation");
    assert_within_ulps(exposure.get().into_base(), expected, 2.0);
    assert!((exposure.in_cem43_minutes() - 60.0).abs() < 1.0e-4);
}

#[test]
fn the_240_minute_threshold_is_crossed_after_one_hour_at_45_c() {
    // #152: at 1 ms the plain f32 sum returned 235.347 CEM43 min after one
    // hour (1.94 % low), so the 240 min ablation threshold was never reached.
    let step = 1.0e-3;
    let increment = cem_increment(KELVIN_45, step);
    let threshold = 240.0 * 60.0;
    // Exact crossing: the first prefix with (k + 1) increments >= 240 min.
    let exact_index = (threshold / increment).ceil() - 1.0;
    // One hour plus four seconds, so the crossing lies inside the history.
    let samples = COARSE_SAMPLES + 4_000;
    let mut prefixes = vec![EquivalentExposure::zero(); samples];
    Cem43::<f32>::canonical()
        .cumulative_into(constant(KELVIN_45, samples, step), &mut prefixes)
        .expect("valid observation");

    assert!(
        prefixes.windows(2).all(|pair| pair[0] <= pair[1]),
        "monotone prefixes"
    );
    let crossing = prefixes.partition_point(|prefix| f64::from(prefix.in_cem43_minutes()) < 240.0);
    // Two ulp at 14400 s is under one 4 ms increment, so the crossing can
    // move by at most one sample in either direction.
    assert!(
        (count(crossing) - exact_index).abs() <= 1.0,
        "crossing {crossing}"
    );
    let hour = prefixes[COARSE_SAMPLES - 1].get().into_base();
    assert_within_ulps(hour, count(COARSE_SAMPLES) * increment, 2.0);
}

#[test]
fn long_binary32_arrhenius_history_is_not_biased() {
    // The Arrhenius kernel shares the accumulator. At 316.15 K this set has
    // rate 32 exp(-1140 / 316.15) ~ 0.87 1/s, so one hour at 1 ms sums
    // 3.6e6 increments of only a few ulp of the total, each rounded the same
    // way by a plain sum.
    let damage = ArrheniusDamage::with_gas_constant(
        ReciprocalTime::from_base(32.0_f32),
        MolarEnergy::from_base(1140.0),
        MolarHeatCapacity::from_base(1.0),
    )
    .expect("positive kinetic parameters");
    let step = 1.0e-3;
    let increment = damage
        .increment(
            ThermodynamicTemperature::from_base(KELVIN_43),
            Time::from_base(step),
        )
        .expect("valid observation");
    let total = damage
        .evaluate_uniform(constant(KELVIN_43, COARSE_SAMPLES, step))
        .expect("valid observation");
    assert_within_ulps(
        total.get(),
        count(COARSE_SAMPLES) * f64::from(increment.get()),
        2.0,
    );
}

#[test]
fn cem43_increment_rescues_extreme_rates_in_log_space() {
    let cem32 = Cem43::<f32>::canonical();
    let hot32 = cem32
        .increment(
            ThermodynamicTemperature::from_base(445.15_f32),
            Time::from_base(1.0e-3_f32),
        )
        .expect("log-space rescue avoids f32 inf")
        .get()
        .into_base();
    let expected_hot32 =
        f64::from(1.0e-3_f32) * 2.0_f64.powf(f64::from(445.15_f32) - f64::from(316.15_f32));
    assert!(hot32.is_finite());
    assert!(
        (f64::from(hot32) / expected_hot32 - 1.0).abs() <= 1.0e-4,
        "{hot32:e} vs {expected_hot32:e}"
    );

    let cold32 = cem32
        .increment(
            ThermodynamicTemperature::from_base(236.15_f32),
            Time::from_base(1.0e38_f32),
        )
        .expect("log-space rescue avoids f32 underflow")
        .get()
        .into_base();
    let expected_cold32 =
        f64::from(1.0e38_f32) * 0.25_f64.powf(f64::from(316.15_f32) - f64::from(236.15_f32));
    assert!(cold32.is_finite() && cold32 > 0.0);
    assert!(
        (f64::from(cold32) / expected_cold32 - 1.0).abs() <= 1.0e-4,
        "{cold32:e} vs {expected_cold32:e}"
    );

    let cem64 = Cem43::<f64>::canonical();
    let hot64 = cem64
        .increment(
            ThermodynamicTemperature::from_base(1353.15_f64),
            Time::from_base(1.0e-100_f64),
        )
        .expect("log-space rescue avoids f64 inf")
        .get()
        .into_base();
    let expected_hot64 = (1.0e-100_f64.ln() + (316.15_f64 - 1353.15_f64) * 0.5_f64.ln()).exp();
    assert!(hot64.is_finite());
    assert!(
        (hot64 / expected_hot64 - 1.0).abs() <= 1.0e-12,
        "{hot64:e} vs {expected_hot64:e}"
    );

    // Normal range stays bit-identical to `step * rate`.
    for temp in [300.15_f64, 316.15, 320.15, 340.15] {
        let temperature = ThermodynamicTemperature::from_base(temp);
        let step = Time::from_base(1.5_f64);
        let rate = cem64.rate(temperature).expect("normal rate").into_base();
        let inc = cem64
            .increment(temperature, step)
            .expect("normal increment")
            .get()
            .into_base();
        assert_eq!(inc.to_bits(), (1.5_f64 * rate).to_bits());
    }
}
