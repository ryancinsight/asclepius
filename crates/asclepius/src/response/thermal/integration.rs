//! Uniform rectangle integration for nonnegative thermal laws.

use aequitas::systems::si::quantities::{ThermodynamicTemperature, Time};
use eunomia::{NumericElement, RealField};

use crate::value::{ResponseError, ValueKind, validation};

use super::UniformTemperatureObservation;

/// The law computes a nonnegative increment or an IEEE non-finite failure
/// from a validated positive temperature and time step.
pub(super) trait ThermalIncrement<T: RealField> {
    type Output;

    const KIND: ValueKind;

    fn increment_at(&self, temperature: ThermodynamicTemperature<T>, step: Time<T>) -> T;

    fn from_validated(value: T) -> Self::Output;
}

#[inline]
pub(super) fn increment<T: RealField, L: ThermalIncrement<T>>(
    law: &L,
    temperature: ThermodynamicTemperature<T>,
    step: Time<T>,
) -> Result<L::Output, ResponseError<T>> {
    validation::positive(ValueKind::Temperature, temperature.into_base())?;
    validation::positive(ValueKind::TimeStep, step.into_base())?;
    finite(law.increment_at(temperature, step), L::KIND).map(L::from_validated)
}

#[inline]
pub(super) fn evaluate<T: RealField, L: ThermalIncrement<T>>(
    law: &L,
    history: impl UniformTemperatureObservation<T>,
) -> Result<L::Output, ResponseError<T>> {
    integrate(law, history, |_, _| {}).map(L::from_validated)
}

#[inline]
pub(super) fn cumulative_into<T: RealField, L: ThermalIncrement<T>>(
    law: &L,
    history: impl UniformTemperatureObservation<T>,
    output: &mut [L::Output],
) -> Result<(), ResponseError<T>> {
    if output.len() != history.len() {
        return Err(ResponseError::OutputLength {
            expected: history.len(),
            actual: output.len(),
        });
    }
    integrate(law, history, |index, value| {
        output[index] = L::from_validated(value);
    })?;
    Ok(())
}

#[inline]
fn integrate<T: RealField, L: ThermalIncrement<T>>(
    law: &L,
    history: impl UniformTemperatureObservation<T>,
    mut write_prefix: impl FnMut(usize, T),
) -> Result<T, ResponseError<T>> {
    if history.is_empty() {
        return Err(ResponseError::EmptyObservation);
    }

    let step = history.step();
    let mut sum = <T as NumericElement>::ZERO;
    for (index, temperature) in history.into_samples().enumerate() {
        validation::positive(ValueKind::Temperature, temperature.into_base())
            .map_err(|source| ResponseError::InvalidObservation { index, source })?;

        // The prefix starts at zero. A finite nonnegative increment can only
        // produce a nonnegative sum, and a non-finite increment propagates
        // through addition to the finite prefix. A single finiteness check
        // validates both operations while preserving native rounding order.
        sum = finite(sum + law.increment_at(temperature, step), L::KIND)?;
        write_prefix(index, sum);
    }
    Ok(sum)
}

#[inline]
pub(super) fn finite<T: RealField>(value: T, kind: ValueKind) -> Result<T, ResponseError<T>> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ResponseError::NonFiniteResult { kind, value })
    }
}
