//! Expansion preserves operation-specific capabilities and shared factor indices.

use num_traits::{One, Zero};
use std::{
    cell::Cell,
    num::NonZeroUsize,
    ops::{Add, Mul},
};
use syntaqs_core::{
    algebra::Act,
    algebra::Adjoint,
    basis::BasisError,
    basis::{Basis, BasisElements},
    coefficient::Conjugate,
    expression::composite::State,
    expression::local::LocalState,
    expression::parts::linear_combination::LinearCombination,
    space::Dimension,
    space::DimensionOverflow,
    space::HilbertSpace,
};

// No Clone, Eq, ordering or hashing on either primitive. In particular, the
// operator implements Adjoint but deliberately has no Product or Identity.
#[derive(PartialEq)]
struct Ket(bool);
struct Action;
impl syntaqs_core::algebra::HomogeneousParity for Action {
    fn parity(&self) -> syntaqs_core::algebra::Parity {
        syntaqs_core::algebra::Parity::Even
    }
}
impl syntaqs_core::algebra::ParityOperator for Action {
    fn parity_operator() -> Self {
        Self
    }
}
impl Dimension for Ket {
    fn dim() -> Result<NonZeroUsize, DimensionOverflow> {
        Ok(NonZeroUsize::new(2).unwrap())
    }
}
impl<C: From<i16>> Act<C> for Ket {
    type Operator = Action;
    type Term = Self;
    fn act(&self, _: &Action) -> LinearCombination<Self, C> {
        LinearCombination::term(1i16.into(), Ket(self.0))
    }
}
impl<C: From<i16>> Adjoint<C> for Action {
    type Term = Self;
    fn adjoint(&self) -> LinearCombination<Self, C> {
        LinearCombination::term(1i16.into(), Action)
    }
}

struct CountingBasis {
    expansions: Cell<usize>,
    enumerations: Cell<usize>,
}
impl CountingBasis {
    fn new() -> Self {
        Self {
            expansions: Cell::new(0),
            enumerations: Cell::new(0),
        }
    }
}
impl BasisElements<Ket> for CountingBasis {
    fn index(&self, p: &Ket) -> Option<usize> {
        Some(usize::from(p.0))
    }

    fn element(&self, index: usize) -> Option<Ket> {
        (index < 2).then_some(Ket(index == 1))
    }

    fn elements(&self) -> impl Iterator<Item = Ket> + '_ {
        self.enumerations.set(self.enumerations.get() + 1);
        [Ket(false), Ket(true)].into_iter()
    }
}

impl<C: From<i16>> Basis<Ket, C> for CountingBasis {
    fn expand_indices(&self, p: &Ket) -> LinearCombination<usize, C> {
        self.expansions.set(self.expansions.get() + 1);
        LinearCombination::term(1i16.into(), usize::from(p.0))
    }
}

// No Float, Num, division, subtraction, negation, or approximate comparison.
#[derive(Clone, Debug, PartialEq)]
struct Coefficient(i32);
impl num_traits::One for Coefficient {
    fn one() -> Self {
        Self(1)
    }
}
impl From<i16> for Coefficient {
    fn from(n: i16) -> Self {
        Self(i32::from(n))
    }
}
impl Add for Coefficient {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}
impl Mul for Coefficient {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(self.0 * rhs.0)
    }
}
impl Zero for Coefficient {
    fn zero() -> Self {
        Self(0)
    }
    fn is_zero(&self) -> bool {
        self.0 == 0
    }
}
impl Conjugate for Coefficient {
    type Output = Self;
    fn conjugate(&self) -> Self {
        self.clone()
    }
}

#[test]
fn local_expansion_needs_no_primitive_clone_product_float_or_division() {
    type S = LocalState<Ket, Action, Coefficient>;
    let basis = CountingBasis::new();
    let state = S::primitive(Ket(true));
    let delayed = (state.clone() + state.scaled(Coefficient(2))).act(
        &syntaqs_core::expression::local::LocalOperator::primitive(Action),
    );
    let expanded = delayed.expand(&basis).unwrap();
    let coords = expanded.coordinates(&basis).unwrap();
    assert_eq!(coords.len(), 1);
    assert_eq!(
        coords.entries().next().unwrap(),
        (&[1][..], &Coefficient(3))
    );
    assert_eq!(
        state
            .coordinates(&basis)
            .unwrap()
            .entries()
            .next()
            .unwrap()
            .1,
        &Coefficient(1)
    );
    assert_eq!(basis.enumerations.get(), 0);
}

// Used only by sparse expansion regressions to count coefficient products.
#[derive(Clone, Debug, PartialEq)]
struct Counted(f64);
thread_local! {
    static MULTIPLICATIONS: Cell<usize> = const { Cell::new(0) };
}

fn reset_multiplications() {
    MULTIPLICATIONS.with(|count| count.set(0));
}
fn multiplication_count() -> usize {
    MULTIPLICATIONS.with(Cell::get)
}
fn count_multiplication() {
    MULTIPLICATIONS.with(|count| count.set(count.get() + 1));
}

impl From<i16> for Counted {
    fn from(n: i16) -> Self {
        Self(f64::from(n))
    }
}
impl Add for Counted {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}
impl Mul for Counted {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        count_multiplication();
        Self(self.0 * rhs.0)
    }
}
impl Zero for Counted {
    fn zero() -> Self {
        Self(0.0)
    }
    fn is_zero(&self) -> bool {
        self.0 == 0.0
    }
}
impl One for Counted {
    fn one() -> Self {
        Self(1.0)
    }
}
impl Conjugate for Counted {
    type Output = Self;
    fn conjugate(&self) -> Self {
        self.clone()
    }
}

#[test]
fn cancellations_stay_sparse_through_tensor_expansion() {
    const FACTORS: usize = 12;
    type S = LocalState<Ket, Action, Counted>;
    let basis = CountingBasis::new();
    let space = HilbertSpace::tensor_all((0..FACTORS).map(HilbertSpace::factor)).unwrap();
    let state = State::tensor_in(
        (0..FACTORS).map(|index| {
            let factor = HilbertSpace::factor(index);
            let zero = S::primitive(Ket(false)).at(&factor).unwrap();
            let one = S::primitive(Ket(true)).at(&factor).unwrap();
            State::sum([zero.clone(), zero.scaled(Counted(-1.0)), one], &factor).unwrap()
        }),
        &space,
    )
    .unwrap();

    // A generous bound catches exponential work without relying on wall time
    // or a particular linear-time implementation.
    reset_multiplications();
    let expanded = state.expand(&basis).unwrap();
    assert!(multiplication_count() < 1_000);
    assert!(expanded.space().shares_node_with(state.space()));

    reset_multiplications();
    let coordinates = state.coordinates(&basis).unwrap();
    assert!(multiplication_count() < 1_000);
    assert_eq!(coordinates.len(), 1);
    let (digits, coefficient) = coordinates.entries().next().unwrap();
    assert_eq!(digits.len(), FACTORS);
    assert!(digits.iter().all(|digit| *digit == 1));
    assert_eq!(*coefficient, Counted(1.0));
    let expanded_coordinates = expanded.coordinates(&basis).unwrap();
    assert_eq!(
        expanded_coordinates.entries().collect::<Vec<_>>(),
        coordinates.entries().collect::<Vec<_>>()
    );

    let factor = HilbertSpace::factor(0usize);
    let zero = S::primitive(Ket(false)).at(&factor).unwrap();
    let one = S::primitive(Ket(true)).at(&factor).unwrap();
    let mut scaled = State::sum([zero, one], &factor)
        .unwrap()
        .scaled(Counted(0.0));
    for _ in 0..100 {
        scaled = scaled.scaled(Counted(1.0));
    }
    reset_multiplications();
    let coordinates = scaled.coordinates(&basis).unwrap();
    assert!(multiplication_count() < 100);
    assert!(coordinates.is_empty());
    assert!(coordinates.space().shares_node_with(scaled.space()));
}

#[test]
fn underflowed_tensor_coefficients_do_not_keep_expanding() {
    const FACTORS: usize = 12;
    type S = LocalState<Ket, Action, Counted>;
    let basis = CountingBasis::new();
    let space = HilbertSpace::tensor_all((0..FACTORS).map(HilbertSpace::factor)).unwrap();
    let state = State::tensor_in(
        (0..FACTORS).map(|index| {
            let factor = HilbertSpace::factor(index);
            let small = S::primitive(Ket(false)).at(&factor).unwrap();
            let one = S::primitive(Ket(true)).at(&factor).unwrap();
            State::sum([small.scaled(Counted(1e-200)), one], &factor).unwrap()
        }),
        &space,
    )
    .unwrap();
    reset_multiplications();
    let coordinates = state.coordinates(&basis).unwrap();
    assert!(multiplication_count() < 1_000);
    assert_eq!(coordinates.len(), FACTORS + 1);
    for (digits, coefficient) in coordinates.entries() {
        let small_factors = digits.iter().filter(|digit| **digit == 0).count();
        assert!(small_factors <= 1);
        assert_eq!(
            *coefficient,
            Counted(if small_factors == 0 { 1.0 } else { 1e-200 })
        );
    }
}

#[test]
fn tensor_basis_choices_preserve_correlated_block_digits() {
    type Local = LocalState<Ket, Action, f64>;
    let factors = [7u8, 1, 5].map(HilbertSpace::factor);
    let ab = factors[0].tensor(&factors[1]).unwrap();
    let abc = ab.tensor(&factors[2]).unwrap();
    let ket = |value, factor| Local::primitive(Ket(value)).at(factor).unwrap();
    let pair =
        |value| State::tensor_in([ket(value, &factors[0]), ket(value, &factors[1])], &ab).unwrap();
    let correlated = State::sum([pair(false), pair(true).scaled(2.0)], &ab).unwrap();
    let last = State::sum(
        [ket(false, &factors[2]), ket(true, &factors[2]).scaled(3.0)],
        &factors[2],
    )
    .unwrap();
    let state = State::tensor_in([correlated, last], &abc).unwrap();
    let basis = CountingBasis::new();
    let coordinates = state.coordinates(&basis).unwrap();
    assert_eq!(basis.expansions.get(), 2);
    let expected: [(&[usize], &f64); 4] = [
        (&[0, 0, 0], &1.0),
        (&[0, 0, 1], &3.0),
        (&[1, 1, 0], &2.0),
        (&[1, 1, 1], &6.0),
    ];
    assert!(coordinates.entries().eq(expected));
    let expanded = state.expand(&basis).unwrap();
    assert_eq!(basis.expansions.get(), 4);
    assert!(expanded.coordinates(&basis).unwrap().entries().eq(expected));
}

#[test]
fn composite_expansion_retains_tiny_and_nan_coefficients() {
    type S = LocalState<Ket, Action, f64>;
    let factor = HilbertSpace::factor(0u8);
    let zero = S::primitive(Ket(false)).at(&factor).unwrap();
    let one = S::primitive(Ket(true)).at(&factor).unwrap();
    let zero_branch = State::sum([zero.clone(), one.clone()], &factor)
        .unwrap()
        .scaled(0.0);
    let state = State::sum(
        [zero_branch, zero.scaled(1e-300), one.scaled(f64::NAN)],
        &factor,
    )
    .unwrap();
    let basis = CountingBasis::new();
    let expanded = state.expand(&basis).unwrap();
    for state in [&state, &expanded] {
        let coordinates = state.coordinates(&basis).unwrap();
        let entries: Vec<_> = coordinates.entries().collect();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0], (&[0][..], &1e-300));
        assert_eq!(entries[1].0, &[1]);
        assert!(entries[1].1.is_nan());
    }
}

#[test]
fn basis_enumeration_uses_only_element_access_without_index_comparison() {
    struct NonComparableIndex;
    struct Elements;
    impl BasisElements<Ket> for Elements {
        fn element(&self, index: usize) -> Option<Ket> {
            (index < 2).then_some(Ket(index == 0))
        }

        fn index(&self, ket: &Ket) -> Option<usize> {
            Some(usize::from(!ket.0))
        }
    }
    let basis = Elements;
    let single = HilbertSpace::factor(NonComparableIndex);
    let mut states = single.basis_states::<Ket, Action, (), _>(&basis).unwrap();
    for _ in 0..2 {
        assert!(
            states
                .next()
                .unwrap()
                .unwrap()
                .space()
                .shares_node_with(&single)
        );
    }
    assert!(states.next().is_none());
    let mut operators = single.basis_operators::<Ket, (), _>(&basis).unwrap();
    for _ in 0..2 {
        assert!(
            operators
                .next()
                .unwrap()
                .unwrap()
                .space()
                .unwrap()
                .shares_node_with(&single)
        );
    }
    assert!(operators.next().is_none());

    let unit = HilbertSpace::<NonComparableIndex>::unit();
    assert_eq!(
        unit.basis_states::<Ket, Action, (), _>(&basis)
            .unwrap()
            .count(),
        1
    );
    assert_eq!(
        unit.basis_operators::<Ket, (), _>(&basis).unwrap().count(),
        1
    );
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Index(u8); // No Clone, Hash or Debug.

#[test]
fn placed_expansion_shares_nonclone_indices_and_does_not_enumerate_all_basis_elements() {
    type S = LocalState<Ket, Action, f64>;
    let basis = CountingBasis::new();
    let a = HilbertSpace::factor(Index(11));
    let b = HilbertSpace::factor(Index(7));
    let state = State::tensor_in(
        [
            S::primitive(Ket(true)).at(&a).unwrap(),
            S::primitive(Ket(false)).at(&b).unwrap(),
        ],
        &a.tensor(&b).unwrap(),
    )
    .unwrap();
    let op = syntaqs_core::expression::local::LocalOperator::primitive(Action)
        .at(&b)
        .unwrap();
    let expanded = state.act(&op).unwrap().expand(&basis).unwrap();
    assert!(expanded.space().shares_node_with(state.space()));
    let coords = expanded.coordinates(&basis).unwrap();
    assert!(coords.space().shares_node_with(state.space()));
    assert_eq!(coords.flat_entries().next().unwrap().unwrap(), (2, &1.0));
    assert_eq!(basis.enumerations.get(), 0);
    assert_eq!(
        state
            .space()
            .basis_states::<Ket, Action, f64, _>(&basis)
            .unwrap()
            .take(1)
            .count(),
        1
    );
}

#[derive(PartialEq)]
struct Large;
impl Dimension for Large {
    fn dim() -> Result<NonZeroUsize, DimensionOverflow> {
        Err(DimensionOverflow)
    }
}
impl Act<f64> for Large {
    type Operator = Action;
    type Term = Self;
    fn act(&self, _: &Action) -> LinearCombination<Self, f64> {
        LinearCombination::term(1.0, Large)
    }
}
#[derive(PartialEq)]
struct LargeBasis;
impl BasisElements<Large> for LargeBasis {
    fn index(&self, _: &Large) -> Option<usize> {
        Some(0)
    }

    fn element(&self, index: usize) -> Option<Large> {
        (index == 0).then_some(Large)
    }
}

impl Basis<Large, f64> for LargeBasis {
    fn expand_indices(&self, _: &Large) -> LinearCombination<usize, f64> {
        LinearCombination::term(1.0, 0)
    }
}

#[test]
fn unit_space_does_not_request_an_unused_local_dimension() {
    let empty = LocalState::<Ket, Action, f64>::zero();
    let basis = CountingBasis::new();
    let coords = empty.coordinates(&basis).unwrap();
    assert_eq!(coords.flat_entries().len(), 0);
    assert_eq!(coords.into_flat_entries().len(), 0);

    let state = State::<u8, Large, Action, f64>::unit();
    let expanded = state.expand(&LargeBasis).unwrap();
    let coords = expanded.coordinates(&LargeBasis).unwrap();
    assert_eq!(coords.dim().unwrap(), 1);
    assert_eq!(coords.flat_entries().next().unwrap().unwrap(), (0, &1.0));
    assert_eq!(coords.into_flat_entries().next().unwrap(), Ok((0, 1.0)));
    assert_eq!(
        state
            .space()
            .basis_states::<Large, Action, f64, _>(&LargeBasis)
            .unwrap()
            .count(),
        1
    );
    let factor = HilbertSpace::factor(0u8);
    assert!(matches!(
        LocalState::<Large, Action, f64>::primitive(Large)
            .at(&factor)
            .unwrap()
            .expand(&LargeBasis),
        Err(BasisError::Dimension(DimensionOverflow))
    ));
}

#[test]
fn shared_units_keep_site_grouping_without_expanding_the_basis() {
    let mut unit = HilbertSpace::<u8>::unit();
    for _ in 0..64 {
        unit = unit.tensor(&unit).unwrap();
    }
    assert_eq!(unit.factor_count(), 0);
    assert_eq!(unit.dim::<Large>(), Ok(1));
    assert_eq!(unit.dim_with(NonZeroUsize::MAX), Ok(1));
    let mut states = unit
        .basis_states::<Large, Action, (), _>(&LargeBasis)
        .unwrap();
    assert!(
        states
            .next()
            .unwrap()
            .unwrap()
            .space()
            .shares_node_with(&unit)
    );
    assert!(states.next().is_none());
    let mut operators = unit.basis_operators::<Large, (), _>(&LargeBasis).unwrap();
    assert!(
        operators
            .next()
            .unwrap()
            .unwrap()
            .space()
            .unwrap()
            .shares_node_with(&unit)
    );
    assert!(operators.next().is_none());

    let factor = HilbertSpace::factor(7);
    let space = HilbertSpace::tensor_all([unit.clone(), factor.clone(), unit.clone()]).unwrap();
    assert_eq!(space.children().len(), 3);
    assert_eq!(space.factor_count(), 1);
    assert_eq!(space.dim::<Ket>(), Ok(2));
    assert_eq!(space.dim_with(NonZeroUsize::new(3).unwrap()), Ok(3));
    assert_eq!(space.indices().copied().collect::<Vec<_>>(), [7]);
    let basis = CountingBasis::new();
    let mut states = space.basis_states::<Ket, Action, f64, _>(&basis).unwrap();
    for i in 0..2 {
        let state = states.next().unwrap().unwrap();
        let coordinates = state.coordinates(&basis).unwrap();
        assert_eq!(coordinates.into_flat_entries().next().unwrap(), Ok((i, 1.)));
    }
    assert!(states.next().is_none());
    assert_eq!(basis.enumerations.get(), 0);
}
