//! Keep sampling deterministic and perturb only the reconstruction step.
use super::*;
use num_complex::Complex;
use syntaqs_spin_half::{SpinHalf, operator::SpinHalfOperator as Op};

macro_rules! retry_test {
    ($name:ident,$real:ty) => {
        #[test]
        fn $name() {
            type R = $real;
            type Spin = SpinHalf<Complex<R>>;
            let family =
                OperatorFamily::new([Op::Sx, Op::Sy, Op::Sz].map(|p| Spin::operator(p).scaled(2.)))
                    .unwrap();
            let options = NumericalOptions::<R>::default();
            let adjoint = family.structure_constants(&options).unwrap().adjoint();
            let search = IdealSearch {
                ambient: adjoint.matrices(),
                center: &Array2::zeros((3, 0)),
                semisimple: &Array2::eye(3),
                basis: &[Array2::eye(3)],
                options: &options,
            };
            let settings = DecompositionOptions {
                seed: 23,
                max_attempts: 3,
            };
            let mut attempts = Vec::new();
            let mut calls = 0;
            let accepted = search
                .run(
                    &settings,
                    &mut attempts,
                    |n, _| Array2::eye(n),
                    |axes| {
                        calls += 1;
                        component(
                            &family,
                            if calls == 1 { axes * 2. } else { axes.clone() },
                            &options,
                        )
                    },
                )
                .unwrap();
            assert_eq!(calls, 2);
            assert_eq!(attempts.len(), 2);
            assert!(attempts[0].validation.as_ref().unwrap().passed());
            assert!(
                matches!(
                    attempts[0].failure,
                    Some(DecompositionFailure::ConstraintResidual {
                        operation: "reconstructed component orthonormality",
                        index: 0,
                        check,
                    }) if !check.passed()
                )
            );
            assert!(attempts[1].failure.is_none());
            assert_eq!(accepted.ideals.len(), 1);
            assert!(
                accepted.ideals[0]
                    .family()
                    .orthonormality(&options)
                    .unwrap()
                    .passed()
            );

            for weight in [0., 2.] {
                let error = search
                    .run(
                        &settings,
                        &mut Vec::new(),
                        |n, _| Array2::eye(n),
                        |axes| component(&family, axes * weight, &options),
                    )
                    .err()
                    .unwrap();
                let LieError::DecompositionExhausted { seed, attempts } = error else {
                    panic!("expected exhaustion")
                };
                assert_eq!(seed, 23);
                assert_eq!(attempts.len(), 3);
                for attempt in attempts {
                    assert!(attempt.validation.unwrap().passed());
                    if weight == 0. {
                        assert_eq!(attempt.failure, Some(DecompositionFailure::Validation));
                    } else {
                        assert!(matches!(
                            attempt.failure,
                            Some(DecompositionFailure::ConstraintResidual { .. })
                        ));
                    }
                }
            }
            let failure = search
                .run(
                    &settings,
                    &mut Vec::new(),
                    |n, _| Array2::eye(n),
                    |axes| {
                        let mut ideal = component(&family, axes.clone(), &options)?;
                        ideal.family = OperatorFamily::new(
                            ideal.family.iter().map(|a| a.scaled(Complex::new(0., 1.))),
                        )?;
                        Ok(ideal)
                    },
                )
                .err()
                .unwrap();
            let LieError::DecompositionExhausted { attempts, .. } = failure else {
                panic!("expected exhaustion")
            };
            assert_eq!(attempts.len(), settings.max_attempts);
            assert!(attempts.iter().all(|a| matches!(
                a.failure,
                Some(DecompositionFailure::ConstraintResidual {
                    operation: "reconstructed component Hermiticity",
                    ..
                })
            )));
            let mut calls = 0;
            let error = search
                .run(
                    &settings,
                    &mut Vec::new(),
                    |n, _| Array2::eye(n),
                    |axes| {
                        calls += 1;
                        component(&family, axes * R::NAN, &options)
                    },
                )
                .err()
                .unwrap();
            assert!(matches!(
                error,
                LieError::Numerical(NumericalError::NonFinite(_))
            ));
            assert_eq!(calls, 1);
        }
    };
}
retry_test!(reconstruction_retries_f32, f32);
retry_test!(reconstruction_retries_f64, f64);
