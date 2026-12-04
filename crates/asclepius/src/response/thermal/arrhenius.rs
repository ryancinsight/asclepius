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
pub struct ArrheniusDamage<T> {
    frequency_factor: ReciprocalTime<T>,
    activation_energy: MolarEnergy<T>,
    gas_constant: MolarHeatCapacity<T>,
}

impl<T: RealField> ArrheniusDamage<T> {
    /// Construct an Arrhenius damage law.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when any parameter is not finite and positive.
    pub fn new(
        frequency_factor: ReciprocalTime<T>,
        activation_energy: MolarEnergy<T>,
        gas_constant: MolarHeatCapacity<T>,
    ) -> Result<Self, InvalidValue<T>> {
        validation::positive(ValueKind::FrequencyFactor, *frequency_factor.as_base())?;
        validation::positive(ValueKind::ActivationEnergy, *activation_energy.as_base())?;
        validation::positive(ValueKind::GasConstant, *gas_constant.as_base())?;
        Ok(Self {
            frequency_factor,
            activation_energy,
            gas_constant,
        })
    }

    /// Return the frequency factor.
    #[must_use]
    pub const fn frequency_factor(&self) -> ReciprocalTime<T> {
        self.frequency_factor
    }

    /// Return the activation energy.
    #[must_use]
    pub const fn activation_energy(&self) -> MolarEnergy<T> {
        self.activation_energy
    }

    /// Return the molar gas constant.
    #[must_use]
    pub const fn gas_constant(&self) -> MolarHeatCapacity<T> {
        self.gas_constant
    }

    /// Evaluate the instantaneous first-order damage rate.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when the absolute temperature is not finite
    /// and positive.
    pub fn rate(
        &self,
        temperature: ThermodynamicTemperature<T>,
    ) -> Result<ReciprocalTime<T>, ResponseError<T>> {
        validation::positive(ValueKind::Temperature, *temperature.as_base())?;
        Ok(self.rate_validated(temperature))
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

    fn rate_validated(&self, temperature: ThermodynamicTemperature<T>) -> ReciprocalTime<T> {
        let denominator: MolarEnergy<T> = self.gas_constant * temperature;
        let normalized: Dimensionless<T> = self.activation_energy / denominator;
        self.frequency_factor * (-normalized.into_base()).exp()
    }
}

impl<T: RealField> ThermalIncrement<T> for ArrheniusDamage<T> {
    type Output = DamageIntegral<T>;

    const KIND: ValueKind = ValueKind::DamageIntegral;

    #[inline]
    fn increment_at(&self, temperature: ThermodynamicTemperature<T>, step: Time<T>) -> T {
        let increment: Dimensionless<T> = self.rate_validated(temperature) * step;
        increment.into_base()
    }

    #[inline]
    fn from_validated(value: T) -> Self::Output {
        DamageIntegral::from_validated(value)
    }
}

impl<T: RealField> BiologicalResponse<T> for ArrheniusDamage<T> {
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
