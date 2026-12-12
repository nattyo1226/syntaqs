//! Reconstruct expression syntax from collected local terms or placed blocks.

use alloc::vec::Vec;
use core::ops::{Mul, Neg};
use num_complex::Complex;
use num_traits::{Num, NumCast, One, Zero};

use crate::{
    Adjoint, Conjugate, ExpressionError, HilbertSpace, HomogeneousParity, Identity, LocalOperator,
    Operator, Product,
};

impl<O, C> LocalOperator<O, C> {
    /// Evaluates products/adjoints and combines equal natural primitives.
    ///
    /// Equality is primitive equality, not expansion in a linearly independent
    /// basis. Only exactly zero coefficients are removed; there is no tolerance.
    /// The input is unchanged and primitive handles are shared without cloning O.
    pub fn collect_terms(&self) -> Self
    where
        C: Clone + Zero + One + Mul<Output = C> + Conjugate<Output = C>,
        O: PartialEq + Product<C, Term = O> + Adjoint<C, Term = O>,
    {
        Self::sum(self.evaluated_terms().terms().iter().map(|(c, op)| {
            Self::from_shared(op.clone()).into_scaled(c.clone().unwrap_or_else(C::one))
        }))
    }

    /// Collects natural primitives and omits scales that are exactly one.
    /// Used when materializing Lie decomposition generators.
    #[doc(hidden)]
    pub fn collect_terms_compact(&self) -> Self
    where
        C: Clone + PartialEq + Zero + One + Mul<Output = C> + Conjugate<Output = C>,
        O: PartialEq + Product<C, Term = O> + Adjoint<C, Term = O>,
    {
        let one = C::one();
        Self::sum(self.evaluated_terms().terms().iter().map(
            |(coefficient, op)| match coefficient {
                Some(c) if c != &one => Self::from_shared(op.clone()).into_scaled(c.clone()),
                _ => Self::from_shared(op.clone()),
            },
        ))
    }
}

impl<I: Ord, O, C> Operator<I, O, C> {
    /// Evaluates products and adjoints and collects equal natural operator terms.
    ///
    /// Disjoint factor blocks remain factored. Within each block, coefficients
    /// of equal ordered primitive products are added and exact zeros are removed.
    /// Coefficient equality compares the internal weights of common blocks
    /// before factoring them out of a sum. The collected expression omits
    /// scales equal to one and neutral identity factors in products.
    /// Graded products use homogeneous primitive parities and the ambient order.
    /// The explicit space overrides any old binding and is validated before
    /// evaluation. The result is bound to that space, including for zero.
    pub fn collect_terms_in(&self, ambient: &HilbertSpace<I>) -> Result<Self, ExpressionError>
    where
        C: Clone + PartialEq + Zero + One + Conjugate<Output = C> + Neg<Output = C>,
        O: PartialEq + Identity + HomogeneousParity + Product<C, Term = O> + Adjoint<C, Term = O>,
    {
        self.validate(ambient)?;
        let evaluated = super::operator::EvaluatedOperator::new(&self.expression, ambient);
        let factors: Vec<_> = ambient.leaves().collect();
        Ok(Self {
            expression: evaluated.expression(&factors),
            ambient: Some(ambient.clone()),
        })
    }
}

impl<I, O, R> Operator<I, O, Complex<R>>
where
    I: Ord,
    R: Copy + Num + NumCast + Neg<Output = R>,
    O: PartialEq
        + Identity
        + HomogeneousParity
        + Product<Complex<R>, Term = O>
        + Adjoint<Complex<R>, Term = O>,
{
    /// Returns the ordinary commutator bound to the explicit ambient space.
    /// As with binding, the space replaces existing bindings and must contain
    /// every referenced factor. Use a symbolic product difference whenever
    /// sparse collection cannot safely skip commuting pairs.
    #[doc(hidden)]
    pub fn commutator_in(
        &self,
        rhs: &Self,
        ambient: &HilbertSpace<I>,
    ) -> Result<Self, ExpressionError> {
        let left = self.bind(ambient)?;
        let right = rhs.bind(ambient)?;
        match left.sparse_commutator(&right, ambient) {
            Some(collected) => Ok(collected),
            None => left.commutator(&right),
        }
    }

    /// Collects the ordinary commutator when both operands evaluate to single
    /// overlapping sparse blocks. Uses the validated explicit ambient space.
    /// Returns `None` when the caller should evaluate its symbolic commutator.
    /// Disjoint commuting term pairs cancel before coefficient accumulation.
    #[doc(hidden)]
    pub fn try_collect_commutator_in(
        &self,
        rhs: &Self,
        ambient: &HilbertSpace<I>,
    ) -> Result<Option<Self>, ExpressionError> {
        self.validate(ambient)?;
        rhs.validate(ambient)?;
        Ok(self.sparse_commutator(rhs, ambient))
    }

    // Both operands have already been validated against ambient.
    fn sparse_commutator(&self, rhs: &Self, ambient: &HilbertSpace<I>) -> Option<Self> {
        super::operator::EvaluatedOperator::commutator(&self.expression, &rhs.expression, ambient)
            .map(|evaluated| {
                let factors: Vec<_> = ambient.leaves().collect();
                Self {
                    expression: evaluated.expression(&factors),
                    ambient: Some(ambient.clone()),
                }
            })
    }
}
