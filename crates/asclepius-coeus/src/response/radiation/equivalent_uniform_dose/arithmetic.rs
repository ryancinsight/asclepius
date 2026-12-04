use asclepius::response::radiation::DoseMath;

/// Match the platform scalar functions used by the Coeus CPU backend.
#[derive(Clone, Copy)]
pub(super) struct CpuDoseMath;

impl DoseMath<f64> for CpuDoseMath {
    #[inline]
    fn exp(value: f64) -> f64 {
        value.exp()
    }

    #[inline]
    fn exp_m1(value: f64) -> f64 {
        value.exp_m1()
    }

    #[inline]
    fn ln(value: f64) -> f64 {
        value.ln()
    }

    #[inline]
    fn ln_1p(value: f64) -> f64 {
        value.ln_1p()
    }

    #[inline]
    fn pow(base: f64, exponent: f64) -> f64 {
        base.powf(exponent)
    }
}
