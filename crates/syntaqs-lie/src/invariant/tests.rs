use super::*;
use ndarray::array;
use num_complex::Complex;
use syntaqs_core::expression::local::LocalOperator;
use syntaqs_spin_half::operator::SpinHalfOperator as SpinOp;

macro_rules! precision_tests {
    ($module:ident,$real:ty) => {
        mod $module {
            use super::*;
            type R = $real;
            type Op = LocalOperator<SpinOp, Complex<R>>;
            fn check_matrix(a: &Array2<R>, b: &Array2<R>) {
                assert_eq!(a.dim(), b.dim());
                for (&x, &y) in a.iter().zip(b) {
                    assert!(
                        (x - y).abs() <= NumericalOptions::<R>::default().residual.absolute * 10.,
                        "{x} != {y}"
                    );
                }
            }

            #[test]
            fn zero_adjoint_matches_dense_nullspace_in_row_major_order() {
                let options = NumericalOptions::<R>::default();
                let family = OperatorFamily::new([Op::identity(), Op::primitive(SpinOp::Sz)]).unwrap();
                let adjoint = family.structure_constants(&options).unwrap().adjoint();
                let actual = adjoint.commutant().unwrap();
                let dense = commutant_constraints(adjoint.matrices(), 2).unwrap();
                let analysis = rank_nullspace(&dense, &options).unwrap();
                let d = actual.diagnostics();
                assert_eq!((d.rows, d.columns), dense.dim());
                assert_eq!(d.rank, analysis.rank);
                assert_eq!(d.singular_values, analysis.singular_values);
                assert_eq!(d.relative_cutoff, analysis.relative_cutoff);
                assert_eq!(d.threshold, analysis.threshold);
                assert_eq!(d.residuals, constraint_checks(&dense, &analysis.nullspace, &options, "dense").unwrap());
                assert_eq!(actual.dimension(), analysis.nullspace.ncols());
                for (j, matrix) in actual.matrices().iter().enumerate() {
                    assert!(matrix.iter().eq(analysis.nullspace.column(j).iter()));
                }
            }

            #[test]
            fn zero_constraints_keep_per_column_residual_diagnostics() {
                let mut options = NumericalOptions::<R>::default();
                options.residual.absolute = 0.25;
                options.residual.relative = 0.5;
                let expected = options.residual.check(0., 0.).unwrap();
                for (rows, columns) in [(2, 3), (0, 3), (3, 0), (0, 0)] {
                    let constraints = Array2::<R>::zeros((rows, columns));
                    let analysis = rank_nullspace(&constraints, &options).unwrap();
                    let report =
                        diagnostics(&constraints, &analysis, &options, "test constraints").unwrap();
                    assert_eq!((report.rows, report.columns), (rows, columns));
                    assert_eq!(report.rank, 0);
                    assert_eq!(report.residuals, vec![expected; columns]);
                }
            }

            #[test]
            fn nonzero_constraints_with_rank_zero_still_check_residuals() {
                let options = NumericalOptions::<R> {
                    rank_relative: Some(1.),
                    ..NumericalOptions::default()
                };
                for value in [2., 4. * options.residual.absolute] {
                    let constraints = array![[value, 0.], [0., 0.]];
                    let analysis = rank_nullspace(&constraints, &options).unwrap();
                    assert_eq!(analysis.rank, 0);
                    assert!(matches!(
                        diagnostics(&constraints, &analysis, &options, "test constraints"),
                        Err(LieError::ConstraintResidual { check, .. }) if check.measured > 0.
                    ));
                }
            }

            #[test]
            fn direct_symmetric_constraints_match_full_projection() {
                let large = 1. / R::EPSILON;
                let weight = 1. / (2. as R).sqrt();
                for (n, matrices) in [
                    (0, Vec::new()),
                    (1, vec![array![[3.]]]),
                    (
                        3,
                        vec![
                            array![
                                [large, -0., 3.],
                                [-5., -large, 0.5],
                                [0., R::MIN_POSITIVE, large / 2.]
                            ],
                            array![[0., -0.125, 4.], [2., 3., 0.], [-1.5, 7., -2.]],
                        ],
                    ),
                ] {
                    let pairs: Vec<_> =
                        (0..n).flat_map(|a| (a..n).map(move |b| (a, b))).collect();
                    let full = commutant_constraints(&matrices, n).unwrap();
                    let expected = Array2::from_shape_fn((full.nrows(), pairs.len()), |(row, col)| {
                        let (a, b) = pairs[col];
                        let value = full[(row, a * n + b)];
                        if a == b {
                            value
                        } else {
                            (value + full[(row, b * n + a)]) * weight
                        }
                    });
                    let actual = symmetric_commutant_constraints(&matrices, n, &pairs, weight);
                    assert_eq!(actual.mapv(R::to_bits), expected.mapv(R::to_bits));
                }
            }

            #[test]
            fn orthonormal_adjoint_coordinates_match_independent_transformation() {
                let original = OperatorFamily::new([
                    Op::primitive(SpinOp::Sx).scaled(2.),
                    Op::primitive(SpinOp::Sy).scaled(2.),
                    Op::primitive(SpinOp::Sz).scaled(2.),
                    Op::identity(),
                ])
                .unwrap();
                let u = array![
                    [2., 1., 0., 1.],
                    [0., 1., 1., 0.],
                    [1., 0., 2., 0.],
                    [0., 1., 0., 2.]
                ];
                let transformed = original.transform(u.view()).unwrap();
                let settings = NumericalOptions::<R>::default();
                let adj = transformed
                    .family()
                    .structure_constants(&settings)
                    .unwrap()
                    .adjoint();
                let internal = orthonormal_coordinates(&adj).unwrap();
                check_matrix(&internal.inverse.dot(&internal.forward), &Array2::eye(4));
                check_matrix(&internal.forward.dot(&internal.inverse), &Array2::eye(4));
                let physical = u.dot(&internal.forward);
                check_matrix(&physical.t().dot(&physical), &Array2::eye(4));
                let expected = original.transform(physical.view()).unwrap();
                let expected = expected
                    .family()
                    .structure_constants(&settings)
                    .unwrap()
                    .adjoint();
                for (a, b) in internal.adjoints.iter().zip(expected.matrices()) {
                    check_matrix(a, b);
                    check_matrix(&(a + &a.t()), &Array2::zeros((4, 4)));
                }
                let symmetric = symmetric_commutant(&internal.adjoints, 4, &settings).unwrap();
                assert_eq!(symmetric.matrices.len(), 2);
                assert_eq!(symmetric.diagnostics.columns, 10);
                for c in &symmetric.matrices {
                    check_matrix(c, &c.t().to_owned());
                    for a in &internal.adjoints {
                        check_matrix(&c.dot(a), &a.dot(c));
                    }
                }
            }
            #[test]
            fn symmetric_commutant_is_distinct_from_full_real_commutant() {
                let settings = NumericalOptions::<R>::default();
                let zero = vec![Array2::<R>::zeros((3, 3)); 3];
                let symmetric = symmetric_commutant(&zero, 3, &settings).unwrap();
                assert_eq!(symmetric.matrices.len(), 6); // Full real space has dimension nine.
                assert_eq!(symmetric.diagnostics.rank, 0);
                for (i, a) in symmetric.matrices.iter().enumerate() {
                    check_matrix(a, &a.t().to_owned());
                    for (j, b) in symmetric.matrices.iter().enumerate() {
                        let hs: R = a.iter().zip(b).map(|(&x, &y)| x * y).sum();
                        assert!(
                            (hs - if i == j { 1. } else { 0. }).abs() < settings.residual.absolute
                        );
                    }
                }
                let ad_x = array![
                    [0., 0., 0., 0., 0.],
                    [0., 0., -2., 0., 0.],
                    [0., 2., 0., 0., 0.],
                    [0., 0., 0., 0., 0.],
                    [0., 0., 0., 0., 0.]
                ];
                let ad_y = array![
                    [0., 0., 2., 0., 0.],
                    [0., 0., 0., 0., 0.],
                    [-2., 0., 0., 0., 0.],
                    [0., 0., 0., 0., 0.],
                    [0., 0., 0., 0., 0.]
                ];
                let ad_z = array![
                    [0., -2., 0., 0., 0.],
                    [2., 0., 0., 0., 0.],
                    [0., 0., 0., 0., 0.],
                    [0., 0., 0., 0., 0.],
                    [0., 0., 0., 0., 0.]
                ];
                let matrices = vec![
                    ad_x,
                    ad_y,
                    ad_z,
                    Array2::zeros((5, 5)),
                    Array2::zeros((5, 5)),
                ];
                let symmetric = symmetric_commutant(&matrices, 5, &settings).unwrap();
                assert_eq!(symmetric.matrices.len(), 4); // Scalar on su(2), symmetric 2x2 on the center.
                assert_eq!(
                    rank_nullspace(&commutant_constraints(&matrices, 5).unwrap(), &settings)
                        .unwrap()
                        .nullspace
                        .ncols(),
                    5
                );
            }
        }
    };
}
precision_tests!(single, f32);
precision_tests!(double, f64);

#[test]
fn split_checks_cross_overlaps_even_for_individually_orthonormal_families() {
    let settings = NumericalOptions::<f64>::default();
    let z = LocalOperator::<SpinOp, Complex<f64>>::primitive(SpinOp::Sz).scaled(2.);
    let part = OperatorFamily::new([z]).unwrap();
    assert!(part.orthonormality(&settings).unwrap().passed());
    assert!(matches!(check_split(Some(&part),Some(&part),&settings),
        Err(LieError::ConstraintResidual{operation:"joint center and complement orthonormality", check,..}) if !check.passed()));
}

#[test]
fn commutant_dimensions_are_checked_before_allocation() {
    assert!(commutant_shape(1, usize::MAX).is_err());
    assert!(commutant_shape(usize::MAX, 2).is_err());
    assert!(commutant_constraints::<f64>(&[array![[1.]]], 1 << (usize::BITS / 4)).is_err());
}
