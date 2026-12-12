//! Spectral sampling and reconstruction for decomposition.

use super::validation::{restricted_adjoints, validate_candidate};
use super::*;

pub(super) fn component<'a, E: FamilyExpression>(
    source: &'a OperatorFamily<E>,
    coordinates: Array2<E::Real>,
    options: &NumericalOptions<E::Real>,
) -> Result<LieComponent<'a, E>, LieError<E::Real>> {
    finite(coordinates.iter().copied())?;
    let operators = coordinates
        .columns()
        .into_iter()
        .map(|v| Ok(source.reconstruct(v)?.collected_in(source.context())?))
        .collect::<Result<Vec<_>, LieError<E::Real>>>()?;
    Ok(LieComponent {
        source,
        family: OperatorFamily::new_in(operators, source.context())?,
        coordinates,
        options: *options,
    })
}

// SplitMix64 supplies a small deterministic sampling stream without introducing
// another production dependency. It is not a cryptographic generator.
pub(super) struct Sampler(pub(super) u64);
impl Sampler {
    pub(super) fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^= value >> 31;
        ((value >> 11) as f64) * (2.0 / 9007199254740992.0) - 1.0
    }
    pub(super) fn sample<R: Float + Scalar<Real = R> + Lapack>(
        &mut self,
        n: usize,
        basis: &[Array2<R>],
    ) -> Array2<R> {
        let mut result = Array2::zeros((n, n));
        for matrix in basis {
            // Conversion to either supported precision is finite.
            let coefficient = R::from_f64(self.next()).expect("finite f32/f64 sample");
            result = result + matrix.mapv(|x| x * coefficient);
        }
        result
    }
}

pub(super) fn groups<R: Float>(eigenvalues: &Array1<R>, threshold: R) -> Vec<Range<usize>> {
    if eigenvalues.is_empty() {
        return Vec::new();
    }
    let mut start = 0;
    let mut groups = Vec::new();
    for i in 1..eigenvalues.len() {
        if eigenvalues[i] - eigenvalues[i - 1] > threshold {
            groups.push(start..i);
            start = i;
        }
    }
    groups.push(start..eigenvalues.len());
    groups
}

pub(super) fn decompose_with_sampler<'a, E, F>(
    adjoint: &AdjointRepresentation<'a, E>,
    settings: &DecompositionOptions,
    sample: F,
) -> Result<LieDecomposition<'a, E>, LieError<E::Real>>
where
    E: FamilyExpression,
    NumericalOptions<E::Real>: Default,
    F: FnMut(usize, &[Array2<E::Real>]) -> Array2<E::Real>,
{
    settings.validate()?;
    let options = adjoint.options();
    options.validate()?;
    let split = adjoint.center_analysis()?;
    let ambient = &split.orthonormal.adjoints;
    let semisimple = &split.complement_axes;
    let dimension = semisimple.ncols();
    let mut attempts = Vec::new();
    // Neither the center nor its reconstruction changes with the sample.
    let center = if split.center_axes.ncols() == 0 {
        None
    } else {
        let part = component(adjoint.family(), split.center_coordinates, options)?;
        part.family
            .require_basis(options, true, "reconstructed center orthonormality", 0)?;
        Some(part)
    };
    let mut commutant_diagnostics = None;
    let ValidatedCandidate {
        ideals: simple_ideals,
        validation,
    } = if dimension == 0 {
        let validation = validate_candidate(ambient, &split.center_axes, &[], options)?;
        for (operation, check) in [
            (
                "abelian decomposition orthonormality",
                validation.orthonormality,
            ),
            ("abelian decomposition span", validation.span),
            ("abelian decomposition centrality", validation.centrality),
        ] {
            if !check.passed() {
                return Err(LieError::ConstraintResidual {
                    operation,
                    index: 0,
                    check,
                });
            }
        }
        ValidatedCandidate {
            ideals: Vec::new(),
            validation,
        }
    } else {
        let restricted = restricted_adjoints(ambient, semisimple)?;
        let commutant = symmetric_commutant(&restricted, dimension, options)?;
        commutant_diagnostics = Some(commutant.diagnostics);
        let search = IdealSearch {
            ambient,
            center: &split.center_axes,
            semisimple,
            basis: &commutant.matrices,
            options,
        };
        search.run(settings, &mut attempts, sample, |axes| {
            component(
                adjoint.family(),
                split.orthonormal.forward.dot(axes),
                options,
            )
        })?
    };
    let diagnostics = DecompositionDiagnostics {
        center: split.diagnostics,
        semisimple_commutant: commutant_diagnostics,
        attempts,
        validation,
    };
    Ok(LieDecomposition {
        family: adjoint.family(),
        center,
        simple_ideals,
        diagnostics,
        options: *options,
        decomposition_options: *settings,
    })
}

struct ValidatedCandidate<'a, E: FamilyExpression> {
    ideals: Vec<LieComponent<'a, E>>,
    validation: DecompositionValidation<E::Real>,
}

enum AttemptOutcome<'a, E: FamilyExpression> {
    Accepted(ValidatedCandidate<'a, E>),
    Rejected(DecompositionFailure<E::Real>),
}

struct IdealSearch<'a, R> {
    ambient: &'a [Array2<R>],
    center: &'a Array2<R>,
    semisimple: &'a Array2<R>,
    basis: &'a [Array2<R>],
    options: &'a NumericalOptions<R>,
}

impl<R: Float + Scalar<Real = R> + Lapack> IdealSearch<'_, R>
where
    NumericalOptions<R>: Default,
{
    fn run<'a, E: FamilyExpression<Real = R>>(
        &self,
        settings: &DecompositionOptions,
        attempts: &mut Vec<DecompositionAttempt<R>>,
        mut sample: impl FnMut(usize, &[Array2<R>]) -> Array2<R>,
        mut reconstruct: impl FnMut(&Array2<R>) -> Result<LieComponent<'a, E>, LieError<R>>,
    ) -> Result<ValidatedCandidate<'a, E>, LieError<R>> {
        let dimension = self.semisimple.ncols();
        let relative_gap = self.options.eigenvalue_cutoff(dimension)?;
        for _ in 0..settings.max_attempts {
            let spectrum = symmetric_eigen(&sample(dimension, self.basis), self.options)?;
            let largest = spectrum
                .values
                .iter()
                .copied()
                .fold(R::zero(), |m, x| m.max(Float::abs(x)));
            let gap_threshold = relative_gap * largest;
            finite([gap_threshold])?;
            let mut attempt = DecompositionAttempt {
                groups: groups(&spectrum.values, gap_threshold),
                eigenvalues: spectrum.values,
                relative_gap,
                gap_threshold,
                validation: None,
                failure: None,
            };
            match self.try_candidate(&spectrum.vectors, &mut attempt, &mut reconstruct)? {
                AttemptOutcome::Accepted(result) => {
                    attempts.push(attempt);
                    return Ok(result);
                }
                AttemptOutcome::Rejected(reason) => {
                    attempt.failure = Some(reason);
                    attempts.push(attempt);
                }
            }
        }
        Err(LieError::DecompositionExhausted {
            seed: settings.seed,
            attempts: std::mem::take(attempts),
        })
    }

    fn try_candidate<'a, E: FamilyExpression<Real = R>>(
        &self,
        vectors: &Array2<R>,
        attempt: &mut DecompositionAttempt<R>,
        reconstruct: &mut impl FnMut(&Array2<R>) -> Result<LieComponent<'a, E>, LieError<R>>,
    ) -> Result<AttemptOutcome<'a, E>, LieError<R>> {
        use AttemptOutcome::{Accepted, Rejected};
        use DecompositionFailure as Failure;
        if attempt.groups.len() != self.basis.len() {
            return Ok(Rejected(Failure::ComponentCount {
                expected: self.basis.len(),
                found: attempt.groups.len(),
            }));
        }
        let axes: Vec<_> = attempt
            .groups
            .iter()
            .map(|group| {
                self.semisimple
                    .dot(&vectors.slice_axis(Axis(1), Slice::from(group.clone())))
            })
            .collect();
        let validation = match validate_candidate(self.ambient, self.center, &axes, self.options) {
            Ok(report) => report,
            Err(LieError::ConstraintResidual {
                operation,
                index,
                check,
            }) => {
                return Ok(Rejected(Failure::ConstraintResidual {
                    operation,
                    index,
                    check,
                }));
            }
            Err(error) => return Err(error),
        };
        let validation = attempt.validation.insert(validation);
        if !validation.passed() {
            return Ok(Rejected(Failure::Validation));
        }
        let mut ideals = Vec::with_capacity(axes.len());
        for (index, q) in axes.iter().enumerate() {
            let ideal = reconstruct(q)?;
            // Only candidate-dependent failures of finite reconstructed data
            // can benefit from a different sampled basis.
            match ideal.family.require_basis(
                self.options,
                true,
                "reconstructed component orthonormality",
                index,
            ) {
                Ok(_) => ideals.push(ideal),
                Err(LieError::ConstraintResidual {
                    operation,
                    index,
                    check,
                }) => {
                    return Ok(Rejected(Failure::ConstraintResidual {
                        operation,
                        index,
                        check,
                    }));
                }
                Err(LieError::NonHermitianElement { check, .. }) => {
                    return Ok(Rejected(Failure::ConstraintResidual {
                        operation: "reconstructed component Hermiticity",
                        index,
                        check,
                    }));
                }
                Err(LieError::Numerical(NumericalError::SingularBasis { .. })) => {
                    return Ok(Rejected(Failure::Validation));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(Accepted(ValidatedCandidate {
            ideals,
            validation: validation.clone(),
        }))
    }
}

#[cfg(test)]
mod tests;
