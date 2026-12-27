//! Phenomenological vascular tone after a local exposure.
//!
//! Research scenarios only. Inputs are normalized increments on a shared
//! clock. No default calibration, permeability, safety or treatment endpoint.

mod tone;

pub use tone::{DiameterRatio, DoseIncrement, Segment, VascularError};
