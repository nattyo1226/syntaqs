//! Gram evaluation and rank classification shared by diagnostics, solves and transforms.
use super::*;
use super::{projection::GramMatrix, validation::hermiticity};

#[cfg(test)]
std::thread_local! {
    static SPECTRA: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
    pub(super) static LU_CALLS: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
}

pub(crate) struct GramSpectrum<R> {
    pub real: Array2<R>,
    pub vectors: Array2<R>,
    pub independence: IndependenceReport<R>,
}

impl<R: Float + ndarray_linalg::Scalar<Real = R> + ndarray_linalg::Lapack> GramSpectrum<R>
where
    NumericalOptions<R>: Default,
{
    fn analyze(real: Array2<R>, options: &NumericalOptions<R>) -> Result<Self, NumericalError> {
        #[cfg(test)]
        SPECTRA.set(SPECTRA.get() + 1);
        let spectrum = symmetric_eigen(&real, options)?;
        let dimension = real.nrows();
        let relative_cutoff = options.gram_cutoff(dimension)?;
        let maximum = spectrum.values.iter().copied().fold(R::zero(), Float::max);
        let threshold = relative_cutoff * maximum;
        finite([threshold])?;
        if spectrum.values.iter().any(|&v| v < -threshold) {
            return Err(NumericalError::IndefiniteGram);
        }
        let rank = spectrum.values.iter().filter(|&&v| v > threshold).count();
        Ok(Self {
            real,
            vectors: spectrum.vectors,
            independence: IndependenceReport {
                dimension,
                rank,
                eigenvalues: spectrum.values,
                relative_cutoff,
                threshold,
            },
        })
    }
}

impl<E: FamilyExpression> OperatorFamily<E>
where
    NumericalOptions<E::Real>: Default,
{
    /// Checks candidate Hermiticity and independence; use `closure` separately.
    /// Dependent and non-Hermitian candidates return failed diagnostics, not errors.
    pub fn validate(
        &self,
        options: &NumericalOptions<E::Real>,
    ) -> Result<FamilyValidation<'_, E>, LieError<E::Real>> {
        self.gram(options)?.validate()
    }

    /// Evaluates the fixed normalized-HS Gram matrix without demanding validity.
    pub fn gram(
        &self,
        options: &NumericalOptions<E::Real>,
    ) -> Result<GramMatrix<'_, E>, LieError<E::Real>> {
        options.validate()?;
        let n = self.len();
        let mut values = Array2::zeros((n, n));
        // Evaluate both triangles independently so asymmetry remains observable.
        let mut overlaps = E::prepare_hs_against(&self.operators, &self.context)?;
        for (j, target) in self.operators.iter().enumerate() {
            for (i, value) in overlaps(target)?.into_iter().enumerate() {
                finite([value.re, value.im])?;
                values[(i, j)] = value;
            }
        }
        let norms = (0..n)
            .map(|i| {
                let value = values[(i, i)];
                squared_norm(value, value.re.hypot(value.im), options).map(Float::sqrt)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(GramMatrix {
            family: self,
            values,
            norms: Array1::from_vec(norms),
            options: *options,
        })
    }
}

impl<'a, E: FamilyExpression> GramMatrix<'a, E>
where
    NumericalOptions<E::Real>: Default,
{
    fn spectrum(&self) -> Result<GramSpectrum<E::Real>, LieError<E::Real>> {
        Ok(GramSpectrum::analyze(
            self.values.mapv(|v| v.re),
            &self.options,
        )?)
    }

    /// Diagnoses independence over the reals, including non-Hermitian candidates.
    pub fn independence(&self) -> Result<IndependenceReport<E::Real>, LieError<E::Real>> {
        Ok(self.spectrum()?.independence)
    }

    fn hermiticity(&self) -> Result<Vec<ToleranceCheck<E::Real>>, LieError<E::Real>> {
        self.family
            .iter()
            .zip(&self.norms)
            .map(|(op, &norm)| hermiticity(op, self.family.context(), norm, &self.options))
            .collect()
    }

    /// Reuses this matrix for Hermiticity and independence diagnostics.
    pub fn validate(&self) -> Result<FamilyValidation<'a, E>, LieError<E::Real>> {
        Ok(FamilyValidation {
            family: self.family,
            hermiticity: self.hermiticity()?,
            independence: self.independence()?,
            options: self.options,
        })
    }

    pub(crate) fn checked_spectrum(&self) -> Result<GramSpectrum<E::Real>, LieError<E::Real>> {
        // Preserve the failure order of projection, even for a singular input.
        validation::require_hermitian(&self.hermiticity()?)?;
        for ((i, j), &value) in self.values.indexed_iter() {
            real_coordinate(value, self.norms[i] * self.norms[j], &self.options)?;
        }
        let analysis = self.spectrum()?;
        analysis.independence.require_independent()?;
        Ok(analysis)
    }
}

#[cfg(test)]
mod tests;
