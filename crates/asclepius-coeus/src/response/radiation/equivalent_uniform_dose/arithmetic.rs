use asclepius::response::radiation::DoseMath;

/// Match the platform scalar functions used by the Coeus CPU backend.
///
/// Retained instead of [`asclepius::response::radiation::ScalarDoseMath`]
/// because `eunomia` 0.14.3 routes `f64` transcendentals through pure-Rust
/// `libm` 0.2.16 even with `feature = "std"`, whereas inherent `f64` methods
/// call the platform C `libm`. Measured over 2,000,000 `f64` samples on
/// Linux `x86_64`, the two diverge by up to 1 ULP across all five operations
/// (`exp`: 113,858/2,000,000; `exp_m1`: 1,452/2,000,000; `ln`:
/// 34,899/1,399,616; `ln_1p`: 512/1,800,182; `powf`: 136,190/1,399,616).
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
