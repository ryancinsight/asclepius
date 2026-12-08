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

        target.make_contiguous_on(&B::default())?;
        let seed = gradient.as_slice()[0];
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
