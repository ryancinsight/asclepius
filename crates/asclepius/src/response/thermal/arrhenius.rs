use aequitas::systems::si::constants::MOLAR_GAS_CONSTANT;
use aequitas::systems::si::quantities::{
    Dimensionless, MolarEnergy, MolarHeatCapacity, ReciprocalTime, ThermodynamicTemperature, Time,
};
use eunomia::RealField;

use crate::{
    BiologicalResponse,
    value::{DamageIntegral, InvalidValue, Probability, ResponseError, ValueKind, validation},
};

use super::{
    TemperatureHistory, UniformTemperatureObservation,
    integration::{self, ThermalIncrement},
};

/// First-order Arrhenius thermal-damage law.
///
/// `T` controls observations, results and ordered accumulation. Parameters
/// use `P` (default `T`). Arithmetic through each increment uses binary64.
/// See [`ArrheniusDamage::with_parameter_precision`] for large prefactors.
///
/// `Omega(t) = integral A exp(-Ea/(R T(t))) dt`.
///
/// # Theorem: non-negativity and monotonicity
///
/// With `A > 0`, `Ea > 0`, `R > 0`, `T > 0`, and `dt > 0`, the exponential
/// rate and every rectangle-rule increment are positive. Therefore cumulative
/// damage is non-negative and non-decreasing.
///
/// # Theorem: survival relation
///
/// First-order loss obeys `dS/dt = -k(t) S`. Separating variables and
/// integrating gives `S(t)/S(0) = exp(-Omega(t))`; cell-death probability is
/// consequently `1 - exp(-Omega)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrheniusDamage<T, P = T> {
    sample: core::marker::PhantomData<T>,
    frequency_factor: ReciprocalTime<P>,
    activation_energy: MolarEnergy<P>,
    gas_constant: MolarHeatCapacity<P>,
}

fn assemble<T, P: RealField>(
    frequency_factor: ReciprocalTime<P>,
    activation_energy: MolarEnergy<P>,
    gas_constant: MolarHeatCapacity<P>,
) -> Result<ArrheniusDamage<T, P>, InvalidValue<P>> {
    validation::positive(ValueKind::FrequencyFactor, *frequency_factor.as_base())?;
    validation::positive(ValueKind::ActivationEnergy, *activation_energy.as_base())?;
    validation::positive(ValueKind::GasConstant, *gas_constant.as_base())?;
    Ok(ArrheniusDamage {
        sample: core::marker::PhantomData,
        frequency_factor,
        activation_energy,
        gas_constant,
    })
}

impl<T: RealField> ArrheniusDamage<T> {
    /// Construct a law with the sample precision for both kinetic parameters.
    ///
    /// The molar gas constant is [`MOLAR_GAS_CONSTANT`], in the sample
    /// precision. A coefficient published against a rounded or non-SI `R`
    /// uses [`ArrheniusDamage::with_gas_constant`]. Split parameter precision
    /// still passes `R` to [`ArrheniusDamage::with_parameter_precision`].
    ///
    /// # Errors
    ///
    /// Rejects a non-positive or non-finite frequency factor or activation
    /// energy.
    ///
    /// # Examples
    ///
    /// ```
    /// use aequitas::systems::si::constants::MOLAR_GAS_CONSTANT;
    /// use aequitas::systems::si::quantities::{MolarEnergy, ReciprocalTime};
    /// use asclepius::response::thermal::ArrheniusDamage;
    ///
    /// let law = ArrheniusDamage::new(
    ///     ReciprocalTime::from_base(1.0_f64),
    ///     MolarEnergy::from_base(1.0),
    /// )?;
    /// assert_eq!(
    ///     law.gas_constant().into_base().to_bits(),
    ///     MOLAR_GAS_CONSTANT.into_base().to_bits()
    /// );
    /// # Ok::<(), asclepius::InvalidValue<f64>>(())
    /// ```
    ///
    /// The gas constant is not a third positional argument:
    ///
    /// ```compile_fail,E0061
    /// use aequitas::systems::si::quantities::{
    ///     MolarEnergy, MolarHeatCapacity, ReciprocalTime,
    /// };
    /// use asclepius::response::thermal::ArrheniusDamage;
    ///
    /// let _ = ArrheniusDamage::new(
    ///     ReciprocalTime::from_base(1.0_f64),
    ///     MolarEnergy::from_base(1.0),
    ///     MolarHeatCapacity::from_base(8.314),
    /// );
    /// ```
    pub fn new(
        frequency_factor: ReciprocalTime<T>,
        activation_energy: MolarEnergy<T>,
    ) -> Result<Self, InvalidValue<T>> {
        Self::with_gas_constant(
            frequency_factor,
            activation_energy,
            MOLAR_GAS_CONSTANT.cast(),
        )
    }

    /// Construct a law with an explicit molar gas constant.
    ///
    /// Use this when a published coefficient was identified with a rounded
    /// or non-SI `R`. [`MOLAR_GAS_CONSTANT`] is the SI value;
    /// [`ArrheniusDamage::new`] uses it. A different `R` changes `Ea/(R T)`
    /// and therefore the rate. The parameter precision here is the sample
    /// precision. A different parameter scalar uses
    /// [`ArrheniusDamage::with_parameter_precision`].
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when any parameter is not finite and positive.
    ///
    /// # Examples
    ///
    /// The activation energy and the gas constant do not substitute for each
    /// other. The call below swaps those two arguments:
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::{MolarEnergy, MolarHeatCapacity, ReciprocalTime};
    /// use asclepius::response::thermal::ArrheniusDamage;
    ///
    /// let _ = ArrheniusDamage::with_gas_constant(
    ///     ReciprocalTime::from_base(1.0_f64),
    ///     MolarHeatCapacity::from_base(8.314),
    ///     MolarEnergy::from_base(628_000.0),
    /// );
    /// ```
    pub fn with_gas_constant(
        frequency_factor: ReciprocalTime<T>,
        activation_energy: MolarEnergy<T>,
        gas_constant: MolarHeatCapacity<T>,
    ) -> Result<Self, InvalidValue<T>> {
        assemble(frequency_factor, activation_energy, gas_constant)
    }

    /// Convert accumulated damage to surviving fraction.
    #[must_use]
    pub fn survival(damage: DamageIntegral<T>) -> Probability<T> {
        Probability::from_validated((-damage.get()).exp())
    }

    /// Convert accumulated damage to cell-death probability.
    ///
    /// Evaluates `|expm1(-Omega)|` in the scalar's precision. The exponential
    /// minus one retains changes smaller than the spacing around one, and
    /// the absolute value yields positive zero for either signed zero input.
    #[must_use]
    pub fn kill_probability(damage: DamageIntegral<T>) -> Probability<T> {
        Probability::from_validated((-damage.get()).exp_m1().abs())
    }
}

impl<T: RealField, P: RealField> ArrheniusDamage<T, P> {
    /// Construct a law whose parameters keep their own precision `P`.
    ///
    /// Observations and results use the sample scalar `T`. Published
    /// prefactors can exceed binary32, so `ArrheniusDamage::<f32, f64>`
    /// keeps binary64 parameters for binary32 observations. Supply the
    /// original quantities before any narrowing conversion. Pass
    /// [`MOLAR_GAS_CONSTANT`] cast into `P` for the SI gas constant;
    /// [`ArrheniusDamage::new`] does that when both scalars match.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when any parameter is not finite and positive.
    pub fn with_parameter_precision(
        frequency_factor: ReciprocalTime<P>,
        activation_energy: MolarEnergy<P>,
        gas_constant: MolarHeatCapacity<P>,
    ) -> Result<Self, InvalidValue<P>> {
        assemble(frequency_factor, activation_energy, gas_constant)
    }

    /// Return the frequency factor.
    #[must_use]
    pub const fn frequency_factor(&self) -> ReciprocalTime<P> {
        self.frequency_factor
    }

    /// Return the activation energy.
    #[must_use]
    pub const fn activation_energy(&self) -> MolarEnergy<P> {
        self.activation_energy
    }

    /// Return the molar gas constant.
    #[must_use]
    pub const fn gas_constant(&self) -> MolarHeatCapacity<P> {
        self.gas_constant
    }

    /// Evaluate the instantaneous first-order damage rate.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when the absolute temperature is not finite
    /// and positive or the rate overflows the result precision.
    pub fn rate(
        &self,
        temperature: ThermodynamicTemperature<T>,
    ) -> Result<ReciprocalTime<T>, ResponseError<T>> {
        validation::positive(ValueKind::Temperature, *temperature.as_base())?;
        let second = Time::from_base(1.0);
        let rate: ReciprocalTime<f64> = self.scaled_rate(temperature, second) / second;
        let value = T::from_f64(rate.into_base());
        if value.is_finite() {
            Ok(ReciprocalTime::from_base(value))
        } else {
            Err(ResponseError::NonFiniteResult {
                kind: ValueKind::DamageRate,
                value,
            })
        }
    }

    /// Evaluate one rectangle-rule damage increment.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when the temperature or step lies outside the
    /// finite positive domain or if the increment is non-finite.
    pub fn increment(
        &self,
        temperature: ThermodynamicTemperature<T>,
        step: Time<T>,
    ) -> Result<DamageIntegral<T>, ResponseError<T>> {
        integration::increment(self, temperature, step)
    }

    /// Evaluate any supported uniform temperature observation.
    ///
    /// Borrowed histories and lazy exact-size sample streams share this method
    /// and the same monomorphized integration kernel.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] for an empty observation, invalid
    /// temperature, or non-finite accumulation.
    pub fn evaluate_uniform<O>(&self, observation: O) -> Result<DamageIntegral<T>, ResponseError<T>>
    where
        O: UniformTemperatureObservation<T>,
    {
        integration::evaluate(self, observation)
    }

    /// Evaluate cumulative damage into caller-owned storage.
    ///
    /// The output at index `i` is damage accumulated through sample `i`.
    /// Uses caller-owned storage without allocating or copying the input.
    /// On a sample or arithmetic error, only completed prefixes are written.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] for an empty history, invalid temperature,
    /// non-finite accumulation, or output-length mismatch.
    pub fn cumulative_into<O>(
        &self,
        history: O,
        output: &mut [DamageIntegral<T>],
    ) -> Result<(), ResponseError<T>>
    where
        O: UniformTemperatureObservation<T>,
    {
        integration::cumulative_into(self, history, output)
    }

    // Work in SI. Form the rate times a specified interval before narrowing.
    // The one-second interval gives the numerical rate in inverse seconds.
    #[inline]
    fn scaled_rate(
        &self,
        temperature: ThermodynamicTemperature<T>,
        step: Time<f64>,
    ) -> Dimensionless<f64> {
        let energy = MolarEnergy::from_base(self.activation_energy.into_base().to_f64());
        let gas = MolarHeatCapacity::from_base(self.gas_constant.into_base().to_f64());
        let kelvin = ThermodynamicTemperature::from_base(temperature.into_base().to_f64());
        let denominator: MolarEnergy<f64> = gas * kelvin;
        let normalized: Dimensionless<f64> = if denominator.as_base().is_normal() {
            energy / denominator
        } else {
            // Overflow or gradual underflow in R*T can corrupt a finite quotient.
            let r = gas.into_base();
            let t = kelvin.into_base();
            Dimensionless::from_base((energy.into_base() / r.max(t)) / r.min(t))
        };
        let x = normalized.into_base();
        let a = self.frequency_factor.into_base().to_f64();
        // For positive x the product decreases monotonically. Quartering
        // keeps exp normal throughout the recoverable binary64 range.
        let rate = if x <= 700.0 {
            a * eunomia::FloatElement::exp(-x)
        } else {
            let q = eunomia::FloatElement::exp(-0.25 * x);
            a * q * q * q * q
        };
        if rate < f64::MIN_POSITIVE && step.into_base() > 1.0 {
            // A large step can rescue even a rate rounded to zero.
            // SI numbers below are ratios to 1/s and 1 s, respectively.
            let log_product =
                eunomia::FloatElement::ln(a) + eunomia::FloatElement::ln(step.into_base());
            return Dimensionless::from_base(eunomia::FloatElement::exp(log_product - x));
        }
        ReciprocalTime::from_base(rate) * step
    }
}

impl<T: RealField, P: RealField> ThermalIncrement<T> for ArrheniusDamage<T, P> {
    type Output = DamageIntegral<T>;

    const KIND: ValueKind = ValueKind::DamageIntegral;

    #[inline]
    fn increment_at(&self, temperature: ThermodynamicTemperature<T>, step: Time<T>) -> T {
        let increment = self.scaled_rate(temperature, Time::from_base(step.into_base().to_f64()));
        T::from_f64(increment.into_base())
    }

    #[inline]
    fn from_validated(value: T) -> Self::Output {
        DamageIntegral::from_validated(value)
    }
}

impl<T: RealField, P: RealField> BiologicalResponse<T> for ArrheniusDamage<T, P> {
    type Observation<'a>
        = TemperatureHistory<'a, T>
    where
        Self: 'a,
        T: 'a;
    type Output = DamageIntegral<T>;
    type Error = ResponseError<T>;

    fn evaluate<'a>(
        &'a self,
        observation: Self::Observation<'a>,
    ) -> Result<Self::Output, Self::Error>
    where
        T: 'a,
    {
        self.evaluate_uniform(observation)
    }
}
