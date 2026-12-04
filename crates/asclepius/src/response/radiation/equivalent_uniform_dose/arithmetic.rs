use eunomia::RealField;

/// Native-precision transcendental operations used by the power mean.
///
/// Implementations follow IEEE special-value semantics and preserve the
/// precision of `T`. In particular, `exp_m1` and `ln_1p` retain the
/// displacement near zero. The strategy has no runtime dispatch.
pub trait DoseMath<T: RealField>: Copy {
    /// Compute the exponential.
    fn exp(value: T) -> T;

    /// Compute the exponential minus one, including small displacements.
    fn exp_m1(value: T) -> T;

    /// Compute the natural logarithm.
    fn ln(value: T) -> T;

    /// Compute the natural logarithm of one plus the displacement.
    fn ln_1p(value: T) -> T;

    /// Raise a nonnegative value to a real power.
    fn pow(base: T, exponent: T) -> T;
}

/// Use the scalar provider's native transcendental operations.
#[derive(Clone, Copy, Debug)]
pub struct ScalarDoseMath;

impl<T: RealField> DoseMath<T> for ScalarDoseMath {
    #[inline]
    fn exp(value: T) -> T {
        value.exp()
    }

    #[inline]
    fn exp_m1(value: T) -> T {
        value.exp_m1()
    }

    #[inline]
    fn ln(value: T) -> T {
        value.ln()
    }

    #[inline]
    fn ln_1p(value: T) -> T {
        value.ln_1p()
    }

    #[inline]
    fn pow(base: T, exponent: T) -> T {
        base.powf(exponent)
    }
}

// With a normally represented ratio the first-order sensitivity of x^a
// to rounding x is |a|. A budget of 2 eps (4 unit roundoffs) at this
// conversion gives the largest admitted magnitude for the ratio path.
#[inline]
pub(super) fn use_rounded_ratio<T: RealField>(magnitude: T) -> bool {
    magnitude <= T::from_f64(4.0)
}
