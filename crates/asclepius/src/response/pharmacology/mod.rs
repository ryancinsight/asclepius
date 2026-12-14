//! Direct dose-response laws over any one Aequitas dimension.
//!
//! A molar concentration (pharmacology), an acoustic pressure
//! (sonogenetics) or a dimensionless dose index each instantiate the same
//! statically dispatched law.

mod hill;

pub use hill::Hill;
