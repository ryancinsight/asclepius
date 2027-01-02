use core::marker::PhantomData;

use aequitas::systems::si::quantities::AbsorbedDose;
use eunomia::{NumericElement, RealField};

use crate::response::log_ratio::log_ratio_with;

use super::{DoseMath, ScalarDoseMath, arithmetic::use_rounded_ratio};

#[derive(Clone, Copy, Debug)]
pub(super) struct Normalization<T> {
    pub(super) log_mean: T,
    pub(super) shift: T,
}

/// A gEUD value and the normalization state for its analytical dose gradient.
///
/// The state has constant size. It retains the normalized logarithmic mean
/// so sensitivities do not have to recover power weights from a rounded
/// output dose.
#[derive(Clone, Copy, Debug)]
pub struct EquivalentDoseEvaluation<T, M = ScalarDoseMath> {
    dose: AbsorbedDose<T>,
    scale: T,
    exponent: T,
    inverse_count: T,
    normalization: Normalization<T>,
    ratio_gradient_scale: Option<T>,
    math: PhantomData<M>,
}

impl<T: RealField, M: DoseMath<T>> EquivalentDoseEvaluation<T, M> {
    pub(super) fn new(
        dose: T,
        scale: T,
        exponent: T,
        count: usize,
        normalization: Normalization<T>,
    ) -> Self {
        let inverse_count = T::from_count_reciprocal(count);
        let magnitude = exponent.abs();
        let ratio_gradient_scale = (magnitude >= <T as NumericElement>::ONE
            && use_rounded_ratio(magnitude))
        .then(|| inverse_count * M::exp(normalization.shift - normalization.log_mean));
        Self {
            dose: AbsorbedDose::from_base(dose),
            scale,
            exponent,
            inverse_count,
            normalization,
            ratio_gradient_scale,
            math: PhantomData,
        }
    }

    /// Return the evaluated equivalent absorbed dose.
    #[must_use]
    pub const fn dose(&self) -> AbsorbedDose<T> {
        self.dose
    }

    /// Return the dimensionless partial derivative for a sample in the
    /// original observation.
    ///
    /// For `l = log(D/s)` and `L = log(mean(exp(a log(D/s))))` the
    /// derivative is `exp((a-1) l + L/a - L) / N`. The reference dose
    /// `s` is held fixed because any positive choice gives the same mean.
    ///
    /// Supply an original sample. With some positive doses, the one-sided
    /// derivative at zero is zero for `a > 1`, `1/N` for `a = 1`,
    /// and positive infinity for `0 < a < 1`. An all-zero observation
    /// of multiple elements has undefined derivatives outside the
    /// arithmetic mean and returns NaN. A singleton has derivative one.
    #[inline]
    #[must_use]
    pub fn partial(&self, sample: AbsorbedDose<T>) -> T {
        let one = <T as NumericElement>::ONE;
        let zero = <T as NumericElement>::ZERO;
        if self.exponent == one || self.inverse_count == one {
            return self.inverse_count;
        }
        if self.scale == zero {
            return T::NAN;
        }
        let sample = sample.into_base();
        if sample == zero {
            return if self.exponent > one {
                zero
            } else {
                T::INFINITY
            };
        }

        if let Some(factor) = self.ratio_gradient_scale {
            let ratio = sample / self.scale;
            if ratio >= T::EPSILON && ratio.is_finite() {
                let power = M::pow(ratio, self.exponent - one);
                if power >= T::EPSILON && power.is_finite() {
                    return factor * power;
                }
            }
        }

        let log_sample = log_ratio_with::<T, M>(sample, self.scale);
        let offset = self.normalization.shift - self.normalization.log_mean;
        let log_derivative = (self.exponent - one).scalar_fmadd(log_sample, offset);
        let unscaled = M::exp(log_derivative);
        if unscaled >= T::EPSILON && unscaled.is_finite() {
            unscaled * self.inverse_count
        } else {
            M::exp(log_derivative + M::ln(self.inverse_count))
        }
    }
}
