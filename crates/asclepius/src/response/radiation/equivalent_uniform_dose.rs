use aequitas::systems::si::quantities::AbsorbedDose;
use eunomia::{NumericElement, RealField};

use crate::{
    BiologicalResponse,
    value::{InvalidValue, ResponseError, ValueConstraint, ValueKind, VolumeEffect},
};

use super::validation;

mod arithmetic;
mod evaluation;
mod normalization;

pub use arithmetic::{DoseMath, ScalarDoseMath};
pub use evaluation::EquivalentDoseEvaluation;
use evaluation::Normalization;

/// Generalized equivalent uniform dose (gEUD) power-mean law.
///
/// For absorbed doses `D_i >= 0` and finite non-zero exponent `a`,
///
/// `gEUD = ((1/N) sum_i D_i^a)^(1/a)`.
///
/// # Theorem: generalized-mean bounds
///
/// For positive observations and finite `a != 0`, the generalized-mean
/// inequality gives `min(D) <= gEUD <= max(D)`. A uniform observation therefore
/// returns that dose exactly up to native floating-point rounding.
///
/// # Theorem: positive homogeneity
///
/// For `c >= 0`, substituting `c D_i` and factoring `c^a` out of the mean gives
/// `gEUD(c D) = c gEUD(D)`. The implementation performs this factorization
/// explicitly by normalizing with the maximum dose for positive `a` and the
/// minimum dose for negative `a`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeneralizedEquivalentUniformDose<T> {
    volume_effect: VolumeEffect<T>,
}

impl<T: RealField> GeneralizedEquivalentUniformDose<T> {
    /// Construct from a validated volume-effect exponent.
    #[must_use]
    pub const fn new(volume_effect: VolumeEffect<T>) -> Self {
        Self { volume_effect }
    }

    /// Return the volume-effect exponent.
    #[must_use]
    pub const fn volume_effect(&self) -> VolumeEffect<T> {
        self.volume_effect
    }

    /// Evaluate a slice whose elements map to typed dose samples.
    ///
    /// The projection must produce the same dose on each read of an element.
    /// The implementation revisits the slice for normalization and keeps
    /// constant-size state without allocating or copying the observation.
    ///
    /// # Errors
    ///
    /// Returns a typed failure for an empty observation, invalid dose, or
    /// indeterminate numerical result.
    ///
    /// # Examples
    ///
    /// ```
    /// use aequitas::systems::si::{quantities::AbsorbedDose, units::Gray};
    /// use asclepius::{VolumeEffect, response::radiation::{
    ///     GeneralizedEquivalentUniformDose, ScalarDoseMath,
    /// }};
    ///
    /// let doses = [3.0_f64, 4.0];
    /// let law = GeneralizedEquivalentUniformDose::new(
    ///     VolumeEffect::new(1.0).expect("nonzero exponent"),
    /// );
    /// let evaluation = law.evaluate_mapped(
    ///     &doses,
    ///     |&value| AbsorbedDose::from_unit::<Gray>(value),
    ///     ScalarDoseMath,
    /// ).expect("nonnegative doses");
    /// assert_eq!(evaluation.dose().into_base(), 3.5);
    /// assert_eq!(evaluation.partial(AbsorbedDose::from_unit::<Gray>(4.0)), 0.5);
    /// ```
    #[inline]
    pub fn evaluate_mapped<D, M: DoseMath<T>>(
        &self,
        samples: &[D],
        dose: impl Fn(&D) -> AbsorbedDose<T>,
        _math: M,
    ) -> Result<EquivalentDoseEvaluation<T, M>, ResponseError<T>> {
        if samples.is_empty() {
            return Err(ResponseError::EmptyObservation);
        }

        let zero = <T as NumericElement>::ZERO;
        let exponent = self.volume_effect.get();
        let negative = exponent.is_sign_negative();
        let mut minimum = T::max_value();
        let mut maximum = zero;
        let count_zeros = negative || exponent.abs() < <T as NumericElement>::ONE;
        let mut zero_count = 0;
        for (index, sample) in samples.iter().enumerate() {
            let value = validation::non_negative_dose(dose(sample))
                .map_err(|source| ResponseError::InvalidObservation { index, source })?;
            if count_zeros && value == zero {
                if negative {
                    return Err(ResponseError::InvalidObservation {
                        index,
                        source: InvalidValue::new(
                            ValueKind::AbsorbedDose,
                            value,
                            ValueConstraint::FinitePositive,
                        ),
                    });
                }
                zero_count += 1;
            }
            minimum = minimum.min_scalar(value);
            maximum = maximum.max_scalar(value);
        }

        let count = samples.len();
        if maximum == zero {
            return Ok(EquivalentDoseEvaluation::new(
                zero,
                zero,
                exponent,
                count,
                Normalization {
                    log_mean: zero,
                    shift: zero,
                },
            ));
        }
        let scale = if negative { minimum } else { maximum };
        let (value, state) = if minimum == maximum {
            (
                maximum,
                Normalization {
                    log_mean: zero,
                    shift: zero,
                },
            )
        } else {
            normalization::normalize::<T, D, M>(
                samples,
                |sample| dose(sample).into_base(),
                exponent,
                scale,
                count - zero_count,
            )
        };
        if value.is_nan() {
            return Err(ResponseError::NonFiniteResult {
                kind: ValueKind::AbsorbedDose,
                value,
            });
        }

        // The generalized mean lies in this closed interval. Restrict
        // outward rounding, including overflow next to a finite maximum.
        let value = value.max_scalar(minimum).min_scalar(maximum);
        Ok(EquivalentDoseEvaluation::new(
            value, scale, exponent, count, state,
        ))
    }
}

impl<T: RealField> BiologicalResponse<T> for GeneralizedEquivalentUniformDose<T> {
    type Observation<'a>
        = &'a [AbsorbedDose<T>]
    where
        Self: 'a,
        T: 'a;
    type Output = AbsorbedDose<T>;
    type Error = ResponseError<T>;

    #[inline]
    fn evaluate<'a>(
        &'a self,
        observation: Self::Observation<'a>,
    ) -> Result<Self::Output, Self::Error>
    where
        T: 'a,
    {
        u32::try_from(observation.len()).map_err(|_| ResponseError::ObservationTooLong {
            length: observation.len(),
            maximum: u32::MAX,
        })?;
        self.evaluate_mapped(observation, |&sample| sample, ScalarDoseMath)
            .map(|evaluation| evaluation.dose())
    }
}
