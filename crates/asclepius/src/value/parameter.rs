use aequitas::systems::si::quantities::Dimensionless;
use eunomia::RealField;

use super::{InvalidValue, ValueKind, validation};

/// Validated finite non-zero generalized-mean volume-effect exponent.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct VolumeEffect<T>(Dimensionless<T>);

impl<T: RealField> VolumeEffect<T> {
    /// Validate a volume-effect exponent.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is zero or non-finite.
    pub fn new(value: T) -> Result<Self, InvalidValue<T>> {
        validation::non_zero(ValueKind::VolumeEffect, value)
            .map(|valid| Self(Dimensionless::from_base(valid)))
    }

    /// Validate a volume-effect exponent from an Aequitas dimensionless quantity.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is zero or non-finite.
    pub fn from_dimensionless(value: Dimensionless<T>) -> Result<Self, InvalidValue<T>> {
        Self::new(value.into_base())
    }

    /// Return the exponent.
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

/// Validated finite positive Niemierko `gamma50` parameter.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct Gamma50<T>(Dimensionless<T>);

impl<T: RealField> Gamma50<T> {
    /// Validate a Niemierko `gamma50` parameter.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is not finite and positive.
    pub fn new(value: T) -> Result<Self, InvalidValue<T>> {
        validation::positive(ValueKind::Gamma50, value)
            .map(|valid| Self(Dimensionless::from_base(valid)))
    }

    /// Validate a Niemierko `gamma50` parameter from an Aequitas dimensionless quantity.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is not finite and positive.
    pub fn from_dimensionless(value: Dimensionless<T>) -> Result<Self, InvalidValue<T>> {
        Self::new(value.into_base())
    }

    /// Return `gamma50`.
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

/// Validated finite positive Lyman normalized slope `m` parameter.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct LymanSlope<T>(Dimensionless<T>);

impl<T: RealField> LymanSlope<T> {
    /// Validate a Lyman normalized slope `m` parameter.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is not finite and positive.
    pub fn new(value: T) -> Result<Self, InvalidValue<T>> {
        validation::positive(ValueKind::LymanSlope, value)
            .map(|valid| Self(Dimensionless::from_base(valid)))
    }

    /// Validate a Lyman normalized slope `m` from an Aequitas dimensionless quantity.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is not finite and positive.
    pub fn from_dimensionless(value: Dimensionless<T>) -> Result<Self, InvalidValue<T>> {
        Self::new(value.into_base())
    }

    /// Return the normalized slope `m`.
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

/// Validated finite positive Hill coefficient `h`.
///
/// The Hill coefficient sets the steepness of a direct dose-response curve.
/// Like [`Gamma50`] and [`LymanSlope`] it is a dimensionless positive
/// slope, and like them it is its own type: none of the three converts into
/// another, so a parameter from one law cannot reach another by inference.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct HillSlope<T>(Dimensionless<T>);

impl<T: RealField> HillSlope<T> {
    /// Validate a Hill coefficient.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is not finite and positive.
    pub fn new(value: T) -> Result<Self, InvalidValue<T>> {
        validation::positive(ValueKind::HillSlope, value)
            .map(|valid| Self(Dimensionless::from_base(valid)))
    }

    /// Validate a Hill coefficient from an Aequitas dimensionless quantity.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is not finite and positive.
    pub fn from_dimensionless(value: Dimensionless<T>) -> Result<Self, InvalidValue<T>> {
        Self::new(value.into_base())
    }

    /// Return the Hill coefficient.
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

/// Validated finite CEM temperature-compensation factor in `(0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(transparent)]
pub struct CompensationFactor<T>(Dimensionless<T>);

impl<T: RealField> CompensationFactor<T> {
    /// Validate a compensation factor.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is non-finite or outside `(0, 1]`.
    pub fn new(value: T) -> Result<Self, InvalidValue<T>> {
        validation::positive_unit_interval(ValueKind::CompensationFactor, value)
            .map(|valid| Self(Dimensionless::from_base(valid)))
    }

    /// Validate a compensation factor from an Aequitas dimensionless quantity.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `value` is non-finite or outside `(0, 1]`.
    pub fn from_dimensionless(value: Dimensionless<T>) -> Result<Self, InvalidValue<T>> {
        Self::new(value.into_base())
    }

    /// Return the factor.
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
