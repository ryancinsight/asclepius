use std::sync::Arc;

use aequitas::systems::si::quantities::AbsorbedDose;
use asclepius::{
    ResponseError, ValueConstraint, VolumeEffect,
    response::radiation::GeneralizedEquivalentUniformDose,
};
use coeus_autograd::{Var, is_grad_enabled};
use coeus_core::{CpuAddressableStorage, CpuAddressableStorageMut};
use coeus_ops::BackendOps;
use coeus_tensor::Tensor;

use crate::{AutodiffResponseError, DoseConstraint};

mod arithmetic;
mod node;

use arithmetic::CpuDoseMath;
use node::EquivalentDoseNode;

/// Build the stabilized generalized equivalent uniform dose law on a Coeus tape.
///
/// Uses the shared Asclepius power mean and records one Coeus node with its
/// analytical vector–Jacobian product. `doses` are interpreted in SI base units
/// (Gray, `Gy`), and the returned scalar variable holds gEUD in Gray (`Gy`).
/// The node borrows CPU-addressable samples for evaluation, retains the input
/// variable through Coeus ownership, and accumulates into the existing gradient
/// buffer. Dose-sized intermediate tensors are unnecessary.
///
/// The reference scale is detached. With `l_i = log(D_i/s)` and
/// `L = log(mean(exp(a l_i)))`, the partial on positive doses is
/// `exp((a-1) l_i + L/a - L)/N`. Holding `s` fixed gives the derivative
/// because the scaled power mean is independent of the choice of `s`.
/// For reverse-mode stability, a zero upstream seed skips accumulation
/// without forming `0 * inf` or `0 * NaN`, and non-finite one-sided or
/// undefined zero-dose partials (`0 < a < 1` at `D_i = 0`, or all-zero doses
/// with `a != 1`) are mapped to the finite subgradient `0.0`.
///
/// # Panics
///
/// Panics if the input tensor is non-contiguous, as required by Coeus's
/// borrowed slice access.
///
/// # Errors
///
/// Returns [`AutodiffResponseError::EmptyObservation`] for an empty tensor,
/// [`AutodiffResponseError::InvalidDose`] for non-finite or negative doses, or
/// for a zero dose with a negative volume-effect exponent. Returns
/// [`AutodiffResponseError::Evaluation`] for an indeterminate law result or
/// [`AutodiffResponseError::Backend`] for Coeus storage errors.
///
/// # Examples
///
/// ```
/// use asclepius::VolumeEffect;
/// use asclepius_coeus::response::radiation::generalized_equivalent_uniform_dose;
/// use coeus_autograd::Var;
/// use coeus_core::SequentialBackend;
/// use coeus_tensor::Tensor;
///
/// let doses = Var::<f64, SequentialBackend>::new(
///     Tensor::from_slice([3], &[40.0, 50.0, 60.0])
///         .expect("invariant: example shape matches data"),
///     true,
/// )
/// .expect("invariant: example gradient buffer allocation succeeds");
/// let exponent = VolumeEffect::new(1.0).expect("finite non-zero exponent");
/// let geud = generalized_equivalent_uniform_dose(&doses, exponent)
///     .expect("valid absorbed doses");
///
/// assert_eq!(geud.tensor.as_slice(), &[50.0]);
/// ```
#[must_use = "the returned variable carries the differentiable response"]
pub fn generalized_equivalent_uniform_dose<B>(
    doses: &Var<f64, B>,
    volume_effect: VolumeEffect<f64>,
) -> Result<Var<f64, B>, AutodiffResponseError<B::Error>>
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    let evaluation = GeneralizedEquivalentUniformDose::new(volume_effect)
        .evaluate_mapped(
            doses.tensor.as_slice(),
            |&value| AbsorbedDose::from_base(value),
            CpuDoseMath,
        )
        .map_err(map_evaluation_error)?;
    let backend = B::default();
    let tensor = Tensor::from_slice_on([1], &[evaluation.dose().into_base()], &backend)?;
    let mut output = Var::new(tensor, is_grad_enabled() && doses.grad.is_some())?;
    if let Some(gradient) = &output.grad {
        // Coeus's runtime tape erases operation types between nodes. The
        // evaluation and per-element adjoint remain statically specialized.
        output.creator = Some(Arc::new(EquivalentDoseNode {
            input: doses.clone(),
            output_gradient: Arc::clone(gradient),
            evaluation,
        }));
    }
    Ok(output)
}

fn map_evaluation_error<E>(error: ResponseError<f64>) -> AutodiffResponseError<E> {
    match error {
        ResponseError::EmptyObservation => AutodiffResponseError::EmptyObservation,
        ResponseError::InvalidObservation { index, source } => {
            let value = *source.value();
            let constraint = if !value.is_finite() {
                DoseConstraint::Finite
            } else if source.constraint() == ValueConstraint::FinitePositive {
                DoseConstraint::PositiveForNegativeExponent
            } else {
                DoseConstraint::NonNegative
            };
            AutodiffResponseError::InvalidDose {
                index,
                value,
                constraint,
            }
        }
        other => AutodiffResponseError::Evaluation(other),
    }
}
