//! Exercise the real passive-dose accumulator across distinct Aequitas versions.

use aequitas::systems::si::quantities::{Dimensionless, Time};
use asclepius::{
    BiologicalResponse,
    response::vascular::{DoseIncrement, Segment, VascularError},
};
use kwavers_physics::analytical::cavitation::cumulative_cavitation_dose;

/// The receiver supplies integrated emission power in its own convention.
/// Use one channel and the same units for its reference. No wall-dose inference.
#[derive(Clone, Copy)]
struct EmissionIntegral(f64);

impl EmissionIntegral {
    fn increment(self, previous: Self, scale: Self) -> Result<DoseIncrement<f64>, VascularError> {
        if !previous.0.is_finite() || previous.0 < 0.0 {
            return Err(VascularError::Dose);
        }
        let delta = self.0 - previous.0;
        if !delta.is_finite() || delta < 0.0 {
            return Err(VascularError::Dose);
        }
        if !scale.0.is_finite() || scale.0 <= 0.0 {
            return Err(VascularError::Reference);
        }
        let normalized = delta / scale.0;
        if !normalized.is_finite() || (normalized == 0.0 && delta > 0.0) {
            return Err(VascularError::Range);
        }
        DoseIncrement::new(Dimensionless::from_base(normalized))
    }
}

fn main() -> Result<(), VascularError> {
    let step = Time::from_base(30.0_f64);
    let cumulative = cumulative_cavitation_dose(&[1.0, 3.0, 1.0], step.into_base());
    assert_eq!(cumulative, [0.0, 60.0, 120.0]);
    let reference = EmissionIntegral(120.0);
    let mut vessel = Segment::new(Time::from_base(720.0), Dimensionless::from_base(0.84))?;
    let mut seconds = 0.0;
    for pair in cumulative.windows(2) {
        seconds += step.into_base();
        let previous = EmissionIntegral(pair[0]);
        let increment = EmissionIntegral(pair[1]).increment(previous, reference)?;
        vessel.expose(Time::from_base(seconds), increment)?;
    }
    let sample = vessel.evaluate(Time::from_base(780.0))?;
    let u = 750.0_f64 / 720.0;
    let tone = 0.5 * (u * (-u).exp() + (-1.0_f64).exp());
    let expected = 1.0 - 0.16 * tone / (1.0 + tone);
    assert!((sample.diameter.ratio().into_base() - expected).abs() < 1e-14);
    assert!((sample.flow.ratio().into_base() - expected.powi(4)).abs() < 1e-14);
    let reset = EmissionIntegral(0.0);
    assert!(reset.increment(reference, reference).is_err());
    println!("Kwavers cumulative emission to relative flow passed");
    Ok(())
}
