use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use eunomia::RealField;

use crate::{BiologicalResponse, Probability};

/// Failure constructing or evaluating a bounded Hill curve.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HillError {
    /// The half-effect concentration must be positive and finite.
    Midpoint,
    /// The dimensionless Hill coefficient must be positive and finite.
    Slope,
    /// A zero limiting effect leaves the midpoint unidentified.
    Ceiling,
    /// The observed concentration must be finite and nonnegative.
    Exposure,
    /// Native arithmetic resolved a strictly positive effect to zero.
    UnresolvedPositive,
}

/// Direct Hill response with zero baseline and a bounded asymptote.
///
/// For concentration c, half-effect concentration k, slope h and ceiling m,
/// the effect is m c^h / (k^h + c^h). The odds relative to the ceiling are
/// (c/k)^h, increasing from zero through one at k to infinity. Therefore
/// the exact response lies in [0, m], with response m/2 at k.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hill<T> {
    midpoint: MolarConcentration<T>,
    slope: Dimensionless<T>,
    ceiling: Probability<T>,
}

impl<T: RealField> Hill<T> {
    /// Qualify the parameters of a concentration-response fit.
    ///
    /// # Errors
    /// Returns the first invalid midpoint, slope or ceiling.
    #[inline]
    pub fn new(
        midpoint: MolarConcentration<T>,
        slope: Dimensionless<T>,
        ceiling: Probability<T>,
    ) -> Result<Self, HillError> {
        let k = *midpoint.as_base();
        let h = *slope.as_base();
        if !k.is_finite() || k <= T::ZERO {
            return Err(HillError::Midpoint);
        }
        if !h.is_finite() || h <= T::ZERO {
            return Err(HillError::Slope);
        }
        if ceiling.get() == T::ZERO {
            return Err(HillError::Ceiling);
        }
        Ok(Self {
            midpoint,
            slope,
            ceiling,
        })
    }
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

impl<T: RealField> BiologicalResponse<T> for Hill<T> {
    type Observation<'a>
        = MolarConcentration<T>
    where
        Self: 'a,
        T: 'a;
    type Output = Probability<T>;
    type Error = HillError;

    #[inline]
    fn evaluate<'a>(
        &'a self,
        observation: Self::Observation<'a>,
    ) -> Result<Self::Output, Self::Error>
    where
        T: 'a,
    {
        let exposure = observation.into_base();
        if !exposure.is_finite() || exposure < T::ZERO {
            return Err(HillError::Exposure);
        }
        if exposure == T::ZERO {
            return Ok(Probability::from_validated(T::ZERO));
        }
        let midpoint = *self.midpoint.as_base();
        let slope = *self.slope.as_base();
        let ceiling = self.ceiling.get();
        // Divide through by the larger power. A vanishing relative
        // power is saturation above midpoint, but loss of resolution below midpoint.
        let response = if exposure < midpoint {
            let relative = relative_power(exposure, midpoint, slope);
            ceiling * (relative / (T::ONE + relative))
        } else {
            ceiling / (T::ONE + relative_power(midpoint, exposure, slope))
        };
        if response == T::ZERO {
            return Err(HillError::UnresolvedPositive);
        }
        Ok(Probability::from_validated(response))
    }
}
