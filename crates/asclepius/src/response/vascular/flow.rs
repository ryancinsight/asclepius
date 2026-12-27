use aequitas::systems::si::quantities::{Dimensionless, Time};
use eunomia::RealField;

use super::{DiameterRatio, Segment, VascularError};
use crate::{BiologicalResponse, summation::CompensatedSum};

/// Relative flow, with one denoting pre-exposure baseline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlowRatio<T>(T);

impl<T: RealField> FlowRatio<T> {
    /// Return Q/Q0, a dimensionless proxy for relative CBF.
    #[must_use]
    pub fn ratio(self) -> Dimensionless<T> {
        Dimensionless::from_base(self.0)
    }
}

impl<T: RealField> DiameterRatio<T> {
    /// Poiseuille flow at fixed pressure drop, length and apparent viscosity.
    /// This excludes redistribution, autoregulation and diameter-dependent
    /// blood rheology. It is not an absolute perfusion measurement.
    #[must_use]
    pub fn poiseuille(self) -> FlowRatio<T> {
        let diameter = self.ratio().into_base();
        let area = diameter * diameter;
        FlowRatio(area * area)
    }
}

/// Simultaneous relative diameter and relative segment flow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hemodynamics<T> {
    /// Diameter relative to the local baseline.
    pub diameter: DiameterRatio<T>,
    /// Flow relative to the local baseline.
    pub flow: FlowRatio<T>,
}

impl<T: RealField> BiologicalResponse<T> for Segment<T> {
    type Observation<'a>
        = Time<T>
    where
        Self: 'a,
        T: 'a;
    type Output = Hemodynamics<T>;
    type Error = VascularError;

    fn evaluate<'a>(
        &'a self,
        observation: Self::Observation<'a>,
    ) -> Result<Self::Output, Self::Error>
    where
        T: 'a,
    {
        let diameter = self.diameter_at(observation)?;
        Ok(Hemodynamics {
            diameter,
            flow: diameter.poiseuille(),
        })
    }
}

/// Relative regional flow for parallel segments sampled on one clock.
///
/// Supply relative baseline flow weights (any common scale). Includes
/// unexposed vessels if supplied. Average flows after the fourth power.
/// The largest weight sets the scale to avoid overflow in the reduction.
///
/// # Errors
///
/// Rejects empty, negative, nonfinite or all-zero weights and any segment
/// that cannot be evaluated at the requested absolute time.
pub fn regional_flow<T: RealField>(
    segments: &[(Segment<T>, Dimensionless<T>)],
    at: Time<T>,
) -> Result<FlowRatio<T>, VascularError> {
    let mut largest = T::ZERO;
    for (_, weight) in segments {
        let value = weight.into_base();
        if !value.is_finite() || value < T::ZERO {
            return Err(VascularError::Weights);
        }
        largest = largest.max_scalar(value);
    }
    if largest == T::ZERO {
        return Err(VascularError::Weights);
    }
    let mut baseline = CompensatedSum::new();
    let mut current = CompensatedSum::new();
    for (segment, weight) in segments {
        let share = weight.into_base() / largest;
        baseline.add(share);
        current.add(share * segment.evaluate(at)?.flow.0);
    }
    Ok(FlowRatio(current.total() / baseline.total()))
}
