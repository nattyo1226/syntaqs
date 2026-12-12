//! Validation reports for an operator family.

use super::*;

/// Effective real-linear independence diagnosis from Gram eigenvalues.
#[derive(Debug, Clone)]
pub struct IndependenceReport<R> {
    /// Eigenvalues of `Re(G)`, in ascending order.
    pub eigenvalues: Array1<R>,
    /// Number strictly above the effective cutoff.
    pub rank: usize,
    /// Number of input operators.
    pub dimension: usize,
    /// Effective relative Gram-eigenvalue cutoff.
    pub relative_cutoff: R,
    /// Absolute cutoff, `relative_cutoff * max(eigenvalues)`.
    pub threshold: R,
}

impl<R> IndependenceReport<R> {
    pub(crate) fn require_independent(&self) -> Result<(), NumericalError> {
        if self.is_independent() {
            Ok(())
        } else {
            Err(NumericalError::SingularBasis {
                rank: self.rank,
                dimension: self.dimension,
            })
        }
    }
    /// Whether every family direction is independent under the Gram cutoff.
    pub fn is_independent(&self) -> bool {
        self.rank == self.dimension
    }
}

/// Per-element Hermiticity and real-linear independence, without a closure claim.
pub struct FamilyValidation<'a, E: FamilyExpression> {
    pub(super) family: &'a OperatorFamily<E>,
    pub(super) hermiticity: Vec<ToleranceCheck<E::Real>>,
    pub(super) independence: IndependenceReport<E::Real>,
    pub(super) options: NumericalOptions<E::Real>,
}

impl<'a, E: FamilyExpression> FamilyValidation<'a, E> {
    /// The exact originating family.
    pub fn family(&self) -> &'a OperatorFamily<E> {
        self.family
    }
    /// Checks of `||B_i-B_i†||_HS` against scale `||B_i||_HS`, in input order.
    pub fn hermiticity(&self) -> &[ToleranceCheck<E::Real>] {
        &self.hermiticity
    }
    /// Real-linear independence, also meaningful for non-Hermitian candidates.
    pub fn independence(&self) -> &IndependenceReport<E::Real> {
        &self.independence
    }
    /// Settings used by this report.
    pub fn options(&self) -> &NumericalOptions<E::Real> {
        &self.options
    }
    /// Whether both Hermiticity and independence checks pass; closure is untested.
    pub fn passed(&self) -> bool {
        self.hermiticity.iter().all(ToleranceCheck::passed) && self.independence.is_independent()
    }
}

pub(super) fn require_hermitian<R: Float>(checks: &[ToleranceCheck<R>]) -> Result<(), LieError<R>> {
    for (index, &check) in checks.iter().enumerate() {
        if !check.passed() {
            return Err(LieError::NonHermitianElement { index, check });
        }
    }
    Ok(())
}

impl<E: FamilyExpression> FamilyValidation<'_, E> {
    pub(crate) fn require_valid(&self) -> Result<(), LieError<E::Real>> {
        require_hermitian(&self.hermiticity)?;
        Ok(self.independence.require_independent()?)
    }
}

pub(super) fn norm<E: FamilyExpression>(
    operator: &E,
    context: &E::Context,
    scale_squared: E::Real,
    options: &NumericalOptions<E::Real>,
) -> Result<E::Real, LieError<E::Real>>
where
    NumericalOptions<E::Real>: Default,
{
    let value = operator.hs_in(operator, context)?;
    finite([value.re, value.im, scale_squared])?;
    let scale = scale_squared.max(value.re.hypot(value.im));
    Ok(squared_norm(value, scale, options)?.sqrt())
}

pub(super) fn hermiticity<E: FamilyExpression>(
    operator: &E,
    context: &E::Context,
    operator_norm: E::Real,
    options: &NumericalOptions<E::Real>,
) -> Result<ToleranceCheck<E::Real>, LieError<E::Real>>
where
    NumericalOptions<E::Real>: Default,
{
    let difference = E::sum_in(
        vec![
            operator.clone(),
            operator.adjoint_expression().scaled_real(-E::Real::one()),
        ],
        context,
    )?;
    let sum_norm = operator_norm + operator_norm;
    let defect = norm(&difference, context, sum_norm * sum_norm, options)?;
    Ok(options.hermiticity.check(defect, operator_norm)?)
}
