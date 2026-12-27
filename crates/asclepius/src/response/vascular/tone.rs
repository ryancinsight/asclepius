use aequitas::Quantity;
use aequitas::systems::si::quantities::{Dimensionless, Time};
use eunomia::RealField;

/// Domain failures leave the segment unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VascularError {
    /// The event or sample time must be finite and at least the last event time.
    Clock,
    /// Recovery time must be finite and strictly positive.
    Recovery,
    /// The limiting diameter fraction must be strictly between zero and one.
    Floor,
    /// The normalization scale must be finite and strictly positive.
    Reference,
    /// Dose must be finite and nonnegative.
    Dose,
    /// The chosen precision cannot represent the normalized dose or state.
    Range,
    /// Regional weights must be finite and nonnegative with positive total.
    Weights,
}

/// One local exposure divided by an explicit reference in the same units.
/// Never feed successive cumulative totals as individual events.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoseIncrement<T>(T);

impl<T: RealField> DoseIncrement<T> {
    /// Accept a caller-normalized stable or inertial emission increment.
    ///
    /// # Errors
    ///
    /// Rejects a negative or nonfinite dose.
    pub fn new(dose: Dimensionless<T>) -> Result<Self, VascularError> {
        let value = dose.into_base();
        if !value.is_finite() || value < T::ZERO {
            return Err(VascularError::Dose);
        }
        Ok(Self(value))
    }

    /// Normalize like quantities, for example a pressure proxy and its scale.
    /// A pressure ratio is a scenario input, never a measured cavitation dose.
    ///
    /// # Errors
    ///
    /// Rejects invalid operands, overflow and loss of a positive ratio to zero.
    pub fn relative_to<D>(
        dose: Quantity<T, D>,
        reference: Quantity<T, D>,
    ) -> Result<Self, VascularError> {
        let scale = reference.into_base();
        if !scale.is_finite() || scale <= T::ZERO {
            return Err(VascularError::Reference);
        }
        let value = dose.into_base();
        if !value.is_finite() || value < T::ZERO {
            return Err(VascularError::Dose);
        }
        let ratio = value / scale;
        if !ratio.is_finite() || (value > T::ZERO && ratio == T::ZERO) {
            return Err(VascularError::Range);
        }
        Ok(Self(ratio))
    }
}

/// Segment diameter divided by its pre-exposure value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiameterRatio<T>(T);

impl<T: RealField> DiameterRatio<T> {
    /// Return the dimensionless diameter fraction.
    #[must_use]
    pub fn ratio(self) -> Dimensionless<T> {
        Dimensionless::from_base(self.0)
    }
}

/// A causal two-stage filter. For elapsed time u in units of tau, an
/// increment z contributes z exp(-u) to drive and z u exp(-u) to tone.
/// Contributions add before saturation, even at coincident timestamps.
/// The isolated tone derivative is z (1-u) exp(-u), hence peak at tau.
/// Diameter is floor + (1-floor)/(1+tone), decreasing with tone.
/// Each segment stores two amplitudes, its clock and two parameters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment<T> {
    tau: T,
    floor: T,
    clock: T,
    drive: T,
    tone: T,
}

impl<T: RealField> Segment<T> {
    /// Start at baseline on the common time origin zero.
    ///
    /// # Errors
    ///
    /// Requires finite positive tau and a finite diameter floor in (0, 1).
    /// Rejects a floor whose fourth power is indistinguishable from zero.
    pub fn new(tau: Time<T>, floor: Dimensionless<T>) -> Result<Self, VascularError> {
        let tau = tau.into_base();
        let floor = floor.into_base();
        if !tau.is_finite() || tau <= T::ZERO {
            return Err(VascularError::Recovery);
        }
        if !floor.is_finite() || floor <= T::ZERO || floor >= T::ONE {
            return Err(VascularError::Floor);
        }
        let area = floor * floor;
        if area * area == T::ZERO {
            return Err(VascularError::Range);
        }
        Ok(Self {
            tau,
            floor,
            clock: T::ZERO,
            drive: T::ZERO,
            tone: T::ZERO,
        })
    }

    // Exact propagation between events, independent of sampling cadence.
    fn propagate(&self, at: T) -> Result<(T, T), VascularError> {
        if !at.is_finite() || at < self.clock {
            return Err(VascularError::Clock);
        }
        if at == self.clock {
            return Ok((self.drive, self.tone));
        }
        let u = (at - self.clock) / self.tau;
        if !u.is_finite() {
            return Ok((T::ZERO, T::ZERO));
        }
        // Scale first for long tails so exp(-u) does not underflow before
        // multiplication by a large drive. Avoid forming drive * u directly.
        let (drive, tone) = if u > T::from_f64(64.0) {
            let half = (T::from_f64(-0.5) * u).exp();
            let tail = self.drive * half;
            (tail * half, (self.tone * half + tail * u) * half)
        } else {
            let decay = (-u).exp();
            (
                self.drive * decay,
                self.tone * decay + self.drive * (u * decay),
            )
        };
        if !drive.is_finite() || !tone.is_finite() {
            return Err(VascularError::Range);
        }
        Ok((drive, tone))
    }

    /// Apply one impulse at its absolute timestamp, without retaining history.
    ///
    /// # Errors
    ///
    /// Rejects time reversal, invalid time and state overflow atomically.
    pub fn expose(&mut self, at: Time<T>, dose: DoseIncrement<T>) -> Result<(), VascularError> {
        let clock = at.into_base();
        let (drive, tone) = self.propagate(clock)?;
        let drive = drive + dose.0;
        if !drive.is_finite() {
            return Err(VascularError::Range);
        }
        self.clock = clock;
        self.drive = drive;
        self.tone = tone;
        Ok(())
    }

    /// Sample at or after the last exposure without advancing the clock.
    ///
    /// # Errors
    ///
    /// Rejects invalid time or unrepresentable state.
    pub fn diameter_at(&self, at: Time<T>) -> Result<DiameterRatio<T>, VascularError> {
        let (_, tone) = self.propagate(at.into_base())?;
        let ratio = (T::ONE + self.floor * tone) / (T::ONE + tone);
        Ok(DiameterRatio(ratio))
    }
}
