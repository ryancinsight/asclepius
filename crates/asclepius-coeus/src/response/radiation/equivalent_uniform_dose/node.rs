//! Coeus tape node for the shared generalized dose evaluation.

use std::sync::Arc;

use aequitas::systems::si::quantities::AbsorbedDose;
use asclepius::response::radiation::EquivalentDoseEvaluation;
use coeus_autograd::{BackwardNode, GradBuffer, Var};
use coeus_core::{BackendError, CpuAddressableStorage, CpuAddressableStorageMut};
use coeus_ops::BackendOps;
use coeus_tensor::Tensor;

use super::arithmetic::CpuDoseMath;

pub(super) struct EquivalentDoseNode<B: BackendOps<f64> + Default> {
    pub(super) input: Var<f64, B>,
    pub(super) output_gradient: Arc<GradBuffer<f64, B>>,
    pub(super) evaluation: EquivalentDoseEvaluation<f64, CpuDoseMath>,
}

impl<B> BackwardNode<f64, B> for EquivalentDoseNode<B>
where
    B: BackendOps<f64> + Default,
    B::DeviceBuffer<f64>: CpuAddressableStorage<f64> + CpuAddressableStorageMut<f64>,
{
    fn op_name(&self) -> &'static str {
        "asclepius_geud"
    }

    fn output_grad(&self) -> &Arc<GradBuffer<f64, B>> {
        &self.output_gradient
    }

    fn inputs(&self) -> &[Var<f64, B>] {
        core::slice::from_ref(&self.input)
    }

    fn backward(
        &self,
        gradient: &Tensor<f64, B>,
        input_gradients: &[Option<Arc<GradBuffer<f64, B>>>],
    ) -> Result<(), B::Error> {
        let Some(Some(input_gradient)) = input_gradients.first() else {
            return Ok(());
        };
        let target = input_gradient.write();
        let observation = &self.input.tensor;
        if target.shape() != observation.shape() {
            return Err(BackendError::ShapeMismatch {
                operation: self.op_name(),
                lhs: target.shape().to_vec(),
                rhs: observation.shape().to_vec(),
            }
            .into());
        }

        if gradient.shape() != [1] {
            return Err(BackendError::ShapeMismatch {
                operation: self.op_name(),
                lhs: gradient.shape().to_vec(),
                rhs: vec![1],
            }
            .into());
        }

        target.make_contiguous_on(&B::default())?;
        let Some(&seed) = gradient.as_slice().first() else {
            return Err(BackendError::ShapeMismatch {
                operation: self.op_name(),
                lhs: gradient.shape().to_vec(),
                rhs: vec![1],
            }
            .into());
        };
        if seed == 0.0 {
            return Ok(());
        }
        for (destination, &dose) in target
            .as_mut_slice()?
            .iter_mut()
            .zip(observation.as_slice())
        {
            let partial = self.evaluation.partial(AbsorbedDose::from_base(dose));
            let contribution = if partial.is_finite() { partial } else { 0.0 };
            *destination += seed * contribution;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use asclepius::VolumeEffect;
    use coeus_autograd::Var;
    use coeus_core::{BackendError, SequentialBackend};
    use coeus_tensor::Tensor;

    use crate::response::radiation::generalized_equivalent_uniform_dose;

    #[test]
    fn backward_rejects_non_scalar_upstream_gradient_shapes() {
        let doses = Var::<f64, SequentialBackend>::new(
            Tensor::from_slice([2], &[3.0, 4.0]).expect("matching shape"),
            true,
        )
        .expect("gradient buffer");
        let exponent = VolumeEffect::new(1.0).expect("non-zero exponent");
        let output =
            generalized_equivalent_uniform_dose(&doses, exponent).expect("valid positive doses");
        let node = output.creator.as_ref().expect("tracked output has creator");
        let input_gradients = [doses.grad.clone()];

        for (shape, data) in [([0], &[][..]), ([2], &[1.0, 2.0][..])] {
            let gradient =
                Tensor::<f64, SequentialBackend>::from_slice(shape, data).expect("valid tensor");
            let error = node
                .backward(&gradient, &input_gradients)
                .expect_err("non-scalar upstream gradient must fail");
            assert!(
                matches!(
                    error,
                    BackendError::ShapeMismatch {
                        operation: "asclepius_geud",
                        ref lhs,
                        ref rhs,
                    } if lhs == &shape && rhs == &[1]
                ),
                "unexpected error for shape {shape:?}: {error:?}"
            );
        }
    }
}
