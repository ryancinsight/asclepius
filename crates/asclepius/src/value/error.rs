use core::fmt;

/// Biological value whose validity constraint is being checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueKind {
    /// Absorbed dose.
    AbsorbedDose,
    /// Probability.
    Probability,
    /// Arrhenius damage integral.
    DamageIntegral,
    /// Generalized-mean volume-effect exponent.
    VolumeEffect,
    /// Positive Niemierko `gamma50` parameter.
    Gamma50,
    /// Positive Lyman normalized slope `m` parameter.
    LymanSlope,
    /// CEM temperature-compensation factor.
    CompensationFactor,
    /// Arrhenius frequency factor.
    FrequencyFactor,
    /// Instantaneous thermal damage rate.
    DamageRate,
    /// Arrhenius activation energy.
    ActivationEnergy,
    /// Molar gas constant.
    GasConstant,
    /// Integration time step.
    TimeStep,
    /// Absolute thermodynamic temperature.
    Temperature,
    /// Cumulative equivalent exposure.
    EquivalentExposure,
    /// Half-effect midpoint of a Hill law, in the SI base unit of the
    /// dimension the law is instantiated over.
    HillMidpoint,
    /// Positive dimensionless Hill coefficient.
    HillSlope,
    /// Limiting effect of a Hill law; zero leaves the midpoint unidentified.
    HillCeiling,
    /// Observation of a Hill law, in the SI base unit of the law's dimension.
    HillObservation,
}

/// Required mathematical domain of a biological value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ValueConstraint {
    /// Finite and greater than or equal to zero.
    FiniteNonNegative,
    /// Finite and strictly greater than zero.
    FinitePositive,
    /// Finite and not equal to zero.
    FiniteNonZero,
    /// Finite and in the closed interval `[0, 1]`.
    UnitInterval,
    /// Finite and in the half-open interval `(0, 1]`.
    PositiveUnitInterval,
}

/// A scalar violates a biological value's mathematical domain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InvalidValue<T> {
    kind: ValueKind,
    value: T,
    constraint: ValueConstraint,
}

impl<T> InvalidValue<T> {
    pub(crate) const fn new(kind: ValueKind, value: T, constraint: ValueConstraint) -> Self {
        Self {
            kind,
            value,
            constraint,
        }
    }

    /// Return the invalid value's domain role.
    #[must_use]
    pub const fn kind(&self) -> ValueKind {
        self.kind
    }

    /// Borrow the rejected scalar.
    #[must_use]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Return the violated constraint.
    #[must_use]
    pub const fn constraint(&self) -> ValueConstraint {
        self.constraint
    }
}

impl ValueKind {
    /// Return the SI base unit symbol for kinds with a fixed dimension.
    ///
    /// Returns `None` for dimensionless kinds and for the Hill midpoint and
    /// observation, whose dimension is chosen by the instantiating caller;
    /// their values are reported in that dimension's SI base unit.
    #[must_use]
    pub const fn base_unit(self) -> Option<&'static str> {
        match self {
            Self::AbsorbedDose => Some("Gy"),
            Self::FrequencyFactor | Self::DamageRate => Some("1/s"),
            Self::ActivationEnergy => Some("J/mol"),
            Self::GasConstant => Some("J/(mol*K)"),
            Self::TimeStep | Self::EquivalentExposure => Some("s"),
            Self::Temperature => Some("K"),
            Self::Probability
            | Self::DamageIntegral
            | Self::VolumeEffect
            | Self::Gamma50
            | Self::LymanSlope
            | Self::CompensationFactor
            | Self::HillMidpoint
            | Self::HillSlope
            | Self::HillCeiling
            | Self::HillObservation => None,
        }
    }
}

impl<T: fmt::Display> fmt::Display for InvalidValue<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind.base_unit() {
            Some(unit) => write!(
                formatter,
                "{:?} value {} {} violates {:?}",
                self.kind, self.value, unit, self.constraint
            ),
            None => write!(
                formatter,
                "{:?} value {} violates {:?}",
                self.kind, self.value, self.constraint
            ),
        }
    }
}

impl<T> core::error::Error for InvalidValue<T> where T: fmt::Debug + fmt::Display {}

/// Failure while evaluating a biological-response law.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum ResponseError<T> {
    /// A model parameter or scalar observation is invalid.
    InvalidValue(InvalidValue<T>),
    /// A sample-dependent observation is invalid.
    InvalidObservation {
        /// Zero-based location of the invalid observation.
        index: usize,
        /// Violated scalar domain.
        source: InvalidValue<T>,
    },
    /// A response law requiring samples received none.
    EmptyObservation,
    /// The observation count exceeds the exactly representable normalization
    /// range accepted by the implementation.
    ObservationTooLong {
        /// Supplied observation count.
        length: usize,
        /// Maximum accepted count.
        maximum: u32,
    },
    /// A caller-provided output buffer has the wrong length.
    OutputLength {
        /// Required output length.
        expected: usize,
        /// Supplied output length.
        actual: usize,
    },
    /// Valid inputs produced a non-finite result.
    NonFiniteResult {
        /// Result role.
        kind: ValueKind,
        /// Non-finite scalar.
        value: T,
    },
    /// Valid inputs determine a strictly positive result that native
    /// arithmetic rounded to zero, so reporting it would silently assert no
    /// effect.
    UnresolvedPositive {
        /// Result role.
        kind: ValueKind,
    },
}

impl<T> From<InvalidValue<T>> for ResponseError<T> {
    fn from(value: InvalidValue<T>) -> Self {
        Self::InvalidValue(value)
    }
}

impl<T: fmt::Display> fmt::Display for ResponseError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidValue(source) => source.fmt(formatter),
            Self::InvalidObservation { index, source } => {
                write!(formatter, "observation {index}: {source}")
            }
            Self::EmptyObservation => formatter.write_str("the observation sample is empty"),
            Self::ObservationTooLong { length, maximum } => write!(
                formatter,
                "observation count {length} exceeds supported maximum {maximum}"
            ),
            Self::OutputLength { expected, actual } => write!(
                formatter,
                "output length {actual} does not match observation length {expected}"
            ),
            Self::NonFiniteResult { kind, value } => match kind.base_unit() {
                Some(unit) => write!(
                    formatter,
                    "{kind:?} evaluation produced non-finite value {value} {unit}"
                ),
                None => write!(
                    formatter,
                    "{kind:?} evaluation produced non-finite value {value}"
                ),
            },
            Self::UnresolvedPositive { kind } => write!(
                formatter,
                "{kind:?} evaluation rounded a strictly positive value to zero"
            ),
        }
    }
}

impl<T> core::error::Error for ResponseError<T> where T: fmt::Debug + fmt::Display {}
