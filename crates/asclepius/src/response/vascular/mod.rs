//! Phenomenological vascular tone after a local exposure.
//!
//! Research scenarios only. Inputs are normalized increments on a shared
//! clock. No default calibration, permeability, safety or treatment endpoint.

mod flow;
mod tone;

pub use flow::{FlowRatio, Hemodynamics, regional_flow};
pub use tone::{DiameterRatio, DoseIncrement, Segment, VascularError};
