//! Coeus value, gradient, stabilization, and validation contracts for gEUD.

use aequitas::systems::si::quantities::AbsorbedDose;
use asclepius::{
    BiologicalResponse, VolumeEffect, response::radiation::GeneralizedEquivalentUniformDose,
};
use asclepius_coeus::{
    AutodiffResponseError, DoseConstraint, response::radiation::generalized_equivalent_uniform_dose,
};
use coeus_autograd::{Var, sum};
use coeus_core::{
    CpuAddressableStorage, CpuAddressableStorageMut, MoiraiBackend, SequentialBackend,
};
use coeus_ops::BackendOps;
use coeus_tensor::Tensor;

fn fixture_var<B>(doses: &[f64], requires_grad: bool) -> Var<f64, B>
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    Var::<f64, B>::new(
        Tensor::from_slice([doses.len()], doses).expect("fixture shape matches data"),
        requires_grad,
    )
    .expect("fixture gradient buffer allocation succeeds")
}

fn assert_backend_contract<B>()
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    let doses = [40.0, 50.0, 60.0];
    let exponent = VolumeEffect::new(2.5).expect("fixture exponent is non-zero");
    let variable = fixture_var::<B>(&doses, true);
    let response = generalized_equivalent_uniform_dose(&variable, exponent)
        .expect("fixture doses satisfy the response domain");

    let typed_doses = doses.map(AbsorbedDose::from_base);
    let oracle = GeneralizedEquivalentUniformDose::new(exponent)
        .evaluate(&typed_doses)
        .expect("fixture doses satisfy the core response domain");
    // Power, mean, inverse power, and rescaling contribute fewer than 16
    // rounded operations along any value path; four ulps per transcendental
    // operation gives this conservative first-order bound.
    let tolerance = 64.0 * f64::EPSILON * oracle.as_base().abs();
    assert!((response.tensor.as_slice()[0] - oracle.as_base()).abs() <= tolerance);

    sum(&response)
        .expect("fixture response reduces")
        .backward()
        .expect("fixture response supports reverse differentiation");
    let gradient = variable
        .grad()
        .expect("tracked dose variable receives a gradient");
    let mean_power = doses
        .iter()
        .map(|dose| dose.powf(exponent.get()))
        .sum::<f64>()
        / 3.0;
    let expected_scale = mean_power.powf(exponent.get().recip() - 1.0) / 3.0;
    for (&actual, dose) in gradient.as_slice().iter().zip(doses) {
        let expected = expected_scale * dose.powf(exponent.get() - 1.0);
        // The backward path adds one power, two products, and the forward
        // response chain to the value bound above.
        let gradient_tolerance = 96.0 * f64::EPSILON * expected.abs();
        assert!((actual - expected).abs() <= gradient_tolerance);
    }
}

#[derive(Clone, Copy)]
enum PairMean {
    RootMeanSquare,
    Harmonic,
}

impl PairMean {
    fn exponent(self) -> f64 {
        match self {
            Self::RootMeanSquare => 2.0,
            Self::Harmonic => -1.0,
        }
    }

    fn value(self, x: f64, y: f64) -> f64 {
        match self {
            Self::RootMeanSquare => f64::midpoint(x * x, y * y).sqrt(),
            Self::Harmonic => 2.0 * x * y / (x + y),
        }
    }

    fn derivative_bound(self, low: f64, high: f64, fixed: f64) -> f64 {
        // Uniform upper bounds on |d³M/dx³| over [low, high].
        match self {
            Self::RootMeanSquare => {
                (3.0 * high * fixed.powi(2))
                    / (core::f64::consts::SQRT_2 * (low.powi(2) + fixed.powi(2)).powf(2.5))
            }
            Self::Harmonic => 12.0 * fixed.powi(2) / (low + fixed).powi(4),
        }
    }

    fn central_difference(self, x: f64, y: f64) -> (f64, f64) {
        // The exact dyadic step is within a factor of two of
        // eps^(1/3) * x for the fixture doses 3 and 4. This balances
        // O(h²) truncation and O(eps/h) evaluation roundoff.
        let h = 2.0_f64.powi(-15);
        let plus = self.value(x + h, y);
        let minus = self.value(x - h, y);
        let derivative = (plus - minus) / (2.0 * h);
        let truncation = self.derivative_bound(x - h, x + h, y) * h * h / 6.0;
        // Each reference formula has up to four arithmetic roundings
        // including sqrt. Eight eps per computed value covers those
        // and the subtraction; dividing by the dyadic step is exact.
        let roundoff = 8.0 * f64::EPSILON * (plus.abs() + minus.abs()) / (2.0 * h);
        (derivative, truncation + roundoff)
    }
}

#[test]
fn moirai_backend_matches_core_value_and_analytic_gradient() {
    assert_backend_contract::<MoiraiBackend>();
}

#[test]
fn sequential_backend_matches_core_value_and_analytic_gradient() {
    assert_backend_contract::<SequentialBackend>();
}

fn assert_central_difference_contract<B>()
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    trace(|| {
        let (doses, references) = tracing::info_span!("arrange")
            .in_scope(|| ([3.0, 4.0], [PairMean::RootMeanSquare, PairMean::Harmonic]));
        for reference in references {
            let (value, gradient) = tracing::info_span!("act").in_scope(|| {
                let exponent = VolumeEffect::new(reference.exponent()).expect("nonzero power");
                let variable = fixture_var::<B>(&doses, true);
                let response = generalized_equivalent_uniform_dose(&variable, exponent)
                    .expect("positive doses");
                response.backward().expect("tracked result");
                (
                    response.tensor.as_slice()[0],
                    variable.grad().expect("tracked input"),
                )
            });
            tracing::info_span!("assert").in_scope(|| {
                let expected = reference.value(doses[0], doses[1]);
                assert!((value - expected).abs() <= 8.0 * f64::EPSILON * expected);
                for (index, &actual) in gradient.as_slice().iter().enumerate() {
                    let (expected, bound) =
                        reference.central_difference(doses[index], doses[1 - index]);
                    assert!(
                        (actual - expected).abs() <= bound,
                        "gradient {index}: {actual}, reference {expected}, bound {bound}"
                    );
                }
            });
        }
    });
}

#[test]
fn moirai_gradient_matches_independent_central_difference() {
    assert_central_difference_contract::<MoiraiBackend>();
}

#[test]
fn sequential_gradient_matches_independent_central_difference() {
    assert_central_difference_contract::<SequentialBackend>();
}

#[test]
fn stabilization_preserves_large_finite_doses() {
    let doses = [f64::MAX / 8.0, f64::MAX / 16.0];
    let exponent = VolumeEffect::new(4.0).expect("fixture exponent is non-zero");
    let variable = fixture_var::<MoiraiBackend>(&doses, true);
    let response = generalized_equivalent_uniform_dose(&variable, exponent)
        .expect("large fixture doses are finite and non-negative");

    assert!(response.tensor.as_slice()[0].is_finite());
    assert!(response.tensor.as_slice()[0] >= doses[1]);
    assert!(response.tensor.as_slice()[0] <= doses[0]);
}

#[test]
fn invalid_observations_return_typed_errors() {
    trace(|| {
        let (positive, negative) = tracing::info_span!("arrange").in_scope(|| {
            (
                VolumeEffect::new(2.0).expect("positive power"),
                VolumeEffect::new(-2.0).expect("negative power"),
            )
        });
        let (empty, invalid) = tracing::info_span!("act").in_scope(|| {
            let empty = fixture_var::<MoiraiBackend>(&[], true);
            let rejected = [
                ([1.0, f64::NAN], positive),
                ([1.0, -1.0], positive),
                ([1.0, 0.0], negative),
            ];
            (
                generalized_equivalent_uniform_dose(&empty, positive),
                rejected.map(|(doses, power)| {
                    generalized_equivalent_uniform_dose(
                        &fixture_var::<MoiraiBackend>(&doses, true),
                        power,
                    )
                }),
            )
        });
        tracing::info_span!("assert").in_scope(|| {
            assert!(matches!(
                empty,
                Err(AutodiffResponseError::EmptyObservation)
            ));
            let expected = [
                (f64::NAN, DoseConstraint::Finite),
                (-1.0, DoseConstraint::NonNegative),
                (0.0, DoseConstraint::PositiveForNegativeExponent),
            ];
            for (result, (sample, required)) in invalid.into_iter().zip(expected) {
                let Err(AutodiffResponseError::InvalidDose {
                    index,
                    value,
                    constraint,
                }) = result
                else {
                    panic!("expected an indexed dose failure");
                };
                assert_eq!(index, 1);
                assert_eq!(value.to_bits(), sample.to_bits());
                assert_eq!(constraint, required);
            }
        });
    });
}

fn assert_near_zero_contract<B>()
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    for exponent in [
        2.0_f64.powi(-60),
        2.0_f64.powi(-60).next_up(),
        f64::from_bits(1),
    ]
    .into_iter()
    .flat_map(|a| [a, -a])
    {
        let (doses, exponent) = tracing::info_span!("arrange").in_scope(|| {
            (
                fixture_var::<B>(&[1.0, 4.0], true),
                VolumeEffect::new(exponent).expect("finite nonzero exponent"),
            )
        });
        let (value, gradient) = tracing::info_span!("act").in_scope(|| {
            let response = generalized_equivalent_uniform_dose(&doses, exponent)
                .expect("positive finite doses");
            response.backward().expect("tracked gEUD supports backward");
            (
                response.tensor.as_slice()[0],
                doses.grad().expect("input gradient"),
            )
        });
        tracing::info_span!("assert").in_scope(|| {
            // The pair's exact value is 2 exp(log(cosh(a ln 2))/a).
            // The two derivatives tend to 2/(2 D_i). At these powers
            // the deviations are below one binary64 ULP; the bound
            // also covers rounding in the native transcendental path.
            assert!((value - 2.0).abs() <= 16.0 * f64::EPSILON, "value {value}");
            for (&actual, expected) in gradient.as_slice().iter().zip([1.0, 0.25]) {
                assert!(
                    (actual - expected).abs() <= 16.0 * f64::EPSILON * expected,
                    "gradient {actual}"
                );
            }
        });
    }
}

#[test]
fn near_zero_values_and_gradients_hold_on_both_cpu_backends() {
    trace(|| {
        assert_near_zero_contract::<SequentialBackend>();
        assert_near_zero_contract::<MoiraiBackend>();
    });
}

fn assert_adjacent_weight_contract<B>()
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    for sign in [-1.0, 1.0] {
        let (doses, exponent) = tracing::info_span!("arrange").in_scope(|| {
            let lower = 1.5_f64;
            let exponent = VolumeEffect::new(sign * 2.0_f64.powi(52)).expect("finite exponent");
            (fixture_var::<B>(&[lower, lower.next_up()], true), exponent)
        });
        let (shape, gradient) = tracing::info_span!("act").in_scope(|| {
            let response = generalized_equivalent_uniform_dose(&doses, exponent)
                .expect("finite positive doses");
            response.backward().expect("tracked result");
            (
                response.tensor.shape_cloned(),
                doses.grad().expect("tracked input"),
            )
        });
        tracing::info_span!("assert").in_scope(|| {
            // The next value is x + 2^-52. Then a log(D_1/D_0) differs
            // from sign * (2/3) by at most 2^-52 / (2 x^2), using
            // 0 <= t - log1p(t) <= t^2/2. M / D_i differs from one
            // by at most 2^-52 / x, so the logistic weights are the
            // partials within rounding and these two explicit bounds.
            assert_eq!(&shape[..], &[1]);
            let upper_weight = 1.0 / (1.0 + (-sign * 2.0_f64 / 3.0).exp());
            let lower_weight = 1.0 - upper_weight;
            for (&actual, expected) in gradient.as_slice().iter().zip([lower_weight, upper_weight])
            {
                assert!(
                    (actual - expected).abs() <= 8.0 * f64::EPSILON,
                    "gradient {actual}, expected {expected}"
                );
            }
        });
    }
}

#[test]
fn adjacent_doses_retain_distinct_power_weights_at_large_exponents() {
    trace(|| {
        assert_adjacent_weight_contract::<SequentialBackend>();
        assert_adjacent_weight_contract::<MoiraiBackend>();
    });
}

fn trace(body: impl FnOnce()) {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, body);
}

#[test]
fn fused_adjoint_chains_through_coeus_and_respects_no_grad() {
    trace(|| {
        let (input, multiplier, seed) = tracing::info_span!("arrange").in_scope(|| {
            let input = Var::<f64, SequentialBackend>::new(
                Tensor::from_slice([2, 2], &[1.0, 2.0, 3.0, 4.0]).expect("matching shape"),
                true,
            )
            .expect("tracked input");
            (
                input,
                fixture_var::<SequentialBackend>(&[2.0], false),
                Tensor::from_slice([1], &[3.0]).expect("scalar seed"),
            )
        });
        let (evaluation, tracked) = tracing::info_span!("act").in_scope(|| {
            let source = coeus_autograd::mul(&input, &multiplier).expect("broadcastable scalar");
            let exponent = VolumeEffect::new(1.0).expect("arithmetic mean");
            let typed =
                generalized_equivalent_uniform_dose(&source, exponent).expect("positive doses");
            typed
                .backward_with_seed(seed)
                .expect("Coeus follows the input creator");
            let _guard = coeus_autograd::no_grad_guard();
            let detached =
                generalized_equivalent_uniform_dose(&source, exponent).expect("positive doses");
            let tracked = detached.grad.is_some() || detached.creator.is_some();
            (detached.tensor.as_slice()[0], tracked)
        });
        tracing::info_span!("assert").in_scope(|| {
            assert_eq!(evaluation.to_bits(), 5.0_f64.to_bits());
            let gradient = input.grad().expect("tracked leaf");
            assert_eq!(gradient.shape(), &[2, 2]);
            assert_eq!(
                gradient
                    .as_slice()
                    .iter()
                    .map(|x| x.to_bits())
                    .collect::<Vec<_>>(),
                [1.5_f64.to_bits(); 4]
            );
            assert!(!tracked);
        });
    });
}

#[test]
fn zero_dose_boundaries_use_right_derivatives_where_defined() {
    trace(|| {
        let exponents = tracing::info_span!("arrange").in_scope(|| [0.5, 1.0, 2.0]);
        for exponent in exponents {
            let (value, derivative_at_zero) = tracing::info_span!("act").in_scope(|| {
                let doses = fixture_var::<MoiraiBackend>(&[0.0, 4.0], true);
                let volume = VolumeEffect::new(exponent).expect("positive exponent");
                let response = generalized_equivalent_uniform_dose(&doses, volume)
                    .expect("positive exponent accepts zero");
                response.backward().expect("one-sided dose derivative");
                (
                    response.tensor.as_slice()[0],
                    doses.grad().expect("tracked dose").as_slice()[0],
                )
            });
            tracing::info_span!("assert").in_scope(|| {
                let (expected, derivative): (f64, f64) = match exponent.total_cmp(&1.0) {
                    core::cmp::Ordering::Less => (1.0, 0.0),
                    core::cmp::Ordering::Equal => (2.0, 0.5),
                    core::cmp::Ordering::Greater => (8.0_f64.sqrt(), 0.0),
                };
                assert!((value - expected).abs() <= 8.0 * f64::EPSILON * expected);
                assert_eq!(derivative_at_zero.to_bits(), derivative.to_bits());
            });
        }
    });
}

#[test]
fn zero_upstream_seed_and_all_zero_doses_produce_finite_zero_gradients() {
    trace(|| {
        for &(doses, exponent, seed) in &[
            (&[0.0, 10.0, 20.0][..], 0.5, 0.0),
            (&[0.0, 0.0, 0.0][..], 2.0, 1.0),
            (&[0.0, 0.0, 0.0][..], 0.5, 1.0),
        ] {
            let variable = fixture_var::<SequentialBackend>(doses, true);
            let volume = VolumeEffect::new(exponent).expect("positive exponent");
            let response =
                generalized_equivalent_uniform_dose(&variable, volume).expect("non-negative doses");
            response
                .backward_with_seed(Tensor::from_slice([1], &[seed]).expect("scalar seed"))
                .expect("backward succeeds");
            let gradient = variable.grad().expect("tracked input");
            for &entry in gradient.as_slice() {
                assert_eq!(entry.to_bits(), 0.0_f64.to_bits());
            }
        }
    });
}
