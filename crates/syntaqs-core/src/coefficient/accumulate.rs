//! Select the arithmetic used inside composite operator contractions.
use super::{Conjugate, binary_scale::BinaryScale, scaled::Scaled};
use core::ops::Neg;
use num_traits::{One, Zero};

/// Converts a coefficient to and from its contraction representation.
///
/// Implement [`BinaryScale`] for a real type to select [`Scaled`] automatically
/// for that type and its `num_complex::Complex` counterpart. A coefficient
/// with its own representation can implement this trait directly instead.
/// Conversions must preserve the scalar operations, zero and conjugation
/// up to the precision and range of the representations.
pub trait Accumulate: Sized {
    /// Internal scalar. Normalized HS additionally requires mathematical division.
    type Accumulator: Clone
        + Zero
        + One
        + Neg<Output = Self::Accumulator>
        + Conjugate<Output = Self::Accumulator>;
    /// Starts a contraction or introduces a coefficient.
    fn into_accumulator(self) -> Self::Accumulator;
    /// Restores the requested coefficient precision and range.
    fn from_accumulator(value: Self::Accumulator) -> Self;
}

impl<C> Accumulate for C
where
    C: BinaryScale + Clone + Zero + One + Neg<Output = C> + Conjugate<Output = C>,
{
    type Accumulator = Scaled<Self>;
    fn into_accumulator(self) -> Self::Accumulator {
        Scaled::new(self)
    }
    fn from_accumulator(value: Self::Accumulator) -> Self {
        value.into_inner()
    }
}
