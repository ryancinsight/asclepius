//! Uniform rectangle integration for nonnegative thermal laws.

use aequitas::systems::si::quantities::{ThermodynamicTemperature, Time};
use eunomia::{NumericElement, RealField};

use crate::{
    summation::BlockedSum,
    value::{ResponseError, ValueKind, validation},
};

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

/// Accumulate rectangle increments and report compensated prefixes.
///
/// # Theorem: bounded error and monotone prefixes
///
/// Increments are nonnegative, so the exact prefix sums `S_k` are
/// non-decreasing and the shared [`BlockedSum`] keeps each running estimate
/// `e_k` within `(gamma_7 + 3u + O(k u^2)) S_k` of `S_k` (its bound plus the
/// rounding of the estimate), also when an increment is below half an ulp of
/// the running sum, where a plain sum stops advancing. The estimate can step
/// down by an ulp when a block closes, so the reported prefix is
/// `p_k = max(p_(k-1), e_k)`, which is non-decreasing by construction. Since
/// every `e_j` with `j <= k` lies within that bound of `S_j <= S_k`, the clamp
/// never moves `p_k` further above `S_k` than the bound, nor below `e_k`.
/// The final value equals the last prefix, so `evaluate` and
/// `cumulative_into` agree bitwise.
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
    let mut sum = BlockedSum::<T>::new();
    let mut prefix = <T as NumericElement>::ZERO;
    for (index, temperature) in history.into_samples().enumerate() {
        validation::positive(ValueKind::Temperature, temperature.into_base())
            .map_err(|source| ResponseError::InvalidObservation { index, source })?;

        // A non-finite increment propagates into the running estimate, so one
        // check covers both the increment and an overflowing sum.
        let estimate = finite(sum.add(law.increment_at(temperature, step)), L::KIND)?;
        if estimate > prefix {
            prefix = estimate;
        }
        write_prefix(index, prefix);
    }
    Ok(prefix)
}

#[inline]
pub(super) fn finite<T: RealField>(value: T, kind: ValueKind) -> Result<T, ResponseError<T>> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ResponseError::NonFiniteResult { kind, value })
    }
}
