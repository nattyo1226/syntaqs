//! NUM-01: equivalent Pauli strings must retain their scale in scalar contractions.

#[cfg(feature = "lie")]
extern crate blas_provider as _;

use num_complex::Complex;
use syntaqs_core::{expression::composite::Operator, space::HilbertSpace};
#[cfg(feature = "lie")]
use syntaqs_lie::{family::OperatorFamily, numerical::options::NumericalOptions};
use syntaqs_spin_half::{SpinHalf, operator::SpinHalfOperator as Op};

macro_rules! precision_tests {
    ($module:ident, $real:ty, $first_underflow:literal) => {
        mod $module {
            use super::*;

            type R = $real;
            type C = Complex<R>;
            type Spin = SpinHalf<C>;
            type Placed = Operator<i32, Op, C>;

            fn space(n: i32) -> HilbertSpace<i32> {
                HilbertSpace::tensor_all((0..n).map(HilbertSpace::factor)).unwrap()
            }

            // X = 2 Sx. Each unscaled factor contributes 1/4 to the squared HS norm.
            fn pauli_strings(n: i32) -> [Placed; 2] {
                let h = space(n);
                let outer = Spin::operator_product_from(h.leaves().map(|f| (Op::Sx, f)))
                    .unwrap()
                    .scaled((2.0 as R).powi(n));
                let local = Spin::try_operator_product(
                    h.leaves().map(|f| Spin::operator(Op::Sx).scaled(2.).at(f)),
                )
                .unwrap();
                [outer, local].map(|op| op.bind(&h).unwrap())
            }

            #[test]
            fn pauli_overlaps_survive_intermediate_underflow() {
                // All factors and expected overlaps are exact powers of two.
                for n in [$first_underflow - 1, $first_underflow] {
                    let [outer, local] = pauli_strings(n);
                    let one = C::new(1., 0.);
                    assert_eq!(local.hs_inner_product(&local).unwrap(), one, "N={n}");
                    assert_eq!(outer.hs_inner_product(&local).unwrap(), one, "N={n}");
                    assert_eq!(local.hs_inner_product(&outer).unwrap(), one, "N={n}");
                    assert_eq!(outer.hs_inner_product(&outer).unwrap(), one, "N={n}");
                }
            }

            #[test]
            fn scaled_identity_trace_survives_intermediate_overflow() {
                // Tr(2^-N I) = 1 even when 2^N exceeds the floating-point range.
                for n in [R::MAX_EXP - 1, R::MAX_EXP] {
                    let scale = (0.5 as R).powi(n);
                    let identity = Placed::scalar(C::new(scale, 0.));
                    assert_eq!(
                        identity.trace_in(&space(n)).unwrap(),
                        C::new(1., 0.),
                        "N={n}"
                    );
                }
            }

            #[test]
            fn prepared_overlaps_keep_phases_and_outer_scales() {
                let [outer, local] = pauli_strings($first_underflow);
                let i = C::new(0., 1.);
                let phased = outer.scaled(i);
                let basis = [phased.clone(), local];
                let mut overlap =
                    Placed::prepare_hs_against_in(&basis, outer.space().unwrap()).unwrap();
                assert_eq!(overlap(&outer).unwrap(), [-i, C::new(1., 0.)]);
                assert_eq!(overlap(&phased).unwrap(), [C::new(1., 0.), i]);
                assert_eq!(overlap(&Placed::zero()).unwrap(), [C::new(0., 0.); 2]);
            }

            #[test]
            fn joined_blocks_keep_weights_until_the_final_contraction() {
                let h = space(2);
                // The XX and YY terms join two separate scaled X blocks.
                // Their combined weight 2^MAX_EXP would overflow in R.
                let factor = (2. as R).powi(R::MAX_EXP / 2);
                let left = Spin::try_operator_product(
                    h.leaves()
                        .map(|f| Spin::operator(Op::Sx).scaled(factor).at(f)),
                )
                .unwrap();
                let right = Spin::try_operator_sum(
                    [Op::Sx, Op::Sy]
                        .map(|axis| Spin::operator_product_from(h.leaves().map(|f| (axis, f)))),
                )
                .unwrap()
                .scaled(R::MIN_POSITIVE);
                // <XX, XX> = 1/16 and 2^MAX_EXP * MIN_POSITIVE = 4.
                let expected = C::new(0.25, 0.);
                assert_eq!(left.hs_inner_product_in(&right, &h).unwrap(), expected);
                assert_eq!(right.hs_inner_product_in(&left, &h).unwrap(), expected);
            }

            #[cfg(feature = "lie")]
            #[test]
            fn equivalent_pauli_strings_have_unit_gram_entries() {
                let family = OperatorFamily::new(pauli_strings($first_underflow)).unwrap();
                let gram = family.gram(&NumericalOptions::<R>::default()).unwrap();
                for (index, &entry) in gram.values().indexed_iter() {
                    assert_eq!(entry, C::new(1., 0.), "Gram{index:?}");
                }
            }

            #[cfg(feature = "lie")]
            #[test]
            fn traceless_pauli_string_is_outside_identity_span() {
                let [outer, local] = pauli_strings($first_underflow);
                let family =
                    OperatorFamily::new_in([Placed::identity()], outer.space().unwrap()).unwrap();
                let options = NumericalOptions::<R>::default();
                for target in [local, outer] {
                    let projection = family.project(&target, &options).unwrap();
                    assert_eq!(projection.coordinates().values()[0], 0.);
                    assert!(
                        !projection.in_span(),
                        "unexpected span match: {:?}",
                        projection.span_check()
                    );
                    assert_eq!(projection.residual_norm(), 1.);
                    assert_eq!(projection.span_check().scale, 1.);
                }
            }
        }
    };
}

// 4^-N first rounds to zero at 2^-150 (f32) and 2^-1076 (f64).
precision_tests!(single, f32, 75);
precision_tests!(double, f64, 538);
