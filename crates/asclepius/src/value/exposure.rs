use aequitas::systems::si::quantities::Time;
use aequitas::systems::si::{dimensions, units::Minute};
use aequitas::unit::LinearUnit;
use eunomia::{NumericElement, RealField};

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

    /// Return the equivalent exposure in CEM43 minutes (`s / 60`).
    #[must_use]
    pub fn in_cem43_minutes(self) -> T {
        self.0.into_base() / seconds_per_minute()
    }

    /// Validate and construct an equivalent exposure from CEM43 minutes.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `minutes` is negative or non-finite, or
    /// overflows SI base seconds. The rejected value is reported in seconds,
    /// the unit [`ValueKind::EquivalentExposure`] names.
    pub fn from_cem43_minutes(minutes: T) -> Result<Self, InvalidValue<T>> {
        Self::new(Time::from_base(minutes * seconds_per_minute()))
    }
}

/// Seconds in one CEM43 minute, from aequitas' `Minute` unit.
fn seconds_per_minute<T: RealField>() -> T {
    T::from_f64(<Minute as LinearUnit<dimensions::Time>>::SCALE)
}
