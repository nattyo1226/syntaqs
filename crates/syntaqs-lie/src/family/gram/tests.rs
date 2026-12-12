use super::*;
use ndarray::array;
use syntaqs_spin_half::{SpinHalf, operator::SpinHalfOperator as Op};

#[test]
fn input_spectrum_is_shared_and_only_projection_requires_lu() {
    let family =
        OperatorFamily::new([Op::Sx, Op::Sz].map(SpinHalf::<Complex<f64>>::operator)).unwrap();
    let options = NumericalOptions::default();
    let gram = family.gram(&options).unwrap();
    SPECTRA.set(0);
    LU_CALLS.set(0);
    let _ = gram.checked_spectrum().unwrap().into_transform(true);
    assert_eq!((SPECTRA.replace(0), LU_CALLS.replace(0)), (1, 0));
    // The reconstructed output has its own, independently checked Gram.
    family.orthonormalize(&options).unwrap();
    assert_eq!((SPECTRA.replace(0), LU_CALLS.replace(0)), (2, 0));
    family.orthogonalize(&options).unwrap();
    assert_eq!((SPECTRA.replace(0), LU_CALLS.replace(0)), (2, 0));
    let factor = gram.factorize().unwrap();
    assert_eq!((SPECTRA.replace(0), LU_CALLS.replace(0)), (1, 1));
    for (i, target) in family.iter().enumerate() {
        let projection = factor.project(target).unwrap();
        assert!(projection.in_span());
        assert_eq!(projection.coordinates().values()[i], 1.);
    }
    assert_eq!((SPECTRA.get(), LU_CALLS.get()), (0, 0));
}

macro_rules! cutoff_test {
    ($name:ident,$real:ty) => {
        #[test]
        fn $name() {
            let mut options = NumericalOptions::<$real>::default();
            let small = options.residual.relative / 10.;
            let gram = array![[1., 0.], [0., small]];
            options.rank_relative = Some(0.);
            let report = GramSpectrum::analyze(gram.clone(), &options)
                .unwrap()
                .independence;
            assert!(matches!(
                report.require_independent(),
                Err(NumericalError::SingularBasis {
                    rank: 1,
                    dimension: 2
                })
            ));
            options.gram_relative = Some(small);
            let at_cutoff = GramSpectrum::analyze(gram.clone(), &options).unwrap();
            assert_eq!(at_cutoff.independence.rank, 1);
            options.gram_relative = Some(0.);
            let result = GramSpectrum::analyze(gram, &options).unwrap();
            assert_eq!(result.independence.threshold, 0.);
            assert!(result.independence.is_independent());
            assert_eq!(result.independence.eigenvalues[0], small);
            assert!(matches!(
                GramSpectrum::analyze(array![[1., 0.], [0., -1.]], &options),
                Err(NumericalError::IndefiniteGram)
            ));
        }
    };
}
cutoff_test!(gram_rank_f32, f32);
cutoff_test!(gram_rank_f64, f64);

#[test]
fn angular_defect_is_independent_of_column_length() {
    type Spin = SpinHalf<Complex<f64>>;
    let x = Spin::operator(Op::Sx);
    let z = Spin::operator(Op::Sz);
    let settings = NumericalOptions::<f64> {
        gram_relative: Some(0.),
        ..Default::default()
    };
    // The unnormalized off-diagonal entry is below the absolute tolerance.
    let bad = OperatorFamily::new([x.clone(), (&x + &z).scaled(1e-14)]).unwrap();
    assert!(matches!(bad.require_basis(&settings,false,"angles",0),
        Err(LieError::ConstraintResidual{check,..}) if check.measured>0.9));
    let good = OperatorFamily::new([x, z.scaled(1e-14)]).unwrap();
    good.require_basis(&settings, false, "angles", 0).unwrap();
    assert!(!good.orthonormality(&settings).unwrap().passed());
}
