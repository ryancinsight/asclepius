use aequitas::systems::si::quantities::Time;
use aequitas::systems::si::units::Minute;
use eunomia::{NumericElement, RealField, UnitScalar};

use super::{InvalidValue, ValueKind, validation};

/// Validated non-negative cumulative equivalent exposure.
///
/// The inner Aequitas time quantity preserves the time dimension while this
/// transparent newtype separates biological equivalent exposure from wall
/// time.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct EquivalentExposure<T>(Time<T>);

impl<T: RealField> EquivalentExposure<T> {
    /// Validate and construct an equivalent exposure.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when the time value is negative or non-finite.
    pub fn new(value: Time<T>) -> Result<Self, InvalidValue<T>> {
        validation::non_negative(ValueKind::EquivalentExposure, value.into_base())
            .map(|valid| Self(Time::from_base(valid)))
    }

    /// Wrap a scalar already proved finite and nonnegative.
    #[inline]
    pub(crate) const fn from_validated(value: Time<T>) -> Self {
        Self(value)
    }

    /// Construct the additive identity.
    #[must_use]
    pub fn zero() -> Self {
        Self(Time::from_base(<T as NumericElement>::ZERO))
    }

    /// Return the dimensioned equivalent exposure.
    #[must_use]
    pub const fn get(self) -> Time<T> {
        self.0
    }

    /// Return the equivalent exposure in CEM43 minutes.
    ///
    /// The conversion is [`Time::in_unit`]`<`[`Minute`]`>`.
    #[must_use]
    pub fn in_cem43_minutes(self) -> T
    where
        T: UnitScalar,
    {
        self.0.in_unit::<Minute>()
    }

    /// Validate and construct an equivalent exposure from CEM43 minutes.
    ///
    /// The conversion is [`Time::from_unit`]`<`[`Minute`]`>` before the
    /// non-negative check, so a rejected value is in seconds, the unit
    /// [`ValueKind::EquivalentExposure`] names.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `minutes` is negative or non-finite, or
    /// overflows SI base seconds.
    pub fn from_cem43_minutes(minutes: T) -> Result<Self, InvalidValue<T>>
    where
        T: UnitScalar,
    {
        Self::new(Time::from_unit::<Minute>(minutes))
    }
}
