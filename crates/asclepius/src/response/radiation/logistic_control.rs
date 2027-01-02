use aequitas::systems::si::quantities::AbsorbedDose;
use eunomia::{NumericElement, RealField};

use crate::{
    BiologicalResponse,
    response::log_ratio::log_ratio,
    value::{Gamma50, InvalidValue, Probability, ResponseError, ValueKind},
};

use super::validation;

/// Niemierko logistic tumour-control probability.
///
/// `TCP = 1 / (1 + (D50 / D)^(4 gamma50))`.
///
/// # Theorem: midpoint and bounds
///
/// Positive `D50` and `gamma50` make the denominator at least one. Therefore
/// `0 <= TCP <= 1`. At `D = D50`, the ratio is one and `TCP = 1/2`.
/// Differentiating for `D > 0` gives a positive derivative, so TCP is monotone
/// increasing in dose.
///
/// # Numerics
///
/// Evaluation shares the Sterbenz-guarded log-space logistic kernel with
/// [`Hill`](crate::response::pharmacology::Hill), returning `0.5` directly at
/// `D = D50` and associating `4 * (gamma50 * ln(lo / hi))` so extreme ratios
/// and `gamma50 > T::MAX / 4` cannot overflow into `NaN`. A strictly positive
/// control probability that rounds to zero is reported as
/// [`ResponseError::UnresolvedPositive`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LogisticControlProbability<T> {
    midpoint: AbsorbedDose<T>,
    gamma50: Gamma50<T>,
}

impl<T: RealField> LogisticControlProbability<T> {
    /// Construct a logistic tumour-control law.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidValue`] when `midpoint` is not finite and positive.
    ///
    /// # Examples
    ///
    /// The Niemierko `gamma50` is the law's own parameter:
    ///
    /// ```
    /// # use aequitas::systems::si::{quantities::AbsorbedDose, units::Gray};
    /// # use asclepius::Gamma50;
    /// # use asclepius::response::radiation::LogisticControlProbability;
    /// let gamma50 = Gamma50::new(2.0_f64).expect("positive gamma50");
    /// let law = LogisticControlProbability::new(
    ///     AbsorbedDose::from_unit::<Gray>(50.0),
    ///     gamma50,
    /// )?;
    /// assert_eq!(law.gamma50().get(), 2.0);
    /// # Ok::<(), asclepius::InvalidValue<f64>>(())
    /// ```
    ///
    /// A Lyman normalized slope `m` is a different quantity and does not
    /// substitute for it. The call below differs from the one above only in
    /// the type of the second argument, and does not compile:
    ///
    /// ```compile_fail
    /// # use aequitas::systems::si::{quantities::AbsorbedDose, units::Gray};
    /// # use asclepius::LymanSlope;
    /// # use asclepius::response::radiation::LogisticControlProbability;
    /// let m = LymanSlope::new(0.2_f64).expect("positive Lyman slope");
    /// let _ = LogisticControlProbability::new(
    ///     AbsorbedDose::from_unit::<Gray>(50.0),
    ///     m,
    /// );
    /// ```
    pub fn new(midpoint: AbsorbedDose<T>, gamma50: Gamma50<T>) -> Result<Self, InvalidValue<T>> {
        validation::positive_dose(midpoint)?;
        Ok(Self { midpoint, gamma50 })
    }

    /// Return the 50% control dose.
    #[must_use]
    pub const fn midpoint(&self) -> AbsorbedDose<T> {
        self.midpoint
    }

    /// Return the Niemierko `gamma50` parameter.
    #[must_use]
    pub const fn gamma50(&self) -> Gamma50<T> {
        self.gamma50
    }
}

impl<T: RealField> BiologicalResponse<T> for LogisticControlProbability<T> {
    type Observation<'a>
        = AbsorbedDose<T>
    where
        Self: 'a,
        T: 'a;
    type Output = Probability<T>;
    type Error = ResponseError<T>;

    fn evaluate<'a>(
        &'a self,
        observation: Self::Observation<'a>,
    ) -> Result<Self::Output, Self::Error>
    where
        T: 'a,
    {
        let dose = validation::non_negative_dose(observation)?;
        let zero = <T as NumericElement>::ZERO;
        if dose == zero {
            return Ok(Probability::from_validated(zero));
        }
        let midpoint = *self.midpoint.as_base();
        let one = <T as NumericElement>::ONE;
        if dose == midpoint {
            return Ok(Probability::from_validated(one / (one + one)));
        }
        let four = T::from_f64(4.0);
        let gamma50 = self.gamma50.get();
        let probability = if dose < midpoint {
            let relative = (four * (gamma50 * log_ratio(dose, midpoint))).exp();
            relative / (one + relative)
        } else {
            let relative = (four * (gamma50 * log_ratio(midpoint, dose))).exp();
            (one + relative).recip()
        };
        if probability == zero {
            return Err(ResponseError::UnresolvedPositive {
                kind: ValueKind::Probability,
            });
        }
        Ok(Probability::from_validated(probability))
    }
}
