//! Compensated summation shared by the thermal kernel and gEUD. The
//! accumulators monomorphize per scalar, with no widening or dispatch.

use eunomia::{NumericElement, RealField};

/// Kahan's running compensated sum of same-sign terms.
///
/// # Theorem: precision independent of the term count
///
/// For `n` same-sign terms with exact sum `S` and unit roundoff `u`, the
/// compensated total is within `(2u + O(n u^2)) |S|` of `S` (Higham,
/// *Accuracy and Stability of Numerical Algorithms*, 2nd ed., section 4.3),
/// rather than the `(n - 1) u |S|` of a plain left-to-right sum. Every
/// reduction in the crate adds terms of one sign: nonnegative thermal
/// increments and gEUD weights, and nonpositive oriented logarithms.
///
/// The correction is fed back into the next term, so it stays within one
/// unit in the last place of the running sum. That is what keeps a sum
/// advancing when each term is far below half an ulp of the total, the case
/// in which a plain sum freezes. Neumaier's variant instead accumulates
/// the lost low parts in a second plain sum, which then freezes in the same
/// way for long `f32` histories, so it is not used here.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CompensatedSum<T> {
    sum: T,
    correction: T,
}

impl<T: RealField> CompensatedSum<T> {
    /// Start from an exact zero.
    #[inline]
    pub(crate) fn new() -> Self {
        let zero = <T as NumericElement>::ZERO;
        Self {
            sum: zero,
            correction: zero,
        }
    }

    /// Add one term.
    #[inline]
    pub(crate) fn add(&mut self, value: T) {
        let corrected = value - self.correction;
        let next = self.sum + corrected;
        // The rounding error of `next`, exact while the running sum dominates
        // the corrected term, is subtracted from the next term.
        self.correction = (next - self.sum) - corrected;
        self.sum = next;
    }

    /// Return the compensated total, with the pending correction applied.
    #[inline]
    pub(crate) fn total(&self) -> T {
        self.sum - self.correction
    }
}

/// Return the compensated total of a sequence of same-sign terms.
#[inline]
pub(crate) fn compensated_sum<T: RealField>(values: impl Iterator<Item = T>) -> T {
    let mut sum = CompensatedSum::new();
    for value in values {
        sum.add(value);
    }
    sum.total()
}

/// Terms summed plainly before one compensated step.
const BLOCK: u8 = 8;

/// Streaming blocked compensated sum of same-sign terms.
///
/// Up to eight consecutive terms are added plainly, and each block subtotal is
/// then added to a [`CompensatedSum`]. A block of same-sign terms carries at
/// most `gamma_7 = 7u / (1 - 7u)` relative error, so the total stays within
/// `(gamma_7 + 2u + O(n u^2 / 8)) |S|` of the exact sum `S`, independent of
/// how small each term is next to the total. Only one term in eight pays the
/// compensated step's dependent operations.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BlockedSum<T> {
    blocks: CompensatedSum<T>,
    base: T,
    block: T,
    pending: u8,
}

impl<T: RealField> BlockedSum<T> {
    /// Start from an exact zero.
    #[inline]
    pub(crate) fn new() -> Self {
        let zero = <T as NumericElement>::ZERO;
        Self {
            blocks: CompensatedSum::new(),
            base: zero,
            block: zero,
            pending: 0,
        }
    }

    /// Add one term and return the running estimate of the total.
    ///
    /// The estimate is the compensated total of the completed blocks plus the
    /// plain subtotal of the open block, so it is non-finite exactly when a
    /// term is non-finite or the estimate overflows. Within a block it is
    /// non-decreasing for nonnegative terms; when a block closes, the next
    /// estimate starts from the refreshed compensated total, which can lie
    /// an ulp below the last estimate.
    #[inline]
    pub(crate) fn add(&mut self, value: T) -> T {
        self.block += value;
        let estimate = self.base + self.block;
        self.pending += 1;
        if self.pending == BLOCK {
            self.blocks.add(self.block);
            self.base = self.blocks.total();
            self.block = <T as NumericElement>::ZERO;
            self.pending = 0;
        }
        estimate
    }

    /// Return the compensated total, including the open block.
    #[inline]
    pub(crate) fn total(&self) -> T {
        let mut blocks = self.blocks;
        if self.pending != 0 {
            blocks.add(self.block);
        }
        blocks.total()
    }
}
