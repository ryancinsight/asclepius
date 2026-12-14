//! Atlas biological-response and treatment-outcome model foundation.
//!
//! Asclepius owns pure biological-response laws over Aequitas quantities.
//! Consumer packages retain imaging, dose-volume storage, voxel grids,
//! treatment planning, and device execution.

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

extern crate alloc;

pub mod contract;
pub mod response;
mod summation;
pub mod tissue;
pub mod value;

pub use contract::BiologicalResponse;
pub use tissue::Tissue;
pub use value::{
    CompensationFactor, DamageIntegral, EquivalentExposure, Gamma50, HillSlope, InvalidValue,
    LymanSlope, Probability, ResponseError, ValueConstraint, ValueKind, VolumeEffect,
};
