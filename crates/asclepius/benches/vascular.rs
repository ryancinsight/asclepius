//! Compare event-state updates with explicit convolution at every sample.

use std::{hint::black_box, time::Instant};

use aequitas::systems::si::quantities::{Dimensionless, Time};
use asclepius::{
    BiologicalResponse,
    response::vascular::{DoseIncrement, Segment},
};

fn streamed(inputs: &[f64]) -> f64 {
    let mut vessel =
        Segment::new(Time::from_base(720.0), Dimensionless::from_base(0.84)).expect("fixture");
    let mut result = 0.0;
    let mut seconds = 0.0;
    for &dose in inputs {
        let at = Time::from_base(seconds);
        let increment = DoseIncrement::new(Dimensionless::from_base(dose)).expect("dose");
        vessel.expose(at, increment).expect("event");
        result += vessel
            .evaluate(at)
            .expect("sample")
            .flow
            .ratio()
            .into_base();
        seconds += 15.0;
    }
    result
}

fn replay(inputs: &[f64]) -> f64 {
    let mut result = 0.0;
    for end in 0..inputs.len() {
        let mut tone = 0.0;
        let mut age = 0.0_f64;
        for &dose in inputs[..=end].iter().rev() {
            let u = age / 720.0;
            tone += dose * u * (-u).exp();
            age += 15.0;
        }
        result += (1.0 - 0.16 * tone / (1.0 + tone)).powi(4);
    }
    result
}

fn median_ns(inputs: &[f64], kernel: fn(&[f64]) -> f64, repeats: u32) -> f64 {
    let mut samples = [0.0; 7];
    let count = u32::try_from(inputs.len()).expect("bounded fixture");
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            black_box(kernel(black_box(inputs)));
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(count * repeats);
    }
    samples.sort_unstable_by(f64::total_cmp);
    samples[3]
}

fn main() {
    for count in [64, 512, 2048] {
        let inputs: Vec<_> = (0..count).map(|i| f64::from(i % 7) / 128.0).collect();
        let reference = replay(&inputs);
        assert!((streamed(&inputs) - reference).abs() < 1e-12 * reference);
        let state = median_ns(&inputs, streamed, 131_072 / count);
        let direct = median_ns(&inputs, replay, 2048 / count);
        println!("events={count} ns/event+sample state={state:.2} replay={direct:.2}");
        if count >= 512 {
            assert!(state < direct, "state should beat quadratic replay");
        }
    }
}
