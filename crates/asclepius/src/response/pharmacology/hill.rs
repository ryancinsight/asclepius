use core::fmt;

use aequitas::Quantity;
use eunomia::RealField;

use crate::{
    BiologicalResponse,
    value::{HillSlope, InvalidValue, Probability, ResponseError, ValueKind, validation},
};

/// Direct Hill response with zero baseline and a bounded asymptote.
///
/// For an observation x, half-effect midpoint k, slope h and ceiling m, the
/// effect is m x^h / (k^h + x^h). The law is generic over the Aequitas
/// dimension `D` shared by the midpoint and the observation, so x/k is
/// dimensionless by construction: a molar concentration, an acoustic
/// pressure or a dimensionless dose index each instantiate the one law, and
/// every instantiation runs the same scalar kernel.
///
/// # Theorem: bounds and midpoint
///
/// The odds relative to the ceiling are (x/k)^h, increasing from zero
/// through one at k to infinity for positive h. Therefore the exact
/// response lies in [0, m], with response m/2 at k.
///
/// # Numerics
///
/// Evaluation divides through by the larger of x^h and k^h and forms the
/// smaller-to-larger ratio in log space, so neither power is formed and a
/// steep slope or extreme magnitude cannot overflow to inf/inf. Near the
/// midpoint the difference of the two values is exact (Sterbenz), which
/// keeps a large slope from amplifying cancellation. A strictly positive
/// response that rounds to zero is reported as
/// [`ResponseError::UnresolvedPositive`] instead of silently asserting no
/// effect.
pub struct Hill<T, D> {
    midpoint: Quantity<T, D>,
    slope: HillSlope<T>,
    ceiling: Probability<T>,
}

impl<T: RealField, D> Hill<T, D> {
    /// Qualify the parameters of a dose-response fit.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] with kind [`ValueKind::HillMidpoint`] when the
    /// midpoint is not finite and positive, then with kind
    /// [`ValueKind::HillCeiling`] when the ceiling is zero.
    ///
    /// # Examples
    ///
    /// A concentration response and a pressure response are the same law
    /// over different dimensions:
    ///
    /// ```
    /// # use aequitas::systems::si::{quantities::{MolarConcentration, Pressure}, units::Pascal};
    /// # use asclepius::{BiologicalResponse, HillSlope, Probability, response::pharmacology::Hill};
    /// let slope = HillSlope::new(2.0_f64)?;
    /// let ceiling = Probability::new(0.8)?;
    /// let drug = Hill::new(MolarConcentration::from_base(1.0e-3), slope, ceiling)?;
    /// let effect = drug.evaluate(MolarConcentration::from_base(1.0e-3))?;
    /// assert_eq!(effect.get(), 0.4);
    ///
    /// let threshold = Pressure::from_unit::<Pascal>(1.0e5);
    /// let channel = Hill::new(threshold, slope, Probability::new(1.0)?)?;
    /// assert_eq!(channel.evaluate(threshold)?.get(), 0.5);
    /// # Ok::<(), asclepius::ResponseError<f64>>(())
    /// ```
    ///
    /// The slope is a [`HillSlope`]. A Niemierko `gamma50` is a different
    /// parameter and does not substitute for it, nor does an untyped
    /// dimensionless value. Each call below differs from the one above only
    /// in the type of the slope, and does not compile:
    ///
    /// ```compile_fail,E0308
    /// # use aequitas::systems::si::quantities::MolarConcentration;
    /// # use asclepius::{Gamma50, Probability, response::pharmacology::Hill};
    /// let gamma50 = Gamma50::new(2.0_f64).expect("positive gamma50");
    /// let ceiling = Probability::new(0.8).expect("probability");
    /// let _ = Hill::new(MolarConcentration::from_base(1.0e-3), gamma50, ceiling);
    /// ```
    ///
    /// ```compile_fail,E0308
    /// # use aequitas::systems::si::quantities::MolarConcentration;
    /// # use asclepius::{Gamma50, Probability, response::pharmacology::Hill};
    /// let gamma50 = Gamma50::new(2.0_f64).expect("positive gamma50");
    /// let ceiling = Probability::new(0.8).expect("probability");
    /// let _ = Hill::new(
    ///     MolarConcentration::from_base(1.0e-3),
    ///     gamma50.as_dimensionless(),
    ///     ceiling,
    /// );
    /// ```
    ///
    /// An observation must carry the midpoint's dimension; a concentration
    /// does not evaluate a pressure law:
    ///
    /// ```compile_fail,E0308
    /// # use aequitas::systems::si::quantities::{MolarConcentration, Pressure};
    /// # use asclepius::{BiologicalResponse, HillSlope, Probability, response::pharmacology::Hill};
    /// let slope = HillSlope::new(2.0_f64).expect("positive slope");
    /// let ceiling = Probability::new(1.0).expect("probability");
    /// let channel = Hill::new(Pressure::from_base(1.0e5), slope, ceiling).expect("valid");
    /// let _ = channel.evaluate(MolarConcentration::from_base(1.0e-3));
    /// ```
    #[inline]
    pub fn new(
        midpoint: Quantity<T, D>,
        slope: HillSlope<T>,
        ceiling: Probability<T>,
    ) -> Result<Self, InvalidValue<T>> {
        qualify(*midpoint.as_base(), ceiling.get())?;
        Ok(Self {
            midpoint,
            slope,
            ceiling,
        })
    }

    /// Return the half-effect midpoint.
    #[must_use]
    pub const fn midpoint(&self) -> Quantity<T, D> {
        self.midpoint
    }

    /// Return the Hill coefficient.
    #[must_use]
    pub const fn slope(&self) -> HillSlope<T> {
        self.slope
    }

    /// Return the limiting effect.
    #[must_use]
    pub const fn ceiling(&self) -> Probability<T> {
        self.ceiling
    }
}

// Manual structural implementations, as for `Quantity`, so the zero-sized
// dimension parameter carries no irrelevant trait bounds.
impl<T: Copy, D> Copy for Hill<T, D> {}

impl<T: Copy, D> Clone for Hill<T, D> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: fmt::Debug, D> fmt::Debug for Hill<T, D> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Hill")
            .field("midpoint", &self.midpoint)
            .field("slope", &self.slope)
            .field("ceiling", &self.ceiling)
            .finish()
    }
}

impl<T: PartialEq, D> PartialEq for Hill<T, D> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.midpoint == other.midpoint
            && self.slope == other.slope
            && self.ceiling == other.ceiling
    }
}

// The dimension is erased before the kernels below, so every instantiation
// of `Hill<T, D>` shares one copy of each per scalar `T`.
fn qualify<T: RealField>(midpoint: T, ceiling: T) -> Result<(), InvalidValue<T>> {
    validation::positive(ValueKind::HillMidpoint, midpoint)?;
    validation::positive_unit_interval(ValueKind::HillCeiling, ceiling)?;
    Ok(())
}

// Compute (lo/hi)^h in [0,1]. Within a factor of two Sterbenz's lemma
// makes hi-lo exact, so a large slope cannot amplify cancellation in
// ln(lo)-ln(hi). For a wider ratio the reciprocal is at least two. Only
// subtract logs if that reciprocal overflows, when cancellation is mild.
#[inline]
fn relative_power<T: RealField>(lo: T, hi: T, slope: T) -> T {
    let difference = hi - lo;
    let logarithm = if difference <= lo {
        (-difference / hi).ln_1p()
    } else {
        let reciprocal = hi / lo;
        if reciprocal.is_finite() {
            -reciprocal.ln()
        } else {
            lo.ln() - hi.ln()
        }
    };
    (slope * logarithm).exp()
}

fn respond<T: RealField>(
    observation: T,
    midpoint: T,
    slope: T,
    ceiling: T,
) -> Result<Probability<T>, ResponseError<T>> {
    let exposure = validation::non_negative(ValueKind::HillObservation, observation)?;
    if exposure == T::ZERO {
        return Ok(Probability::from_validated(T::ZERO));
    }
    // Divide through by the larger power. A vanishing relative
    // power is saturation above midpoint, but loss of resolution below midpoint.
    let response = if exposure < midpoint {
        let relative = relative_power(exposure, midpoint, slope);
        ceiling * (relative / (T::ONE + relative))
    } else {
        ceiling / (T::ONE + relative_power(midpoint, exposure, slope))
    };
    if response == T::ZERO {
        return Err(ResponseError::UnresolvedPositive {
            kind: ValueKind::Probability,
        });
    }
    Ok(Probability::from_validated(response))
}

impl<T: RealField, D> BiologicalResponse<T> for Hill<T, D> {
    type Observation<'a>
        = Quantity<T, D>
    where
        Self: 'a,
        T: 'a;
    type Output = Probability<T>;
    type Error = ResponseError<T>;

    #[inline]
    fn evaluate<'a>(
        &'a self,
        observation: Self::Observation<'a>,
    ) -> Result<Self::Output, Self::Error>
    where
        T: 'a,
    {
        respond(
            observation.into_base(),
            *self.midpoint.as_base(),
            self.slope.get(),
            self.ceiling.get(),
        )
    }
}
