//! Gram matrices, coordinates, and projections of operator families.

use super::validation::{hermiticity, norm};
use super::*;
use syntaqs_core::expression::error::ExpressionError;

/// Full complex normalized-HS Gram matrix, retaining the originating family.
pub struct GramMatrix<'a, E: FamilyExpression> {
    pub(super) family: &'a OperatorFamily<E>,
    pub(super) values: Array2<Complex<E::Real>>,
    pub(super) norms: Array1<E::Real>,
    pub(super) options: NumericalOptions<E::Real>,
}

impl<'a, E: FamilyExpression> GramMatrix<'a, E> {
    /// The exact originating family.
    pub fn family(&self) -> &'a OperatorFamily<E> {
        self.family
    }
    /// `G[i,j] = Tr(B_i† B_j)/D`, including complex entries of invalid candidates.
    pub fn values(&self) -> &Array2<Complex<E::Real>> {
        &self.values
    }
    /// Numerical settings used when evaluating this matrix and its norms.
    pub fn options(&self) -> &NumericalOptions<E::Real> {
        &self.options
    }
}

/// An explicitly reusable real Gram LU factorization with fixed settings.
pub struct GramFactorization<'a, E: FamilyExpression> {
    family: &'a OperatorFamily<E>,
    factor: LUFactorized<OwnedRepr<E::Real>>,
    norms: Array1<E::Real>,
    independence: IndependenceReport<E::Real>,
    options: NumericalOptions<E::Real>,
}

/// Real projection coordinates tied to a particular ordered family.
pub struct FamilyCoordinates<'a, E: FamilyExpression> {
    family: &'a OperatorFamily<E>,
    values: Array1<E::Real>,
}

struct TargetCoordinates<'a, E: FamilyExpression> {
    coordinates: FamilyCoordinates<'a, E>,
    norm: E::Real,
}

impl<'a, E: FamilyExpression> FamilyCoordinates<'a, E> {
    /// The exact originating family, including its context and order.
    pub fn family(&self) -> &'a OperatorFamily<E> {
        self.family
    }
    /// Real coefficients in family order, including for an out-of-span target.
    pub fn values(&self) -> &Array1<E::Real> {
        &self.values
    }
    /// Reconstructs the projection represented by these coordinates.
    pub fn reconstruct(&self) -> Result<E, LieError<E::Real>> {
        self.family.reconstruct(self.values.view())
    }
}

/// A projection, its expression residual, and the effective span-membership check.
pub struct Projection<'a, E: FamilyExpression> {
    coordinates: FamilyCoordinates<'a, E>,
    target: E,
    operator: E,
    residual: E,
    check: ToleranceCheck<E::Real>,
}

impl<'a, E: FamilyExpression> Projection<'a, E> {
    /// Real projection coordinates retaining the originating family.
    pub fn coordinates(&self) -> &FamilyCoordinates<'a, E> {
        &self.coordinates
    }
    /// Shared original target expression.
    pub fn target(&self) -> &E {
        &self.target
    }
    /// Reconstructed projection in the family context.
    pub fn operator(&self) -> &E {
        &self.operator
    }
    /// Shared expression `target - projection` in the family context.
    pub fn residual_operator(&self) -> &E {
        &self.residual
    }
    /// Scalar normalized HS norm of the residual.
    pub fn residual_norm(&self) -> E::Real {
        self.check.measured
    }
    /// Residual check with the target's normalized HS norm as scale.
    pub fn span_check(&self) -> &ToleranceCheck<E::Real> {
        &self.check
    }
    /// Whether the target is in the span within the recorded residual bound.
    pub fn in_span(&self) -> bool {
        self.check.passed()
    }
}

impl<E: FamilyExpression> OperatorFamily<E>
where
    NumericalOptions<E::Real>: Default,
{
    /// Obtains real projection coordinates, also for an out-of-span Hermitian target.
    /// Both the family and target must be Hermitian; the family must be independent.
    pub fn coefficients(
        &self,
        target: &E,
        options: &NumericalOptions<E::Real>,
    ) -> Result<FamilyCoordinates<'_, E>, LieError<E::Real>> {
        self.gram(options)?.factorize()?.coefficients(target)
    }

    /// Projects a Hermitian target and records residual and span diagnostics.
    pub fn project(
        &self,
        target: &E,
        options: &NumericalOptions<E::Real>,
    ) -> Result<Projection<'_, E>, LieError<E::Real>> {
        self.gram(options)?.factorize()?.project(target)
    }

    /// Returns the normalized HS norm of `target - project(target)`.
    pub fn residual(
        &self,
        target: &E,
        options: &NumericalOptions<E::Real>,
    ) -> Result<E::Real, LieError<E::Real>> {
        Ok(self.project(target, options)?.residual_norm())
    }

    /// Tests the residual against `options.residual`, scaled by the target HS norm.
    pub fn in_span(
        &self,
        target: &E,
        options: &NumericalOptions<E::Real>,
    ) -> Result<bool, LieError<E::Real>> {
        Ok(self.project(target, options)?.in_span())
    }
}

impl<'a, E: FamilyExpression> GramMatrix<'a, E>
where
    NumericalOptions<E::Real>: Default,
{
    /// Checks Hermiticity, real Gram entries, and independence, then factors `G`.
    /// No pseudoinverse or element removal is used for a singular family.
    pub fn factorize(&self) -> Result<GramFactorization<'a, E>, LieError<E::Real>> {
        let analysis = self.checked_spectrum()?;
        #[cfg(test)]
        super::gram::LU_CALLS.set(super::gram::LU_CALLS.get() + 1);
        let factor = analysis.real.factorize().map_err(NumericalError::from)?;
        Ok(GramFactorization {
            family: self.family,
            factor,
            norms: self.norms.clone(),
            independence: analysis.independence,
            options: self.options,
        })
    }
}

impl<'a, E: FamilyExpression> GramFactorization<'a, E>
where
    NumericalOptions<E::Real>: Default,
{
    /// The exact originating family.
    pub fn family(&self) -> &'a OperatorFamily<E> {
        self.family
    }
    /// Fixed settings used for this factorization and subsequent targets.
    pub fn options(&self) -> &NumericalOptions<E::Real> {
        &self.options
    }
    /// Effective Gram-eigenvalue diagnostics used to admit the factorization.
    pub fn independence(&self) -> &IndependenceReport<E::Real> {
        &self.independence
    }

    fn target_overlaps<'b>(
        &'b self,
        target: &'b E,
    ) -> impl Iterator<Item = Result<Complex<E::Real>, ExpressionError>> + 'b {
        self.family
            .iter()
            .map(|operator| operator.hs_in(target, &self.family.context))
    }

    fn solve_target<Hs>(
        &self,
        target: &E,
        overlaps: impl FnOnce() -> Result<Hs, ExpressionError>,
    ) -> Result<TargetCoordinates<'a, E>, LieError<E::Real>>
    where
        Hs: IntoIterator<Item = Result<Complex<E::Real>, ExpressionError>>,
    {
        target.in_context(&self.family.context)?;
        let target_norm = norm(target, &self.family.context, E::Real::zero(), &self.options)?;
        let check = hermiticity(target, &self.family.context, target_norm, &self.options)?;
        if !check.passed() {
            return Err(LieError::NonHermitianTarget { check });
        }
        let rhs = self
            .norms
            .iter()
            .zip(overlaps()?)
            .map(|(&operator_norm, value)| {
                Ok(real_coordinate(
                    value?,
                    operator_norm * target_norm,
                    &self.options,
                )?)
            })
            .collect::<Result<Vec<_>, LieError<E::Real>>>()?;
        let values = self
            .factor
            .solve(&Array1::from_vec(rhs))
            .map_err(NumericalError::from)?;
        finite(values.iter().copied())?;
        Ok(TargetCoordinates {
            coordinates: FamilyCoordinates {
                family: self.family,
                values,
            },
            norm: target_norm,
        })
    }

    /// Solves `G c = b` for a new target without refactoring the family Gram matrix.
    pub fn coefficients(&self, target: &E) -> Result<FamilyCoordinates<'a, E>, LieError<E::Real>> {
        Ok(self
            .solve_target(target, || Ok(self.target_overlaps(target)))?
            .coordinates)
    }

    /// Projects a new target using the retained factorization and settings.
    pub fn project(&self, target: &E) -> Result<Projection<'a, E>, LieError<E::Real>> {
        self.project_with_overlaps(target, || Ok(self.target_overlaps(target)))
    }

    pub(crate) fn project_with_overlaps<Hs>(
        &self,
        target: &E,
        overlaps: impl FnOnce() -> Result<Hs, ExpressionError>,
    ) -> Result<Projection<'a, E>, LieError<E::Real>>
    where
        Hs: IntoIterator<Item = Result<Complex<E::Real>, ExpressionError>>,
    {
        let TargetCoordinates {
            coordinates,
            norm: target_norm,
        } = self.solve_target(target, overlaps)?;
        let operator = coordinates.reconstruct()?;
        let projection_norm = norm(
            &operator,
            &self.family.context,
            E::Real::zero(),
            &self.options,
        )?;
        let residual = E::sum_in(
            vec![target.clone(), operator.scaled_real(-E::Real::one())],
            &self.family.context,
        )?;
        let sum_norm = target_norm + projection_norm;
        let residual_norm = norm(
            &residual,
            &self.family.context,
            sum_norm * sum_norm,
            &self.options,
        )?;
        let check = self.options.residual.check(residual_norm, target_norm)?;
        Ok(Projection {
            coordinates,
            target: target.clone(),
            operator,
            residual,
            check,
        })
    }
}
