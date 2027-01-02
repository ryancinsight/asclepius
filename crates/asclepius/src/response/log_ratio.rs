//! Shared Sterbenz-guarded logarithmic ratio helper.

use eunomia::RealField;

use super::radiation::{DoseMath, ScalarDoseMath};

/// Compute `ln(numerator / denominator)` using the scalar provider's
/// transcendentals.
#[inline]
pub(crate) fn log_ratio<T: RealField>(numerator: T, denominator: T) -> T {
    log_ratio_with::<T, ScalarDoseMath>(numerator, denominator)
}

/// Compute `ln(numerator / denominator)` for finite positive operands using
/// the caller-supplied [`DoseMath`] implementation.
///
/// Within a factor of two, tested via exact subtraction (`hi - lo <= lo`) so
/// subnormals cannot underflow a `* 0.5` bound, Sterbenz's lemma guarantees
/// `hi - lo` is exact and `ln_1p` sees the displacement without cancellation.
/// Outside that window, `ln(ratio)` is used while `ratio` stays finite and
/// within `[T::EPSILON, T::EPSILON.recip()]`; otherwise the separated
/// logarithms `ln(numerator) - ln(denominator)` survive quotient underflow or
/// overflow.
#[inline]
pub(crate) fn log_ratio_with<T: RealField, M: DoseMath<T>>(numerator: T, denominator: T) -> T {
    if numerator <= denominator {
        let difference = denominator - numerator;
        if difference == T::ZERO {
            return T::ZERO;
        }
        if difference <= numerator {
            return M::ln_1p(-difference / denominator);
        }
        let ratio = numerator / denominator;
        if ratio >= T::EPSILON && ratio.is_finite() {
            M::ln(ratio)
        } else {
            M::ln(numerator) - M::ln(denominator)
        }
    } else {
        let difference = numerator - denominator;
        if difference <= denominator {
            return M::ln_1p(difference / denominator);
        }
        let reciprocal = numerator / denominator;
        if reciprocal.is_finite() && reciprocal <= T::EPSILON.recip() {
            M::ln(reciprocal)
        } else {
            M::ln(numerator) - M::ln(denominator)
        }
    }
}
