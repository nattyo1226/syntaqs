//! Ordinary traces and Hilbert–Schmidt contractions.

use super::{local::OperatorEvaluator, operator::EvaluatedOperator, terms::Leaf};
use crate::{
    Adjoint, Conjugate, Divide, ExpressionError, HilbertSpace, Identity, LocalOperator, Operator,
    Product, Trace,
    coefficient::{add, multiply, zero},
};
use core::ops::Neg;
use num_traits::{One, Zero};

impl<O, C> LocalOperator<O, C> {
    /// Computes the ordinary, unnormalized local trace without a chosen basis.
    pub fn trace(&self) -> C
    where
        C: Clone + Zero + One + Conjugate<Output = C>,
        O: PartialEq + Product<C, Term = O> + Adjoint<C, Term = O> + Trace<C>,
    {
        let mut result = zero();
        for (coefficient, primitive) in self.evaluated_terms().values() {
            let mut value = primitive.trace();
            if value.is_zero() {
                continue;
            }
            if let Some(c) = coefficient {
                value = multiply(c, value);
                if value.is_zero() {
                    continue;
                }
            }
            result = add(result, value);
        }
        result
    }

    /// Computes the normalized Hilbert–Schmidt inner product `Tr(self† rhs)/d`.
    ///
    /// The local dimension is obtained as `Tr(I)` in the coefficient type. It
    /// must be nonzero and division by it must represent mathematical division.
    pub fn hs_inner_product(&self, rhs: &Self) -> C
    where
        C: Clone + Zero + One + Conjugate<Output = C> + Divide<Output = C>,
        O: Identity + PartialEq + Product<C, Term = O> + Adjoint<C, Term = O> + Trace<C>,
    {
        let dimension = O::identity().trace();
        let mut evaluator = OperatorEvaluator::new();
        let left = evaluator.summands(self, true);
        let right = evaluator.summands(rhs, false);
        let mut result = C::zero();
        for (a, x) in left.iter().flat_map(|sum| sum.terms().iter()) {
            for (b, y) in right.iter().flat_map(|sum| sum.terms().iter()) {
                for term in x.value().product(y.value()) {
                    if term.coefficient.is_zero() {
                        continue;
                    }
                    let trace = term.operand.trace();
                    if trace.is_zero() {
                        continue;
                    }
                    let mut value = term.coefficient * trace.divide(dimension.clone());
                    for c in [b, a].into_iter().flatten() {
                        if value.is_zero() {
                            break;
                        }
                        value = c.clone() * value;
                    }
                    if !value.is_zero() {
                        result = result + value;
                    }
                }
            }
        }
        result
    }
}

impl<I: Ord, O, C> Operator<I, O, C> {
    /// Computes the ordinary full trace using the existing binding.
    pub fn trace(&self) -> Result<C, ExpressionError>
    where
        C: Clone + PartialEq + Zero + One + Conjugate<Output = C> + Neg<Output = C>,
        O: PartialEq
            + Identity
            + crate::HomogeneousParity
            + Product<C, Term = O>
            + Adjoint<C, Term = O>
            + Trace<C>,
    {
        self.trace_in(self.bound_space()?)
    }

    /// Computes full trace on an explicit space, overriding an old binding.
    /// On a graded space, any odd local factor annihilates its tensor term.
    pub fn trace_in(&self, ambient: &HilbertSpace<I>) -> Result<C, ExpressionError>
    where
        C: Clone + PartialEq + Zero + One + Conjugate<Output = C> + Neg<Output = C>,
        O: PartialEq
            + Identity
            + crate::HomogeneousParity
            + Product<C, Term = O>
            + Adjoint<C, Term = O>
            + Trace<C>,
    {
        self.validate(ambient)?;
        let operator = EvaluatedOperator::new(&self.expression, ambient);
        Ok(operator.full_trace(ambient.factor_count()))
    }

    /// Computes the normalized Hilbert–Schmidt inner product `Tr(self† rhs)/D`.
    ///
    /// Contracts independent blocks and divides each primitive local trace
    /// by `Tr(I)` before scaling and summation. The local dimension must be
    /// nonzero and support mathematical division.
    pub fn hs_inner_product(&self, rhs: &Self) -> Result<C, ExpressionError>
    where
        C: Clone
            + PartialEq
            + Zero
            + One
            + Conjugate<Output = C>
            + Neg<Output = C>
            + Divide<Output = C>,
        O: PartialEq
            + Identity
            + crate::HomogeneousParity
            + Product<C, Term = O>
            + Adjoint<C, Term = O>
            + Trace<C>,
    {
        let ambient = self.bound_space()?;
        if !ambient.is_compatible_with(rhs.bound_space()?) {
            return Err(ExpressionError::IncompatibleSpaces);
        }
        self.hs_inner_product_in(rhs, ambient)
    }

    /// Computes `Tr(self† rhs)/D` on an explicit ambient space.
    /// The explicit space overrides old bindings.
    pub fn hs_inner_product_in(
        &self,
        rhs: &Self,
        ambient: &HilbertSpace<I>,
    ) -> Result<C, ExpressionError>
    where
        C: Clone
            + PartialEq
            + Zero
            + One
            + Conjugate<Output = C>
            + Neg<Output = C>
            + Divide<Output = C>,
        O: PartialEq
            + Identity
            + crate::HomogeneousParity
            + Product<C, Term = O>
            + Adjoint<C, Term = O>
            + Trace<C>,
    {
        self.validate(ambient)?;
        rhs.validate(ambient)?;
        Ok(EvaluatedOperator::hs_inner_product(
            &self.expression,
            &rhs.expression,
            ambient,
        ))
    }
}
