use aequitas::systems::si::{
    quantities::{Dimensionless, ThermodynamicTemperature, Time},
    units::{DegreeCelsius, Kelvin},
};
use eunomia::{NumericElement, RealField, UnitScalar};

use crate::{
    BiologicalResponse,
    value::{
        CompensationFactor, EquivalentExposure, InvalidValue, ResponseError, ValueKind, validation,
    },
};

use super::{
    TemperatureHistory, UniformTemperatureObservation,
    integration::{self, ThermalIncrement},
};

/// Cumulative equivalent minutes at 43 degrees Celsius.
///
/// For reference temperature `T_ref`, uniform step `dt`, and compensation
/// factor `R(T)`, the discrete exposure is
/// `sum dt R(T_i)^(T_ref - T_i)`.
///
/// # Theorem: canonical reference cases
///
/// With `T_ref = 43 C`, `R = 0.5` at and above the reference, and `R = 0.25`
/// below it, one minute at 43 C contributes one equivalent minute, one minute
/// at 44 C contributes two, and one minute at 42 C contributes one quarter.
///
/// # Theorem: monotonic accumulation
///
/// `dt > 0` and `0 < R <= 1` make every exponential factor and increment
/// positive. Cumulative equivalent exposure is therefore non-negative and
/// non-decreasing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cem43<T> {
    reference: ThermodynamicTemperature<T>,
    at_or_above: CompensationFactor<T>,
    below: CompensationFactor<T>,
}

impl<T: RealField + UnitScalar> Cem43<T> {
    /// Construct a cumulative-equivalent-exposure law.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `reference` is not finite and positive.
    pub fn new(
        reference: ThermodynamicTemperature<T>,
        at_or_above: CompensationFactor<T>,
        below: CompensationFactor<T>,
    ) -> Result<Self, InvalidValue<T>> {
        validation::positive(ValueKind::Temperature, *reference.as_base())?;
        Ok(Self {
            reference,
            at_or_above,
            below,
        })
    }

    /// Construct the Sapareto-Dewey 43 degree Celsius convention.
    ///
    /// The reference is `43 °C` through [`DegreeCelsius`], the affine Celsius
    /// unit. A one-degree Celsius interval equals one kelvin.
    #[must_use]
    pub fn canonical() -> Self {
        Self {
            reference: ThermodynamicTemperature::from_affine_unit::<DegreeCelsius>(T::from_f64(
                43.0,
            )),
            at_or_above: CompensationFactor::from_validated(T::from_f64(0.5)),
            below: CompensationFactor::from_validated(T::from_f64(0.25)),
        }
    }

    /// Return the reference temperature.
    #[must_use]
    pub const fn reference(&self) -> ThermodynamicTemperature<T> {
        self.reference
    }

    /// Evaluate the instantaneous equivalent-exposure rate.
    ///
    /// The result is the ratio of equivalent exposure to elapsed time. It is
    /// one at the reference temperature, doubles for every degree above the
    /// canonical reference, and quarters for every degree below it.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when `temperature` is outside the finite
    /// positive domain or the rate is non-finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use aequitas::systems::si::quantities::ThermodynamicTemperature;
    /// use asclepius::response::thermal::Cem43;
    ///
    /// let rate = Cem43::canonical()
    ///     .rate(ThermodynamicTemperature::from_base(317.15_f64))
    ///     .expect("valid temperature");
    /// assert_eq!(rate.into_base(), 2.0);
    /// ```
    pub fn rate(
        &self,
        temperature: ThermodynamicTemperature<T>,
    ) -> Result<Dimensionless<T>, ResponseError<T>> {
        validation::positive(ValueKind::Temperature, *temperature.as_base())?;
        let rate = self.rate_validated(temperature);
        integration::finite(rate.into_base(), ValueKind::EquivalentExposure)
            .map(Dimensionless::from_base)
    }

    /// Evaluate one uniform-step exposure increment.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] when the temperature or step lies outside the
    /// law's finite positive domain or the increment is non-finite.
    ///
    /// # Examples
    ///
    /// ```
    /// use aequitas::systems::si::quantities::{ThermodynamicTemperature, Time};
    /// use asclepius::response::thermal::Cem43;
    ///
    /// let increment = Cem43::canonical()
    ///     .increment(
    ///         ThermodynamicTemperature::from_base(317.15_f64),
    ///         Time::from_base(60.0),
    ///     )
    ///     .expect("valid observation");
    /// assert_eq!(increment.get().into_base(), 120.0);
    /// ```
    pub fn increment(
        &self,
        temperature: ThermodynamicTemperature<T>,
        step: Time<T>,
    ) -> Result<EquivalentExposure<T>, ResponseError<T>> {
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
    pub fn evaluate_uniform<O>(
        &self,
        observation: O,
    ) -> Result<EquivalentExposure<T>, ResponseError<T>>
    where
        O: UniformTemperatureObservation<T>,
    {
        integration::evaluate(self, observation)
    }

    /// Evaluate cumulative equivalent exposure into caller-owned storage.
    ///
    /// On a sample or arithmetic error, only completed prefixes are written.
    ///
    /// # Errors
    ///
    /// Returns [`ResponseError`] for an empty history, invalid temperature,
    /// non-finite accumulation, or output-length mismatch.
    pub fn cumulative_into<O>(
        &self,
        history: O,
        output: &mut [EquivalentExposure<T>],
    ) -> Result<(), ResponseError<T>>
    where
        O: UniformTemperatureObservation<T>,
    {
        integration::cumulative_into(self, history, output)
    }

    #[inline]
    fn factor_and_exponent(&self, temperature: ThermodynamicTemperature<T>) -> (T, T) {
        let factor = if temperature >= self.reference {
            self.at_or_above.get()
        } else {
            self.below.get()
        };
        // R is per degree. The exponent is the temperature difference in
        // kelvin, which is the same number of degrees Celsius. `Kelvin` on a
        // difference does not apply the ice-point offset.
        let exponent = (self.reference - temperature).in_unit::<Kelvin>();
        (factor, exponent)
    }

    // Keep one transcendental rate body per scalar across the iterator
    // specializations. Inlining this boundary regresses binary64 throughput.
    #[inline(never)]
    fn rate_validated(&self, temperature: ThermodynamicTemperature<T>) -> Dimensionless<T> {
        let (factor, exponent) = self.factor_and_exponent(temperature);
        Dimensionless::from_base(factor.powf(exponent))
    }

    #[cold]
    #[inline(never)]
    fn increment_log_space(
        &self,
        temperature: ThermodynamicTemperature<T>,
        step: Time<T>,
        rate: Dimensionless<T>,
    ) -> T {
        let (factor, exponent) = self.factor_and_exponent(temperature);
        if factor == <T as NumericElement>::ONE {
            return (step * rate).into_base();
        }
        (step.into_base().ln() + exponent * factor.ln()).exp()
    }
}

impl<T: RealField + UnitScalar> ThermalIncrement<T> for Cem43<T> {
    type Output = EquivalentExposure<T>;

    const KIND: ValueKind = ValueKind::EquivalentExposure;

    #[inline]
    fn increment_at(&self, temperature: ThermodynamicTemperature<T>, step: Time<T>) -> T {
        let rate = self.rate_validated(temperature);
        let rate_value = rate.into_base();
        if !rate_value.is_finite() || rate_value < T::MIN_POSITIVE {
            return self.increment_log_space(temperature, step, rate);
        }
        (step * rate).into_base()
    }

    #[inline]
    fn from_validated(value: T) -> Self::Output {
        EquivalentExposure::from_validated(Time::from_base(value))
    }
}

impl<T: RealField + UnitScalar> BiologicalResponse<T> for Cem43<T> {
    type Observation<'a>
        = TemperatureHistory<'a, T>
    where
        Self: 'a,
        T: 'a;
    type Output = EquivalentExposure<T>;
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
