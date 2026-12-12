//! Real changes of family coordinates and normalized-HS orthogonalization.

use ndarray::{Array2, ArrayView2};
use num_traits::{Float, One, Zero};

use crate::{
    FamilyExpression, FamilyValidation, LieError, NumericalError, NumericalOptions, OperatorFamily,
    ToleranceCheck,
    family::{gram::GramSpectrum, projection::GramMatrix},
    numerical::kernels::finite,
};

/// A new family and its retained coordinates in an immutable originating family.
pub struct FamilyTransform<'a, E: FamilyExpression> {
    source: &'a OperatorFamily<E>,
    family: OperatorFamily<E>,
    matrix: Array2<E::Real>,
    options: Option<NumericalOptions<E::Real>>,
}

impl<'a, E: FamilyExpression> FamilyTransform<'a, E> {
    /// Original family and context defining the rows of the transformation.
    pub fn source(&self) -> &'a OperatorFamily<E> {
        self.source
    }
    /// New family, retaining the original common context.
    pub fn family(&self) -> &OperatorFamily<E> {
        &self.family
    }
    /// Columns define `B'_j=sum_i B_i U[i,j]`; shape is `(old_len,new_len)`.
    pub fn matrix(&self) -> &Array2<E::Real> {
        &self.matrix
    }
    /// Settings used for orthogonalization; absent for explicit transforms/selections.
    pub fn options(&self) -> Option<&NumericalOptions<E::Real>> {
        self.options.as_ref()
    }
}

/// Hermiticity, independence, and the normalized-HS Gram defect from identity.
pub struct OrthonormalityReport<'a, E: FamilyExpression> {
    validation: FamilyValidation<'a, E>,
    check: ToleranceCheck<E::Real>,
}

impl<'a, E: FamilyExpression> OrthonormalityReport<'a, E> {
    /// Exact originating family.
    pub fn family(&self) -> &'a OperatorFamily<E> {
        self.validation.family()
    }
    /// Hermiticity and real-independence diagnostics using the same Gram matrix.
    pub fn validation(&self) -> &FamilyValidation<'a, E> {
        &self.validation
    }
    /// Frobenius norm of complex `G-I`, checked at scale `sqrt(family.len())`.
    pub fn check(&self) -> &ToleranceCheck<E::Real> {
        &self.check
    }
    /// Settings used by all diagnostics.
    pub fn options(&self) -> &NumericalOptions<E::Real> {
        self.validation.options()
    }
    /// Whether validation and the Gram identity check both pass.
    pub fn passed(&self) -> bool {
        self.validation.passed() && self.check.passed()
    }
}

impl<E: FamilyExpression> OperatorFamily<E> {
    /// Constructs a real transformed family, with new operators in matrix columns.
    ///
    /// Rectangular and singular transformations are allowed: this is candidate
    /// construction, not validation. The number of columns must be positive.
    pub fn transform(
        &self,
        matrix: ArrayView2<'_, E::Real>,
    ) -> Result<FamilyTransform<'_, E>, LieError<E::Real>> {
        if matrix.nrows() != self.len() {
            return Err(
                NumericalError::Shape("transformation rows must match family length").into(),
            );
        }
        if matrix.ncols() == 0 {
            return Err(LieError::EmptyFamily);
        }
        finite(matrix.iter().copied())?;
        let operators = matrix
            .columns()
            .into_iter()
            .map(|column| self.reconstruct(column))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(FamilyTransform {
            source: self,
            family: Self::new_in(operators, self.context())?,
            matrix: matrix.to_owned(),
            options: None,
        })
    }

    /// Selects elements in the requested order and retains their selection matrix.
    /// Repeated indices are allowed; an empty selection is an error.
    pub fn select(&self, indices: &[usize]) -> Result<FamilyTransform<'_, E>, LieError<E::Real>> {
        if indices.is_empty() {
            return Err(LieError::EmptyFamily);
        }
        if indices.iter().any(|&i| i >= self.len()) {
            return Err(NumericalError::Shape("selection index outside family").into());
        }
        let mut matrix = Array2::zeros((self.len(), indices.len()));
        for (j, &i) in indices.iter().enumerate() {
            matrix[(i, j)] = E::Real::one();
        }
        // Each original handle has already passed the same context checks.
        let family = Self {
            operators: indices.iter().map(|&i| self.operators[i].clone()).collect(),
            context: self.context.clone(),
        };
        Ok(FamilyTransform {
            source: self,
            family,
            matrix,
            options: None,
        })
    }
}

impl<E: FamilyExpression> OperatorFamily<E>
where
    NumericalOptions<E::Real>: Default,
{
    /// Diagnoses Hermitian normalized-HS orthonormality without requiring closure.
    pub fn orthonormality(
        &self,
        options: &NumericalOptions<E::Real>,
    ) -> Result<OrthonormalityReport<'_, E>, LieError<E::Real>> {
        self.gram(options)?.orthonormality()
    }

    pub(crate) fn require_basis(
        &self,
        options: &NumericalOptions<E::Real>,
        normalize: bool,
        operation: &'static str,
        index: usize,
    ) -> Result<ToleranceCheck<E::Real>, LieError<E::Real>> {
        let gram = self.gram(options)?;
        let check = if normalize {
            let report = gram.orthonormality()?;
            report.validation.require_valid()?;
            report.check
        } else {
            gram.validate()?.require_valid()?;
            gram.orthogonality_check()?
        };
        if !check.passed() {
            return Err(LieError::ConstraintResidual {
                operation,
                index,
                check,
            });
        }
        Ok(check)
    }

    fn orthogonal_transform(
        &self,
        options: &NumericalOptions<E::Real>,
        normalize: bool,
    ) -> Result<FamilyTransform<'_, E>, LieError<E::Real>> {
        let (matrix, _) = self
            .gram(options)?
            .checked_spectrum()?
            .into_transform(normalize);
        let mut result = self.transform(matrix.view())?;
        result.family.require_basis(
            options,
            normalize,
            if normalize {
                "transformed family orthonormality"
            } else {
                "transformed family orthogonality"
            },
            0,
        )?;
        result.options = Some(*options);
        Ok(result)
    }

    /// Produces an HS-orthogonal family via Gram eigenvectors, retaining `U`.
    /// Requires independent Hermitian inputs. Vectors are not normalized.
    /// Checks the norm-scaled off-diagonal Gram defect on the output.
    pub fn orthogonalize(
        &self,
        options: &NumericalOptions<E::Real>,
    ) -> Result<FamilyTransform<'_, E>, LieError<E::Real>> {
        self.orthogonal_transform(options, false)
    }

    /// Produces an HS-orthonormal family using columns `v_j/sqrt(lambda_j)`.
    /// Requires independent Hermitian inputs; no pseudoinverse or pruning is used.
    /// The returned family must pass [`Self::orthonormality`] with the same settings.
    pub fn orthonormalize(
        &self,
        options: &NumericalOptions<E::Real>,
    ) -> Result<FamilyTransform<'_, E>, LieError<E::Real>> {
        self.orthogonal_transform(options, true)
    }
}

impl<R: Float> GramSpectrum<R> {
    // Return U and the same real Gram matrix for callers needing U^T G.
    pub(crate) fn into_transform(mut self, normalize: bool) -> (Array2<R>, Array2<R>) {
        if normalize {
            for (j, mut column) in self.vectors.columns_mut().into_iter().enumerate() {
                let divisor = self.independence.eigenvalues[j].sqrt();
                column.mapv_inplace(|x| x / divisor);
            }
        }
        (self.vectors, self.real)
    }
}

impl<'a, E: FamilyExpression> GramMatrix<'a, E>
where
    NumericalOptions<E::Real>: Default,
{
    fn orthonormality(&self) -> Result<OrthonormalityReport<'a, E>, LieError<E::Real>> {
        let mut defect = E::Real::zero();
        let mut scale = E::Real::zero();
        for ((i, j), value) in self.values.indexed_iter() {
            let diagonal = if i == j {
                E::Real::one()
            } else {
                E::Real::zero()
            };
            defect = defect.hypot(value.re - diagonal).hypot(value.im);
            scale = scale.hypot(diagonal);
        }
        Ok(OrthonormalityReport {
            validation: self.validate()?,
            check: self.options.residual.check(defect, scale)?,
        })
    }

    // Check angles so a short vector cannot hide a large relative overlap.
    fn orthogonality_check(&self) -> Result<ToleranceCheck<E::Real>, LieError<E::Real>> {
        let mut defect = E::Real::zero();
        let mut scale = E::Real::zero();
        for ((i, j), value) in self.values.indexed_iter() {
            if i == j {
                scale = scale.hypot(E::Real::one());
                continue;
            }
            // Divide by the smaller norm first to avoid rounding the product
            // of two small norms to zero.
            let a = self.norms[i];
            let b = self.norms[j];
            let overlap = value.re.hypot(value.im) / a.min(b) / a.max(b);
            defect = defect.hypot(overlap);
        }
        Ok(self.options.residual.check(defect, scale)?)
    }
}
