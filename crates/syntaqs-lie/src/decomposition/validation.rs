//! Internal coordinate checks for one proposed center and simple-ideal split.
use super::*;

pub(super) fn restricted_adjoints<R>(
    ambient: &[Array2<R>],
    axes: &Array2<R>,
) -> Result<Vec<Array2<R>>, NumericalError>
where
    R: Float + Scalar<Real = R> + Lapack,
{
    let n = axes.nrows();
    let d = axes.ncols();
    let mut result = Vec::new();
    for j in 0..d {
        let combined = Array2::from_shape_fn((n, n), |(a, b)| {
            (0..n).fold(R::zero(), |sum, i| sum + axes[(i, j)] * ambient[i][(a, b)])
        });
        let matrix = axes.t().dot(&combined).dot(axes);
        finite(matrix.iter().copied())?;
        result.push(matrix);
    }
    Ok(result)
}

pub(super) fn validate_candidate<R>(
    ambient: &[Array2<R>],
    center: &Array2<R>,
    ideals: &[Array2<R>],
    options: &NumericalOptions<R>,
) -> Result<DecompositionValidation<R>, LieError<R>>
where
    R: Float + Scalar<Real = R> + Lapack,
    NumericalOptions<R>: Default,
{
    let n = center.nrows();
    let mut combined = Array2::zeros((n, n));
    let mut column = 0;
    for axes in std::iter::once(center).chain(ideals) {
        for vector in axes.columns() {
            combined.column_mut(column).assign(&vector);
            column += 1;
        }
    }
    let identity = Array2::eye(n);
    let identity_norm = vector_norm(identity.iter().copied());
    let orthonormality = options.residual.check(
        vector_norm((combined.t().dot(&combined) - &identity).iter().copied()),
        identity_norm,
    )?;
    let span = options.residual.check(
        vector_norm((combined.dot(&combined.t()) - &identity).iter().copied()),
        identity_norm,
    )?;
    let ambient_norm = vector_norm(ambient.iter().flat_map(|a| a.iter().copied()));
    let center_defect = vector_norm(ambient.iter().flat_map(|a| a.dot(center).into_iter()));
    let centrality = options.residual.check(
        center_defect,
        ambient_norm * vector_norm(center.iter().copied()),
    )?;
    let mut ideal_invariance = Vec::new();
    let mut cross_commutation = Vec::new();
    let mut abelianity = Vec::new();
    let mut ideal_centers = Vec::new();
    let mut simple_commutants = Vec::new();
    for axes in ideals {
        let projector = axes.dot(&axes.t());
        let defect = vector_norm(ambient.iter().flat_map(|a| {
            let action = a.dot(axes);
            (&action - projector.dot(&action)).into_iter()
        }));
        ideal_invariance.push(
            options
                .residual
                .check(defect, ambient_norm * vector_norm(axes.iter().copied()))?,
        );
        let restricted = restricted_adjoints(ambient, axes)?;
        let restricted_norm = vector_norm(restricted.iter().flat_map(|a| a.iter().copied()));
        abelianity.push(options.residual.check(restricted_norm, ambient_norm)?);
        let kernel = adjoint_kernel(&restricted, axes.ncols());
        let analysis = rank_nullspace(&kernel, options)?;
        ideal_centers.push(diagnostics(
            &kernel,
            &analysis,
            options,
            "restricted ideal center",
        )?);
        simple_commutants
            .push(symmetric_commutant(&restricted, axes.ncols(), options)?.diagnostics);
    }
    for (i, left) in ideals.iter().enumerate() {
        for right in &ideals[i + 1..] {
            let mut defect = R::zero();
            let mut scale = R::zero();
            for vector in left.columns() {
                let action = Array2::from_shape_fn((n, n), |(a, b)| {
                    (0..n).fold(R::zero(), |sum, k| sum + vector[k] * ambient[k][(a, b)])
                });
                defect = defect.hypot(vector_norm(action.dot(right).iter().copied()));
                scale = scale.hypot(
                    vector_norm(action.iter().copied()) * vector_norm(right.iter().copied()),
                );
            }
            cross_commutation.push(options.residual.check(defect, scale)?);
        }
    }
    Ok(DecompositionValidation {
        orthonormality,
        span,
        centrality,
        ideal_invariance,
        cross_commutation,
        abelianity,
        ideal_centers,
        simple_commutants,
    })
}
