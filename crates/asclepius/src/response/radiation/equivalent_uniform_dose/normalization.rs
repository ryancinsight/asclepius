//! Native-precision normalization for the generalized dose power mean.

use eunomia::{NumericElement, RealField};

use super::{DoseMath, arithmetic::use_rounded_ratio, evaluation::Normalization};

pub(super) fn normalize<T: RealField, D, M: DoseMath<T>>(
    samples: &[D],
    dose: impl Fn(&D) -> T,
    exponent: T,
    scale: T,
    positive_count: usize,
) -> (T, Normalization<T>) {
    if exponent.is_sign_negative() {
        oriented::<T, D, M, true>(samples, dose, exponent, scale, positive_count)
    } else {
        oriented::<T, D, M, false>(samples, dose, exponent, scale, positive_count)
    }
}

fn oriented<T: RealField, D, M: DoseMath<T>, const INVERSE: bool>(
    samples: &[D],
    dose: impl Fn(&D) -> T,
    exponent: T,
    scale: T,
    positive_count: usize,
) -> (T, Normalization<T>) {
    let count = samples.len();
    let one = <T as NumericElement>::ONE;
    let zero = <T as NumericElement>::ZERO;
    let magnitude = exponent.abs();
    let inverse_count = T::from_count_reciprocal(count);

    if exponent == one
        && let Some(binary_exponent) = scale.binary_exponent()
    {
        // The arithmetic mean admits exact binary scaling before summing.
        // A scale equal to an arbitrary maximum would round every quotient
        // and can lose an exactly representable arithmetic mean.
        let sum = blocked_sum(samples, |sample| {
            dose(sample).scale_binary(-binary_exponent)
        });
        let normalized = sum / T::from_count(count);
        let value = normalized.scale_binary(binary_exponent);
        let log_mean = M::ln(normalized / scale.scale_binary(-binary_exponent));
        return (
            value,
            Normalization {
                log_mean,
                shift: log_mean,
            },
        );
    }

    // All oriented log ratios are nonpositive. Computing a log ratio
    // before multiplying by |a| preserves distinct adjacent doses even
    // when quotient rounding would change their large-exponent weights.
    let oriented_log = |dose| {
        if INVERSE {
            log_ratio::<T, M>(scale, dose)
        } else {
            log_ratio::<T, M>(dose, scale)
        }
    };

    if magnitude >= one {
        let ratio = |sample: &D| {
            let value = dose(sample);
            if INVERSE {
                scale / value
            } else {
                value / scale
            }
        };
        let sum = if magnitude == one {
            blocked_sum(samples, ratio)
        } else if use_rounded_ratio(magnitude) {
            blocked_sum(samples, |sample| M::pow(ratio(sample), magnitude))
        } else {
            blocked_sum(samples, |sample| {
                M::exp(magnitude * oriented_log(dose(sample)))
            })
        };
        let mean = sum * inverse_count;
        // An extremal sample contributes one, so the mean is nonzero.
        // The root amplifies the moment's relative error by at most one.
        let log_mean = M::ln(mean);
        let shift = log_mean / exponent;
        let value = if magnitude == one {
            scale * if INVERSE { mean.recip() } else { mean }
        } else {
            rescale_exp::<T, M>(scale, shift)
        };
        return (value, Normalization { log_mean, shift });
    }

    let logs = samples
        .iter()
        .map(&dose)
        .filter(|&value| value != zero)
        .map(oriented_log);
    let positive_reciprocal = T::from_count_reciprocal(positive_count);
    let scaled_deviation = compensated_sum(logs.clone().map(|log| {
        let product = magnitude * log;
        // expm1(x)/x tends to one. The factored form still retains log
        // when forming x underflows at very small nonzero exponents.
        if product == zero {
            log
        } else {
            log * (M::exp_m1(product) / product)
        }
    })) * positive_reciprocal;
    let deviation = magnitude * scaled_deviation;
    let half = T::from_f64(0.5);

    let (positive_log_mean, positive_shift) = if deviation >= -half {
        let log_mean = M::ln_1p(deviation);
        let shift = if deviation == zero {
            scaled_deviation
        } else {
            scaled_deviation * (log_mean / deviation)
        };
        (log_mean, shift)
    } else {
        // The canceled denominator is bounded away from one on this side;
        // at least one unit weight keeps the direct positive mean nonzero.
        let mean = compensated_sum(logs.map(|log| M::exp(magnitude * log))) * positive_reciprocal;
        let log_mean = M::ln(mean);
        (log_mean, log_mean / magnitude)
    };

    // A zero dose contributes zero power for positive a. Separate its
    // count from the small deviations so a nearly empty positive set
    // cannot turn a rounded mean displacement into exactly -1.
    let zero_count = count - positive_count;
    let log_fraction = if zero_count < positive_count {
        M::ln_1p(-T::from_count(zero_count) * inverse_count)
    } else {
        M::ln(T::from_count(positive_count) * inverse_count)
    };
    let log_mean = positive_log_mean + log_fraction;
    let shift = positive_shift + log_fraction / magnitude;
    let shift = if INVERSE { -shift } else { shift };
    (
        rescale_exp::<T, M>(scale, shift),
        Normalization { log_mean, shift },
    )
}

#[inline]
pub(super) fn log_ratio<T: RealField, M: DoseMath<T>>(numerator: T, denominator: T) -> T {
    let half = T::from_f64(0.5);
    if numerator >= denominator * half && denominator >= numerator * half {
        // Sterbenz subtraction retains adjacent doses even if their quotient
        // rounds to one. The logarithm sees the displacement directly.
        return M::ln_1p((numerator - denominator) / denominator);
    }
    let ratio = numerator / denominator;
    if ratio >= T::EPSILON && ratio.is_finite() {
        M::ln(ratio)
    } else {
        // In this range the logarithms are separated and their difference
        // survives even if the quotient underflows or overflows.
        M::ln(numerator) - M::ln(denominator)
    }
}

fn rescale_exp<T: RealField, M: DoseMath<T>>(scale: T, shift: T) -> T {
    let factor = M::exp(shift);
    if factor >= T::EPSILON && factor.is_finite() {
        scale * factor
    } else {
        // Carry the scale into the exponent before the final exponential
        // when the intermediate ratio would lose range or precision.
        M::exp(M::ln(scale) + shift)
    }
}

// Ordinary weights are nonnegative. Sum blocks of eight before the
// compensated reduction. Each block incurs at most gamma_7 relative
// summation error, and the longer accumulation keeps its compensation.
#[inline]
fn blocked_sum<T: RealField, D>(samples: &[D], weight: impl Fn(&D) -> T) -> T {
    let zero = <T as NumericElement>::ZERO;
    compensated_sum(samples.chunks(8).map(|chunk| {
        chunk
            .iter()
            .fold(zero, |subtotal, sample| subtotal + weight(sample))
    }))
}

#[inline]
fn compensated_sum<T: RealField>(values: impl Iterator<Item = T>) -> T {
    let mut sum = <T as NumericElement>::ZERO;
    let mut correction = sum;
    for value in values {
        let corrected = value - correction;
        let next = sum + corrected;
        correction = (next - sum) - corrected;
        sum = next;
    }
    sum
}
