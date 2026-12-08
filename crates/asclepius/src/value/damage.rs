use aequitas::systems::si::quantities::Dimensionless;
use eunomia::{NumericElement, RealField};

use super::{InvalidValue, ValueKind, validation};

/// Validated non-negative dimensionless Arrhenius damage integral.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct DamageIntegral<T>(Dimensionless<T>);

impl<T: RealField> DamageIntegral<T> {
    /// Validate and construct a damage integral from a raw scalar.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is non-finite or negative.
    pub fn new(value: T) -> Result<Self, InvalidValue<T>> {
        validation::non_negative(ValueKind::DamageIntegral, value)
            .map(|valid| Self(Dimensionless::from_base(valid)))
    }

    /// Validate and construct a damage integral from an Aequitas dimensionless quantity.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is non-finite or negative.
    pub fn from_dimensionless(value: Dimensionless<T>) -> Result<Self, InvalidValue<T>> {
        Self::new(value.into_base())
    }

    /// Wrap a scalar already proved finite and nonnegative.
    #[inline]
    pub(crate) fn from_validated(value: T) -> Self {
        Self(Dimensionless::from_base(value))
    }

    /// Construct the additive identity.
    #[must_use]
    pub fn zero() -> Self {
        Self(Dimensionless::from_base(<T as NumericElement>::ZERO))
    }

    /// Return the dimensionless damage scalar.
    #[must_use]
    pub fn get(self) -> T {
        self.0.into_base()
    }

    /// Return the Aequitas dimensionless quantity.
    #[must_use]
    pub const fn as_dimensionless(self) -> Dimensionless<T> {
        self.0
    }
}
