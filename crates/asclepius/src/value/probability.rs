use aequitas::systems::si::quantities::Dimensionless;
use eunomia::RealField;

use super::{InvalidValue, ValueKind, validation};

/// Validated probability in the closed interval `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct Probability<T>(Dimensionless<T>);

impl<T: RealField> Probability<T> {
    /// Validate and construct a probability from a raw scalar.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is non-finite or outside `[0, 1]`.
    pub fn new(value: T) -> Result<Self, InvalidValue<T>> {
        validation::unit_interval(ValueKind::Probability, value)
            .map(|valid| Self(Dimensionless::from_base(valid)))
    }

    /// Validate and construct a probability from an Aequitas dimensionless quantity.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is non-finite or outside `[0, 1]`.
    pub fn from_dimensionless(value: Dimensionless<T>) -> Result<Self, InvalidValue<T>> {
        Self::new(value.into_base())
    }

    /// Return the scalar probability.
    #[must_use]
    pub fn get(self) -> T {
        self.0.into_base()
    }

    /// Return the Aequitas dimensionless quantity.
    #[must_use]
    pub const fn as_dimensionless(self) -> Dimensionless<T> {
        self.0
    }

    pub(crate) fn from_validated(value: T) -> Self {
        Self(Dimensionless::from_base(value))
    }
}
