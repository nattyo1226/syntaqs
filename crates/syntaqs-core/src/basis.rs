//! Local basis expansion, indexing, and lazy enumeration.

use crate::{Dimension, LinearCombination};

mod enumeration;
mod expansion;

/// Lookup and enumeration of the primitives in a complete, ordered basis.
///
/// Elements form a linearly independent spanning set of the primitive space.
/// `element` and `index` are inverses on this set, and `elements` yields the
/// same members in index order. Configurable bases must reject invalid
/// configurations at construction.
///
/// Each basis value defines one element order for `P` across coefficient types.
pub trait BasisElements<P> {
    /// Retrieves the basis element at a zero-based index, or `None` outside the basis.
    fn element(&self, index: usize) -> Option<P>;

    /// Returns the zero-based index, or `None` for a non-basis primitive.
    fn index(&self, primitive: &P) -> Option<usize>;

    /// Yields each basis element exactly once in index order.
    fn elements(&self) -> impl Iterator<Item = P> + '_ {
        (0..).map_while(|index| self.element(index))
    }
}

/// Coefficient expansion in the ordered elements defined by [`BasisElements`].
///
/// Implementations expand every valid target primitive while preserving its
/// mathematical value. Numeric bounds belong to each concrete implementation.
pub trait Basis<P, C>: BasisElements<P> {
    /// Expands a primitive into coefficients of zero-based basis indices.
    fn expand_indices(&self, primitive: &P) -> LinearCombination<usize, C>;

    /// Expands a primitive and resolves the returned indices into owned elements.
    /// Returns [`BasisError::InvalidEnumeration`] if an index has no element.
    fn expand(&self, primitive: &P) -> Result<LinearCombination<P, C>, BasisError> {
        self.expand_indices(primitive)
            .try_map(|index| self.element(index).ok_or(BasisError::InvalidEnumeration))
    }
}

use alloc::{collections::BTreeMap, vec::Vec};

use crate::{DimensionOverflow, ExpressionError};

/// An invalid basis expansion, coordinate, or selected expression space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum BasisError {
    /// An element returned by the basis has no index in that basis.
    #[error("basis expansion returned a non-basis primitive")]
    NonBasisElement,
    /// A basis index does not fit the primitive's span dimension.
    #[error("basis index {index} is outside the local dimension {dimension}")]
    IndexOutOfBounds {
        /// Invalid local basis index.
        index: usize,
        /// Local state-space or operator-space dimension.
        dimension: usize,
    },
    /// Enumeration and the basis index function disagree.
    #[error("basis enumeration disagrees with its indices or dimension")]
    InvalidEnumeration,
    /// A required dimension or coordinate cannot be represented as `usize`.
    #[error(transparent)]
    Dimension(#[from] DimensionOverflow),
    /// The expression has no ambient space or refers to an incompatible space.
    #[error(transparent)]
    Expression(#[from] ExpressionError),
}

/// Aggregated sparse coordinates in a borrowed, uniform local basis.
///
/// Each entry's index has one digit per factor, in tensor order. Digits are
/// local basis indices; lexicographic entry order is mixed-radix basis order.
/// A local expression has one digit; the unit space has the empty index.
/// Exact zero coefficients are omitted, without approximate pruning.
///
/// `H` is `()` for local expressions and [`crate::HilbertSpace<I>`] for placed
/// expressions. The latter shares the selected space without cloning indices.
/// Coordinates own their coefficients and borrow only the basis, not the source
/// expression. No dense vector, matrix, or collection of all basis elements is
/// constructed. The basis must retain the same interpretation while borrowed.
pub struct Coordinates<'b, B, C, H = ()> {
    pub(crate) basis: &'b B,
    pub(crate) space: H,
    pub(crate) factor_count: usize,
    pub(crate) dim_local: Option<usize>,
    pub(crate) entries: BTreeMap<Vec<usize>, C>,
}

// Expansion validates every local digit before constructing Coordinates.
// A flat index may fit even when the full tensor dimension does not.
fn flat_index(digits: &[usize], local: Option<usize>) -> Result<usize, DimensionOverflow> {
    digits.iter().try_fold(0usize, |index, &digit| {
        let radix = local.expect("nonempty coordinate");
        debug_assert!(digit < radix);
        index
            .checked_mul(radix)
            .and_then(|n| n.checked_add(digit))
            .ok_or(DimensionOverflow)
    })
}

impl<'b, B, C, H> Coordinates<'b, B, C, H> {
    /// Borrows the local basis applied to every factor.
    pub fn basis(&self) -> &'b B {
        self.basis
    }

    /// Borrows the selected space, or `()` for a local expression.
    pub fn space(&self) -> &H {
        &self.space
    }

    /// Returns the number of indexed factors (one for a local expression).
    pub fn factor_count(&self) -> usize {
        self.factor_count
    }

    /// Returns the local basis size, or `None` on the zero-factor unit space.
    pub fn dim_local(&self) -> Option<usize> {
        self.dim_local
    }

    /// Computes the full coordinate-space dimension, detecting overflow.
    ///
    /// This can fail while sparse entries and basis expansion remain usable.
    pub fn dim(&self) -> Result<usize, DimensionOverflow> {
        crate::space::tensor_dimension(self.factor_count, self.dim_local.unwrap_or(1))
    }

    /// Returns the number of stored nonzero coordinates.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether all coordinates are exactly zero.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Borrows unique aggregated entries in basis order, including their digits.
    pub fn entries(&self) -> impl ExactSizeIterator<Item = (&[usize], &C)> + '_ {
        self.entries.iter().map(|(index, c)| (index.as_slice(), c))
    }

    /// Converts each stored index to a flat index, detecting overflow per entry.
    ///
    /// This does not allocate a dense vector or require that the total dimension
    /// fit `usize`. The rightmost digit changes fastest; the empty index is 0.
    pub fn flat_entries(
        &self,
    ) -> impl ExactSizeIterator<Item = Result<(usize, &C), DimensionOverflow>> + '_ {
        self.entries()
            .map(|(digits, c)| Ok((flat_index(digits, self.dim_local)?, c)))
    }

    /// Moves coefficients into flat entries in the same order as [`Self::flat_entries`].
    /// Checks overflow per entry without computing the full dimension or cloning C.
    pub fn into_flat_entries(
        self,
    ) -> impl ExactSizeIterator<Item = Result<(usize, C), DimensionOverflow>> {
        let local = self.dim_local;
        self.into_entries()
            .map(move |(digits, c)| Ok((flat_index(&digits, local)?, c)))
    }

    /// Moves out the aggregated entries in basis order.
    pub fn into_entries(self) -> impl ExactSizeIterator<Item = (Vec<usize>, C)> {
        self.entries.into_iter()
    }
}

/// Returns the state basis size from the span of state primitive S.
pub fn dim_state<S: Dimension>() -> Result<usize, DimensionOverflow> {
    Ok(S::dim()?.get())
}

/// Returns the operator basis size from the span of operator primitive O.
///
/// This is already the operator-space dimension, not a value to square again.
pub fn dim_op<O: Dimension>() -> Result<usize, DimensionOverflow> {
    Ok(O::dim()?.get())
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn owned_flat_entries_move_nonclone_values_and_check_each_index() {
        #[derive(Debug, PartialEq)]
        struct Weight(u8);
        let n = usize::BITS as usize + 1;
        let mut leading_zero = vec![1; n];
        leading_zero[0] = 0;
        let coords = Coordinates {
            basis: &(),
            space: (),
            factor_count: n,
            dim_local: Some(2),
            entries: BTreeMap::from([(leading_zero, Weight(1)), (vec![1; n], Weight(2))]),
        };
        assert_eq!(coords.dim(), Err(DimensionOverflow));
        {
            let mut borrowed = coords.flat_entries();
            assert_eq!(borrowed.len(), 2);
            assert_eq!(borrowed.next(), Some(Ok((usize::MAX, &Weight(1)))));
            assert_eq!(borrowed.next(), Some(Err(DimensionOverflow)));
        }
        let mut owned = coords.into_flat_entries();
        assert_eq!(owned.len(), 2);
        assert_eq!(owned.next(), Some(Ok((usize::MAX, Weight(1)))));
        assert_eq!(owned.len(), 1);
        assert_eq!(owned.next(), Some(Err(DimensionOverflow)));
        assert_eq!(owned.len(), 0);
    }
}
