//! Decimal references use exact binary inputs and 90 significant digits.
use aequitas::systems::si::quantities::{
    MolarEnergy, MolarHeatCapacity, ReciprocalTime, ThermodynamicTemperature as Kelvin, Time,
};
use asclepius::{
    ResponseError, ValueKind,
    response::thermal::{ArrheniusDamage, TemperatureSamples},
};

fn law(a: f64, e: f64, r: f64) -> ArrheniusDamage<f32, f64> {
    ArrheniusDamage::<f32, f64>::with_parameter_precision(
        ReciprocalTime::from_base(a),
        MolarEnergy::from_base(e),
        MolarHeatCapacity::from_base(r),
    )
    .expect("valid kinetics")
}

#[test]
fn representable_prefactor_survives_underflow() {
    let model = ArrheniusDamage::with_gas_constant(
        ReciprocalTime::from_base(3e38_f32),
        MolarEnergy::from_base(304_679.0),
        MolarHeatCapacity::from_base(8.314),
    )
    .expect("valid kinetics");
    let t = Kelvin::from_base(333.15);
    let damage = model.increment(t, Time::from_base(1.)).expect("damage");
    assert!(damage.get().to_bits().abs_diff(5.066_736e-10_f32.to_bits()) <= 1);
    assert_eq!(
        damage.get().to_bits(),
        model.rate(t).expect("rate").into_base().to_bits()
    );
    assert!(ArrheniusDamage::kill_probability(damage).get() > 0.);
    let exact = law(3e38, 110., 1.)
        .rate(Kelvin::from_base(1.))
        .expect("exact exponent");
    assert!(
        exact
            .into_base()
            .to_bits()
            .abs_diff(5.066_735_4e-10_f32.to_bits())
            <= 1
    );
}

#[test]
fn published_endpoints_use_distinct_parameters() {
    // Henriques skin and pig liver whitening, R held at 8.314 for comparison.
    for (a, e, k32, k64) in [
        (3.1e98, 628_000., 1.055_811_9_f32, 1.055_816_295_326_892_f64),
        (5.51e41, 276_900., 0.021_105_176, 0.021_105_213_902_602_032),
        // Rat tendon birefringence, PMID 9138260. exp(130), 89 kcal/mol.
        (
            2.872_649_550_817_832e56,
            372_376.,
            0.011_783_716,
            0.011_783_745_213_418_084,
        ),
    ] {
        let model = law(a, e, 8.314);
        assert_eq!(model.frequency_factor().into_base().to_bits(), a.to_bits());
        let t = Kelvin::from_base(333.15);
        let rate = model.rate(t).expect("rate").into_base();
        assert!(rate.to_bits().abs_diff(k32.to_bits()) <= 1);
        let samples =
            TemperatureSamples::new([t, t].into_iter(), Time::from_base(0.5)).expect("samples");
        assert_eq!(
            model
                .evaluate_uniform(samples)
                .expect("history")
                .get()
                .to_bits(),
            rate.to_bits()
        );
        let double = ArrheniusDamage::with_gas_constant(
            ReciprocalTime::from_base(a),
            MolarEnergy::from_base(e),
            MolarHeatCapacity::from_base(8.314),
        )
        .expect("valid kinetics");
        let rate64 = double
            .rate(Kelvin::from_base(333.15))
            .expect("rate")
            .into_base();
        assert!((rate64 / k64 - 1.).abs() < 6e-14);
    }
}

#[test]
fn rate_and_increment_have_separate_range_limits() {
    let t = Kelvin::from_base(1.);
    let high = law(1e50, 1., 1.);
    assert!(matches!(
        high.rate(t),
        Err(ResponseError::NonFiniteResult {
            kind: ValueKind::DamageRate,
            ..
        })
    ));
    assert!(
        (high
            .increment(t, Time::from_base(1e-30))
            .expect("small step")
            .get()
            / 3.678_794_4e19
            - 1.)
            .abs()
            < 2e-7
    );
    let low = law(1., 110., 1.);
    assert_eq!(low.rate(t).expect("rounded zero").into_base().to_bits(), 0);
    assert!(
        low.increment(t, Time::from_base(1e30))
            .expect("large step")
            .get()
            > 0.
    );
    for bad in [0., -1., f64::NAN, f64::INFINITY] {
        assert!(
            ArrheniusDamage::<f32, f64>::with_parameter_precision(
                ReciprocalTime::from_base(bad),
                MolarEnergy::from_base(1.),
                MolarHeatCapacity::from_base(1.)
            )
            .is_err()
        );
    }
}

#[test]
fn binary64_extremes_keep_recoverable_products() {
    let model = |a: f64, e, r| {
        ArrheniusDamage::with_gas_constant(
            ReciprocalTime::from_base(a),
            MolarEnergy::from_base(e),
            MolarHeatCapacity::from_base(r),
        )
        .expect("valid kinetics")
    };
    let t = Kelvin::from_base(1.);
    let expected = 3.667_874_584_177_687e-40;
    let rate = model(1e308, 800., 1.).rate(t).expect("rate").into_base();
    assert!((rate / expected - 1.).abs() < 2e-15);
    let increment = model(1., 800., 1.)
        .increment(t, Time::from_base(1e308))
        .expect("rescued")
        .get();
    assert!((increment / expected - 1.).abs() < 1e-13);
    let large = model(1., f64::MAX, f64::MAX)
        .rate(Kelvin::from_base(2.))
        .expect("finite ratio");
    assert!((large.into_base() - 0.606_530_659_712_633_4).abs() < 1e-15);
    let tiny = model(1., f64::from_bits(1), f64::from_bits(1))
        .rate(Kelvin::from_base(0.5))
        .expect("finite ratio");
    assert!((tiny.into_base() - 0.135_335_283_236_612_7).abs() < 1e-15);
}

#[test]
fn skin_damage_is_invariant_to_temperature_and_time_units() {
    use aequitas::systems::si::units::{
        DegreeCelsius, JoulePerMole, JoulePerMoleKelvin, Minute, PerSecond, Second,
    };
    // Cain et al., doi:10.1117/1.2338815, skin coefficients.
    // 60 degrees Celsius is an arithmetic fixture, not a measured threshold.
    let model = ArrheniusDamage::with_gas_constant(
        ReciprocalTime::from_unit::<PerSecond>(3.1e98_f64),
        MolarEnergy::from_unit::<JoulePerMole>(628_000.),
        MolarHeatCapacity::from_unit::<JoulePerMoleKelvin>(8.314),
    )
    .expect("skin parameters");
    let absolute = model
        .increment(Kelvin::from_base(333.15), Time::from_unit::<Second>(60.))
        .expect("seconds");
    let affine = model
        .increment(
            Kelvin::from_affine_unit::<DegreeCelsius>(60.),
            Time::from_unit::<Minute>(1.),
        )
        .expect("minutes");
    // Two rounded operations in x give about 2*u*x relative error in k.
    // Allow 512*u at x=226.73 including exp and two products, u=epsilon/2.
    for damage in [absolute, affine] {
        assert!((damage.get() / 63.348_977_719_613_52 - 1.).abs() < 256. * f64::EPSILON);
    }
}

#[test]
fn default_constructors_use_the_molar_gas_constant() {
    use aequitas::systems::si::constants::MOLAR_GAS_CONSTANT;

    let frequency = ReciprocalTime::from_base(3.1e98_f64);
    let energy = MolarEnergy::from_base(628_000.0);
    let temperature = Kelvin::from_base(333.15);
    let by_constant = ArrheniusDamage::new(frequency, energy).expect("si constant");
    let explicit = ArrheniusDamage::with_gas_constant(frequency, energy, MOLAR_GAS_CONSTANT)
        .expect("explicit constant");
    assert_eq!(
        by_constant.gas_constant().into_base().to_bits(),
        MOLAR_GAS_CONSTANT.into_base().to_bits()
    );
    assert_eq!(
        by_constant
            .rate(temperature)
            .expect("rate")
            .into_base()
            .to_bits(),
        explicit
            .rate(temperature)
            .expect("rate")
            .into_base()
            .to_bits()
    );

    let widened = ArrheniusDamage::<f32, f64>::with_parameter_precision(
        frequency,
        energy,
        MOLAR_GAS_CONSTANT,
    )
    .expect("binary64 parameters");
    assert_eq!(
        widened.gas_constant().into_base().to_bits(),
        MOLAR_GAS_CONSTANT.into_base().to_bits()
    );
    let sample = Kelvin::from_base(333.15_f32);
    let widened_rate = widened.rate(sample).expect("widened rate").into_base();
    let same_precision = ArrheniusDamage::<f32, f64>::with_parameter_precision(
        frequency,
        energy,
        MOLAR_GAS_CONSTANT,
    )
    .expect("explicit widened constant");
    assert_eq!(
        widened_rate.to_bits(),
        same_precision
            .rate(sample)
            .expect("rate")
            .into_base()
            .to_bits()
    );
}

#[test]
fn rejected_gas_constant_names_its_unit() {
    let err = ArrheniusDamage::with_gas_constant(
        ReciprocalTime::from_base(1.0_f64),
        MolarEnergy::from_base(1.0),
        MolarHeatCapacity::from_base(-1.0),
    )
    .expect_err("negative gas constant");
    assert_eq!(err.kind(), ValueKind::GasConstant);
    assert_eq!(err.value().to_bits(), (-1.0_f64).to_bits());
    assert!(err.to_string().contains("J/(mol*K)"), "{err}");
}
