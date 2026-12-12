//! Regression checks for local operator collection through public queries.
use num_complex::Complex64 as C;
use std::cell::Cell;
use syntaqs_core::{
    algebra::{Adjoint, HomogeneousParity, Identity, Parity, Product, Trace},
    expression::{local::LocalOperator, parts::linear_combination::LinearCombination},
    space::HilbertSpace,
};
use syntaqs_spin_half::{SpinHalf, basis::CartesianBasis, operator::SpinHalfOperator as Op};

thread_local! {
    static PRODUCTS: Cell<usize> = const { Cell::new(0) };
}

// No Clone, Eq, Hash, ordering, or state type.
#[derive(PartialEq)]
struct Counted(Op);
type Local = LocalOperator<Counted, C>;

impl Identity for Counted {
    fn identity() -> Self {
        Self(Op::I)
    }
}
impl HomogeneousParity for Counted {
    fn parity(&self) -> Parity {
        Parity::Even
    }
}
impl Product<C> for Counted {
    type Term = Self;
    fn product(&self, rhs: &Self) -> LinearCombination<Self, C> {
        PRODUCTS.set(PRODUCTS.get() + 1);
        self.0.product(&rhs.0).map(Self)
    }
}
impl Adjoint<C> for Counted {
    type Term = Self;
    fn adjoint(&self) -> LinearCombination<Self, C> {
        self.0.adjoint().map(Self)
    }
}
impl Trace<C> for Counted {
    fn trace(&self) -> C {
        self.0.trace()
    }
}

#[test]
fn each_product_collects_before_the_next_operand() {
    let a = Local::primitive(Counted(Op::Sx)) + Local::primitive(Counted(Op::Sz));
    let site = HilbertSpace::factor(0);
    // A² = I/2, so even powers retain one term and odd powers retain two.
    for n in [4, 8, 16, 32] {
        let p = Local::product(std::iter::repeat_n(a.clone(), n));
        let expected = C::new(2. * 0.5_f64.powi(n as i32 / 2), 0.);
        let placed = p.at(&site).unwrap();
        PRODUCTS.set(0);
        assert_eq!(p.trace(), expected);
        assert!(PRODUCTS.replace(0) <= 3 * n - 2);
        assert_eq!(p.collect_terms().trace(), expected);
        assert!(PRODUCTS.replace(0) <= 3 * n - 2);
        assert_eq!(placed.trace_in(&site).unwrap(), expected);
        assert!(PRODUCTS.replace(0) <= 3 * n - 2);
    }
}

#[test]
fn shared_products_are_reused_per_orientation_and_query() {
    let p = Local::primitive(Counted(Op::Sp)) * Local::primitive(Counted(Op::Sz));
    let mut shared = &p + p.adjoint();
    for _ in 0..16 {
        shared = &shared + &shared;
    }
    // Sp Sz = -Sp/2. The sum with its adjoint is -Sx.
    for _ in 0..2 {
        PRODUCTS.set(0);
        let result = shared.collect_terms();
        assert_eq!(PRODUCTS.get(), 2);
        assert_eq!(result.hs_inner_product(&result), C::new(2_f64.powi(30), 0.));
    }
}

#[test]
fn large_and_small_local_weights_preserve_normalized_overlaps() {
    let p = SpinHalf::<C>::operator(Op::Sp);
    let large = p.scaled(1e308);
    let sum = &large + &large - &large;
    let expected = C::new(5e307, 0.);
    assert_eq!(sum.hs_inner_product(&p), expected);
    assert_eq!(p.hs_inner_product(&sum), expected);
    let tiny = f64::MIN_POSITIVE;
    let small = p.scaled(tiny);
    assert_eq!(small.hs_inner_product(&p), C::new(tiny / 2., 0.));
    assert_eq!(
        (&large - &large + small)
            .coordinates(&CartesianBasis)
            .unwrap()
            .len(),
        2
    );
}

#[test]
fn unused_handle_does_not_change_sum_order() {
    let i = SpinHalf::<C>::operator(Op::I);
    let tail = i.scaled(-1e20) + &i;
    let sum = i.scaled(1e20) + &tail;
    assert_eq!(sum.trace(), C::new(2., 0.));
    drop(tail);
    assert_eq!(sum.trace(), C::new(2., 0.));
}

#[test]
fn ordered_products_and_adjoint_keep_relative_phases() {
    let x = SpinHalf::<C>::operator(Op::Sx);
    let y = SpinHalf::<C>::operator(Op::Sy);
    let z = SpinHalf::<C>::operator(Op::Sz);
    let a = &x + &z;
    // (Sx + Sz) Sy = i (Sz - Sx)/2.
    let product = &a * y;
    let adjoint = product.adjoint();
    assert_eq!(product.hs_inner_product(&z), C::new(0., -0.125));
    assert_eq!(adjoint.hs_inner_product(&z), C::new(0., 0.125));
    assert_eq!(
        (&product + &adjoint)
            .coordinates(&CartesianBasis)
            .unwrap()
            .len(),
        0
    );
    let coords = product.coordinates(&CartesianBasis).unwrap();
    assert_eq!(
        coords
            .flat_entries()
            .map(|entry| entry.map(|(i, c)| (i, *c)).unwrap())
            .collect::<Vec<_>>(),
        [(1, C::new(0., -0.5)), (3, C::new(0., 0.5))]
    );
}

#[test]
fn single_precision_products_retain_cancellation_and_tiny_weights() {
    type Single = SpinHalf<num_complex::Complex32>;
    let a = Single::operator(Op::Sx) + Single::operator(Op::Sz);
    let p = LocalOperator::product(std::iter::repeat_n(a, 12));
    let tiny = f32::MIN_POSITIVE;
    let result = &p - &p + Single::operator(Op::I).scaled(tiny);
    assert_eq!(result.trace(), num_complex::Complex32::new(2. * tiny, 0.));
}

#[test]
fn shared_nonreflexive_primitives_are_not_matched_by_address() {
    #[derive(PartialEq)]
    struct Label(f64);
    impl Product<f64> for Label {
        type Term = Self;
        fn product(&self, _: &Self) -> LinearCombination<Self, f64> {
            PRODUCTS.set(PRODUCTS.get() + 1);
            LinearCombination::primitive(Label(self.0))
        }
    }
    impl Adjoint<f64> for Label {
        type Term = Self;
        fn adjoint(&self) -> LinearCombination<Self, f64> {
            LinearCombination::primitive(Label(self.0))
        }
    }
    let p = LocalOperator::<Label, f64>::primitive(Label(f64::NAN));
    let sum = &p - &p;
    PRODUCTS.set(0);
    let _ = (sum * p).collect_terms();
    assert_eq!(PRODUCTS.get(), 2);
}

#[test]
fn cancellation_keeps_first_occurrence_within_a_sum() {
    let x = SpinHalf::<C>::operator(Op::Sx);
    let y = SpinHalf::<C>::operator(Op::Sy);
    let sum = LocalOperator::sum([x.clone(), -&x, y, x]);
    assert_eq!(sum.collect_terms_compact().to_string(), "Sx + Sy");
}
