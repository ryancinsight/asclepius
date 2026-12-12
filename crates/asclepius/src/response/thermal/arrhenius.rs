use aequitas::systems::si::quantities::{
    Dimensionless, MolarEnergy, MolarHeatCapacity, ReciprocalTime, ThermodynamicTemperature, Time,
};
use eunomia::{NumericElement, RealField};

use crate::{
    BiologicalResponse,
    value::{DamageIntegral, InvalidValue, Probability, ResponseError, ValueKind, validation},
};

use super::{TemperatureHistory, UniformTemperatureObservation};

/// First-order Arrhenius thermal-damage law.
///
/// `T` controls observations, results and ordered accumulation. Parameters
/// use `P` (default `T`). Arithmetic through each increment uses binary64.
/// See [`ArrheniusDamage::from_f64_parameters`] for large prefactors.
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

impl<T: RealField> ArrheniusDamage<T> {
    /// Construct a law with the sample precision for all three parameters.
    ///
    /// # Errors
    ///
    /// Rejects non-positive or non-finite parameters.
    pub fn new(
        frequency_factor: ReciprocalTime<T>,
        activation_energy: MolarEnergy<T>,
        gas_constant: MolarHeatCapacity<T>,
    ) -> Result<Self, InvalidValue<T>> {
        Self::validated(frequency_factor, activation_energy, gas_constant)
    }

    /// Keep published parameters in binary64 even for binary32 observations.
    /// Supply the original quantities before any narrowing conversion.
    ///
    /// # Errors
    ///
    /// Rejects non-positive or non-finite parameters.
    pub fn from_f64_parameters(
        frequency_factor: ReciprocalTime<f64>,
        activation_energy: MolarEnergy<f64>,
        gas_constant: MolarHeatCapacity<f64>,
    ) -> Result<ArrheniusDamage<T, f64>, InvalidValue<f64>> {
        ArrheniusDamage::validated(frequency_factor, activation_energy, gas_constant)
    }

    /// Convert accumulated damage to surviving fraction.
    #[must_use]
    pub fn survival(damage: DamageIntegral<T>) -> Probability<T> {
        Probability::from_validated((-damage.get()).exp())
    }

    /// Convert accumulated damage to cell-death probability.
    #[must_use]
    pub fn kill_probability(damage: DamageIntegral<T>) -> Probability<T> {
        Probability::from_validated((-damage.get()).exp_m1().abs())
    }
}

impl<T: RealField, P: RealField> ArrheniusDamage<T, P> {
    /// Construct an Arrhenius damage law.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when any parameter is not finite and positive.
    fn validated(
        frequency_factor: ReciprocalTime<P>,
        activation_energy: MolarEnergy<P>,
        gas_constant: MolarHeatCapacity<P>,
    ) -> Result<Self, InvalidValue<P>> {
        validation::positive(ValueKind::FrequencyFactor, *frequency_factor.as_base())?;
        validation::positive(ValueKind::ActivationEnergy, *activation_energy.as_base())?;
        validation::positive(ValueKind::GasConstant, *gas_constant.as_base())?;
        Ok(Self {
            sample: core::marker::PhantomData,
            frequency_factor,
            activation_energy,
            gas_constant,
        })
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
    /// finite positive domain.
    pub fn increment(
        &self,
        temperature: ThermodynamicTemperature<T>,
        step: Time<T>,
    ) -> Result<DamageIntegral<T>, ResponseError<T>> {
        validation::positive(ValueKind::Temperature, *temperature.as_base())?;
        validation::positive(ValueKind::TimeStep, *step.as_base())?;
        self.increment_validated(temperature, step)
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
        self.integrate(observation, &mut DiscardDamage)
    }

    /// Evaluate cumulative damage into caller-owned storage.
    ///
    /// The output at index `i` is damage accumulated through sample `i`.
    /// No allocation or input copy occurs.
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
        if output.len() != history.len() {
            return Err(ResponseError::OutputLength {
                expected: history.len(),
                actual: output.len(),
            });
        }
        let mut sink = DamageSlice(output);
        self.integrate(history, &mut sink)?;
        Ok(())
    }

    fn integrate<O, S>(
        &self,
        history: O,
        sink: &mut S,
    ) -> Result<DamageIntegral<T>, ResponseError<T>>
    where
        O: UniformTemperatureObservation<T>,
        S: DamageSink<T>,
    {
        if history.is_empty() {
            return Err(ResponseError::EmptyObservation);
        }

        let step = history.step();
        let mut accumulated = <T as NumericElement>::ZERO;
        for (index, temperature) in history.into_samples().enumerate() {
            validation::positive(ValueKind::Temperature, *temperature.as_base())
                .map_err(|source| ResponseError::InvalidObservation { index, source })?;
            accumulated += self.increment_validated(temperature, step)?.get();
            if !accumulated.is_finite() {
                return Err(ResponseError::NonFiniteResult {
                    kind: ValueKind::DamageIntegral,
                    value: accumulated,
                });
            }
            let damage = DamageIntegral::new(accumulated)?;
            sink.write(index, damage);
        }
        DamageIntegral::new(accumulated).map_err(ResponseError::from)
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

    fn increment_validated(
        &self,
        temperature: ThermodynamicTemperature<T>,
        step: Time<T>,
    ) -> Result<DamageIntegral<T>, ResponseError<T>> {
        let increment = self.scaled_rate(temperature, Time::from_base(step.into_base().to_f64()));
        let increment = T::from_f64(increment.into_base());
        if !increment.is_finite() {
            return Err(ResponseError::NonFiniteResult {
                kind: ValueKind::DamageIntegral,
                value: increment,
            });
        }
        DamageIntegral::new(increment).map_err(ResponseError::from)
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
        self.integrate(observation, &mut DiscardDamage)
    }
}

trait DamageSink<T> {
    fn write(&mut self, index: usize, damage: DamageIntegral<T>);
}

struct DiscardDamage;

impl<T> DamageSink<T> for DiscardDamage {
    #[inline]
    fn write(&mut self, _index: usize, _damage: DamageIntegral<T>) {}
}

struct DamageSlice<'output, T>(&'output mut [DamageIntegral<T>]);

impl<T: Copy> DamageSink<T> for DamageSlice<'_, T> {
    #[inline]
    fn write(&mut self, index: usize, damage: DamageIntegral<T>) {
        self.0[index] = damage;
    }
}
