use alloc::{vec, vec::Vec};
use core::cell::Cell;
use std::{sync::Arc, thread};

use super::{LocalOperator, LocalState, OperatorNode, StateNode};
use crate::expression::parts::linear_combination::Term;
use crate::expression::parts::*;
use crate::{Act, Adjoint, LinearCombination};
use num_complex::Complex;

#[test]
fn named_product_preserves_association_under_adjoint() {
    use crate::{Identity, Product, Trace};

    #[derive(PartialEq)]
    struct Primitive;
    impl Identity for Primitive {
        fn identity() -> Self {
            Self
        }
    }
    impl Product<f64> for Primitive {
        type Term = Self;
        fn product(&self, _: &Self) -> LinearCombination<Self, f64> {
            LinearCombination::primitive(Self)
        }
    }
    impl Adjoint<f64> for Primitive {
        type Term = Self;
        fn adjoint(&self) -> LinearCombination<Self, f64> {
            LinearCombination::primitive(Self)
        }
    }
    impl Trace<f64> for Primitive {
        fn trace(&self) -> f64 {
            1.0
        }
    }
    let large = LocalOperator::primitive(Primitive).scaled(1e200);
    let small = LocalOperator::primitive(Primitive).scaled(1e-200);
    let product = LocalOperator::product([large.clone(), large, small]);
    assert!(matches!(product.node(), OperatorNode::Product(p) if p.len() == 3));
    // Adjoint reverses the nesting as well as the operand order, so the two
    // large coefficients still multiply together first.
    assert_eq!(product.trace(), f64::INFINITY);
    assert_eq!(product.adjoint().trace(), f64::INFINITY);
}

#[derive(Default)]
struct Counts {
    actions: Cell<usize>,
    adjoints: Cell<usize>,
    drops: Cell<usize>,
}
// Neither primitives nor metadata are Clone. Primitives borrow non-Send data.
struct State<'a>(u8, &'a Counts);
impl PartialEq for State<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Drop for State<'_> {
    fn drop(&mut self) {
        self.1.drops.set(self.1.drops.get() + 1)
    }
}
struct Operator<'a>(u8, &'a Counts);

// This fixture tests traversal, not algebraic laws. There is deliberately no
// Product or Identity implementation. Matrix-oracle integration tests check laws.
impl<'a> Act<Complex<f64>> for State<'a> {
    type Operator = Operator<'a>;
    type Term = Self;
    fn act(&self, op: &Operator<'a>) -> LinearCombination<Self, Complex<f64>> {
        self.1.actions.set(self.1.actions.get() + 1);
        let label = match op.0 {
            0 => self.0,
            1 => self.0 + 1,
            _ => self.0 * 2,
        };
        LinearCombination::primitive(State(label, self.1))
    }
}
impl<'a> Adjoint<Complex<f64>> for Operator<'a> {
    type Term = Self;
    fn adjoint(&self) -> LinearCombination<Self, Complex<f64>> {
        self.1.adjoints.set(self.1.adjoints.get() + 1);
        LinearCombination::primitive(Operator(self.0, self.1))
    }
}
type S<'a, T = f64> = LocalState<State<'a>, Operator<'a>, Complex<T>>;
type O<'a, T = f64> = LocalOperator<Operator<'a>, Complex<T>>;
fn coefficients(state: &S<'_>) -> Vec<(u8, Complex<f64>)> {
    let mut stack = vec![(state, Complex::new(1.0, 0.0))];
    let mut result = Vec::new();
    while let Some((state, c)) = stack.pop() {
        match state.node() {
            StateNode::Primitive(p) => result.push((p.0, c)),
            StateNode::Scale(s) => stack.push((&s.operand, c * s.coefficient)),
            StateNode::Sum(s) => {
                for child in s.iter().rev() {
                    stack.push((child, c));
                }
            }
            StateNode::Act(_) => panic!("unevaluated action in result"),
        }
    }
    result
}

#[test]
fn construction_shares_without_numeric_or_clone_bounds() {
    struct Scalar;
    let _: Operands<Scalar> = Operands::default();
    let counts = Counts::default();
    let state = S::<Scalar>::primitive(State(1, &counts));
    let op = O::<Scalar>::primitive(Operator(0, &counts));
    let sum = &state + &state;
    let StateNode::Sum(children) = sum.node() else {
        panic!("sum")
    };
    for child in children {
        assert!(Arc::ptr_eq(
            state.root.as_ref().unwrap(),
            child.root.as_ref().unwrap()
        ));
    }
    let scaled = state.scaled(Complex::new(Scalar, Scalar));
    let StateNode::Scale(s) = scaled.node() else {
        panic!("scale")
    };
    assert!(Arc::ptr_eq(
        state.root.as_ref().unwrap(),
        s.operand.root.as_ref().unwrap()
    ));
    let pending = state.act(&op);
    let StateNode::Act(action) = pending.node() else {
        panic!("delayed action")
    };
    assert!(Arc::ptr_eq(
        action.state.root.as_ref().unwrap(),
        state.root.as_ref().unwrap()
    ));
    assert_eq!(counts.actions.get(), 0);
    let op_clone = op.clone();
    let product = &op * &op_clone;
    let OperatorNode::Product(p) = product.node() else {
        panic!("product")
    };
    let [lhs, rhs] = p.as_slice() else {
        panic!("two operands")
    };
    assert!(Arc::ptr_eq(
        lhs.root.as_ref().unwrap(),
        rhs.root.as_ref().unwrap()
    ));
    let _ = S::<Scalar>::from_terms(LinearCombination::term(
        Complex::new(Scalar, Scalar),
        state.clone(),
    ));
    let _ = S::<Scalar>::from_terms([Term {
        coefficient: Complex::new(Scalar, Scalar),
        operand: state.clone(),
    }]);
    let _ = O::<Scalar>::from_terms(core::iter::once(Term {
        coefficient: Complex::new(Scalar, Scalar),
        operand: op.clone(),
    }));
    let _ = op.adjoint();
    let unrelated = S::<Scalar>::primitive(State(1, &counts));
    assert!(!Arc::ptr_eq(
        state.root.as_ref().unwrap(),
        unrelated.root.as_ref().unwrap()
    ));
}

#[test]
fn scalar_syntax_moves_opaque_coefficients_and_shares_expression_nodes() {
    struct Scalar(u8);
    let coefficient = || Complex::new(Scalar(2), Scalar(3));
    let counts = Counts::default();
    let state = S::<Scalar>::primitive(State(1, &counts));
    let operator = O::<Scalar>::primitive(Operator(0, &counts));
    for scaled in [
        state.clone() * coefficient(),
        &state * coefficient(),
        state.scaled(coefficient()),
        state.scaled(coefficient()),
    ] {
        let StateNode::Scale(s) = scaled.node() else {
            panic!("scale")
        };
        assert_eq!((s.coefficient.re.0, s.coefficient.im.0), (2, 3));
        assert!(Arc::ptr_eq(
            s.operand.root.as_ref().unwrap(),
            state.root.as_ref().unwrap()
        ));
    }
    for scaled in [
        operator.clone() * coefficient(),
        &operator * coefficient(),
        operator.scaled(coefficient()),
        operator.scaled(coefficient()),
    ] {
        let OperatorNode::Scale(s) = scaled.node() else {
            panic!("scale")
        };
        assert_eq!((s.coefficient.re.0, s.coefficient.im.0), (2, 3));
        assert!(Arc::ptr_eq(
            s.operand.root.as_ref().unwrap(),
            operator.root.as_ref().unwrap()
        ));
    }
    assert_eq!(counts.actions.get(), 0);
    assert_eq!(counts.drops.get(), 0);
}

#[test]
fn constructor_cardinality_sharing_and_single_final_drop() {
    let counts = Counts::default();
    let leaf = S::<f64>::primitive(State(1, &counts));
    let single_state = S::sum([leaf.clone()]);
    assert!(Arc::ptr_eq(
        leaf.root.as_ref().unwrap(),
        single_state.root.as_ref().unwrap()
    ));
    let ready = single_state.evaluate();
    assert!(Arc::ptr_eq(
        leaf.root.as_ref().unwrap(),
        ready.root.as_ref().unwrap()
    ));
    assert!(matches!(
        S::<f64>::zero().node(),
        StateNode::Sum(Operands::Empty)
    ));
    struct Unit;
    impl crate::Identity for Unit {
        fn identity() -> Self {
            Self
        }
    }
    type UnitOperator = LocalOperator<Unit, Complex<f64>>;
    assert!(matches!(
        UnitOperator::product([]).node(),
        OperatorNode::Primitive(_)
    ));
    let op = UnitOperator::identity();
    let single = UnitOperator::product([op.clone()]);
    assert!(Arc::ptr_eq(
        op.root.as_ref().unwrap(),
        single.root.as_ref().unwrap()
    ));
    let many = UnitOperator::product([op.clone(), single.clone(), op.clone()]);
    let OperatorNode::Product(parts) = many.node() else {
        panic!("product sequence")
    };
    assert_eq!(parts.len(), 3);
    assert!(
        parts
            .iter()
            .all(|child| Arc::ptr_eq(child.root.as_ref().unwrap(), op.root.as_ref().unwrap()))
    );
    let shared = &leaf + &leaf;
    drop(leaf);
    drop(ready);
    drop(single);
    drop(single_state);
    assert_eq!(counts.drops.get(), 0);
    drop(shared);
    assert_eq!(counts.drops.get(), 1);
}

#[test]
fn action_order_no_product_and_immutable_reusable_results() {
    let counts = Counts::default();
    let state = S::primitive(State(1, &counts));
    let a = O::primitive(Operator(2, &counts));
    let b = O::primitive(Operator(1, &counts));
    let product = O::from_product([a.clone(), b.clone(), b.clone()].into_iter().collect()).unwrap();
    let chain = state.act(&b).act(&b).act(&a);
    assert_eq!(counts.actions.get(), 0);
    let result = chain.evaluate();
    assert_eq!(coefficients(&result), vec![(6, Complex::new(1.0, 0.0))]);
    assert_eq!(counts.actions.get(), 3);
    assert_eq!(coefficients(&result.evaluate()), coefficients(&result));
    assert_eq!(counts.actions.get(), 3);
    assert_eq!(
        coefficients(&state.act(&product).evaluate()),
        coefficients(&result)
    );
    assert_eq!(
        coefficients(&state.act(&product.adjoint()).evaluate()),
        vec![(4, Complex::new(1.0, 0.0))]
    );
    let again = result.evaluate();
    assert_eq!(coefficients(&result), coefficients(&again));
    assert_eq!(
        coefficients(&again.act(&b).evaluate()),
        vec![(7, Complex::new(1.0, 0.0))]
    );
    assert_eq!(coefficients(&state), vec![(1, Complex::new(1.0, 0.0))]);
}

#[test]
fn ordered_zero_and_duplicate_terms_are_collected_during_evaluation() {
    let counts = Counts::default();
    let terms = LinearCombination::term(Complex::new(0.0, 0.0), State(2, &counts))
        + LinearCombination::term(Complex::new(3.0, 4.0), State(1, &counts))
        + LinearCombination::term(Complex::new(1.0, 0.0), State(1, &counts));
    let state = S::from_terms(terms.map(S::primitive));
    let result = state.act(&O::primitive(Operator(0, &counts))).evaluate();
    assert_eq!(coefficients(&result), vec![(1, Complex::new(4.0, 4.0))]);
    assert_eq!(counts.actions.get(), 1);
    let zero = S::zero()
        .act(&O::primitive(Operator(0, &counts)))
        .evaluate();
    assert!(coefficients(&zero).is_empty());
    assert_eq!(counts.actions.get(), 1);
}

#[test]
fn operator_sum_and_state_sum_preserve_left_to_right_term_order() {
    let counts = Counts::default();
    let state = S::sum([
        S::primitive(State(1, &counts)),
        S::primitive(State(2, &counts)),
    ]);
    let operator = O::sum([
        O::primitive(Operator(1, &counts)),
        O::primitive(Operator(2, &counts)),
    ]);
    let result = state.act(&operator).evaluate();
    assert_eq!(
        coefficients(&result)
            .into_iter()
            .map(|(label, _)| label)
            .collect::<Vec<_>>(),
        vec![2, 3, 4]
    );
    assert_eq!(counts.actions.get(), 4);
}

#[test]
fn deep_action_product_scale_sum_and_adjoint_chains_use_work_stacks() {
    thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            let counts = Counts::default();
            let leaf = S::primitive(State(1, &counts));
            let mut chain = leaf.clone();
            let mut product = O::primitive(Operator(0, &counts));
            let mut adjoint = O::primitive(Operator(0, &counts));
            let mut scaled = leaf.clone();
            let mut sum = leaf.clone();
            for _ in 0..20_000 {
                chain = chain.act(&O::primitive(Operator(0, &counts)));
                product = product.clone() * &O::primitive(Operator(0, &counts));
                adjoint = adjoint.adjoint();
                scaled = scaled.scaled(Complex::new(1.0, 0.0));
                sum = &sum + S::zero();
            }
            for state in [
                chain.evaluate(),
                leaf.act(&product).evaluate(),
                leaf.act(&adjoint).evaluate(),
                scaled.act(&O::primitive(Operator(0, &counts))).evaluate(),
                sum.act(&O::primitive(Operator(0, &counts))).evaluate(),
            ] {
                assert_eq!(coefficients(&state), vec![(1, Complex::new(1.0, 0.0))]);
            }
            drop(chain);
            drop(product);
            drop(adjoint);
            drop(scaled);
            drop(sum);
            assert_eq!(coefficients(&leaf), vec![(1, Complex::new(1.0, 0.0))]);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn send_and_sync_follow_stored_primitive_types() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<LocalState<u8, u8, Complex<f64>>>();
    send_sync::<LocalOperator<u8, Complex<f64>>>();
}

#[test]
fn delayed_evaluation_needs_no_coefficient_equality() {
    #[derive(Clone)]
    struct Scalar(i32);
    impl core::ops::Add for Scalar {
        type Output = Self;
        fn add(self, rhs: Self) -> Self {
            Self(self.0 + rhs.0)
        }
    }
    impl core::ops::Mul for Scalar {
        type Output = Self;
        fn mul(self, rhs: Self) -> Self {
            Self(self.0 * rhs.0)
        }
    }
    impl num_traits::Zero for Scalar {
        fn zero() -> Self {
            Self(0)
        }
        fn is_zero(&self) -> bool {
            self.0 == 0
        }
    }
    impl num_traits::One for Scalar {
        fn one() -> Self {
            Self(1)
        }
    }
    impl crate::Conjugate for Scalar {
        type Output = Self;
        fn conjugate(&self) -> Self {
            Self(self.0)
        }
    }
    impl<'a> Act<Scalar> for State<'a> {
        type Operator = Operator<'a>;
        type Term = Self;
        fn act(&self, _: &Self::Operator) -> LinearCombination<Self, Scalar> {
            LinearCombination::term(Scalar(2), State(self.0, self.1))
        }
    }
    impl Adjoint<Scalar> for Operator<'_> {
        type Term = Self;
        fn adjoint(&self) -> LinearCombination<Self, Scalar> {
            LinearCombination::term(Scalar(1), Operator(self.0, self.1))
        }
    }
    let counts = Counts::default();
    let state = LocalState::<State<'_>, Operator<'_>, Scalar>::primitive(State(1, &counts));
    let op = LocalOperator::<Operator<'_>, Scalar>::primitive(Operator(0, &counts));
    let result = state.act(&op).evaluate();
    let StateNode::Scale(s) = result.node() else {
        panic!("rule scale")
    };
    assert_eq!(s.coefficient.0, 2);
    assert!(matches!(s.operand.node(), StateNode::Primitive(_)));
}

#[test]
fn scalar_reductions_need_no_num_division_remainder_or_copy() {
    use crate::test_coefficient::MinimalComplex;
    use crate::{Identity, InnerProduct, Product, Trace};
    use core::ops::{Add, Mul, Neg, Sub};
    use num_traits::Zero;
    #[derive(Clone)]
    struct Ring(i32);
    impl num_traits::One for Ring {
        fn one() -> Self {
            Self(1)
        }
    }
    impl Add for Ring {
        type Output = Self;
        fn add(self, rhs: Self) -> Self {
            Self(self.0 + rhs.0)
        }
    }
    impl Sub for Ring {
        type Output = Self;
        fn sub(self, rhs: Self) -> Self {
            Self(self.0 - rhs.0)
        }
    }
    impl Mul for Ring {
        type Output = Self;
        fn mul(self, rhs: Self) -> Self {
            Self(self.0 * rhs.0)
        }
    }
    impl Neg for Ring {
        type Output = Self;
        fn neg(self) -> Self {
            Self(-self.0)
        }
    }
    impl Zero for Ring {
        fn zero() -> Self {
            Self(0)
        }
        fn is_zero(&self) -> bool {
            self.0 == 0
        }
    }
    #[derive(PartialEq)]
    struct Primitive;

    fn one() -> LinearCombination<Primitive, MinimalComplex<Ring>> {
        LinearCombination::term(MinimalComplex::new(Ring(1), Ring(0)), Primitive)
    }
    impl Identity for Primitive {
        fn identity() -> Self {
            Self
        }
    }
    impl Adjoint<MinimalComplex<Ring>> for Primitive {
        type Term = Self;
        fn adjoint(&self) -> LinearCombination<Self, MinimalComplex<Ring>> {
            one()
        }
    }
    impl Product<MinimalComplex<Ring>> for Primitive {
        type Term = Self;
        fn product(&self, _: &Self) -> LinearCombination<Self, MinimalComplex<Ring>> {
            one()
        }
    }
    impl Act<MinimalComplex<Ring>> for Primitive {
        type Operator = Self;
        type Term = Self;
        fn act(&self, _: &Self) -> LinearCombination<Self, MinimalComplex<Ring>> {
            one()
        }
    }
    impl Trace<MinimalComplex<Ring>> for Primitive {
        fn trace(&self) -> MinimalComplex<Ring> {
            MinimalComplex::new(Ring(1), Ring(0))
        }
    }
    impl InnerProduct<MinimalComplex<Ring>> for Primitive {
        fn inner_product(&self, _: &Self) -> MinimalComplex<Ring> {
            MinimalComplex::new(Ring(1), Ring(0))
        }
    }
    let op = LocalOperator::<Primitive, MinimalComplex<Ring>>::identity()
        .scaled(MinimalComplex::new(Ring(3), Ring(4)));
    let trace = (op.adjoint().clone() * &LocalOperator::primitive(Primitive)).trace();
    assert_eq!((trace.re.0, trace.im.0), (3, -4));
    let state = LocalState::<Primitive, Primitive, MinimalComplex<Ring>>::primitive(Primitive);
    assert_eq!(state.norm_squared().0, 1);
    let expectation = state.expectation(&op);
    assert_eq!((expectation.re.0, expectation.im.0), (3, 4));
}

#[test]
fn try_sums_preserve_duplicate_and_zero_nodes_without_evaluating() {
    let counts = Counts::default();
    let primitive = S::primitive(State(7, &counts));
    let zero_term = primitive.scaled(0.0);
    let state = S::try_sum([Ok(primitive.clone()), Ok(zero_term), Ok(primitive)]).unwrap();
    assert_eq!(
        coefficients(&state),
        [
            (7, Complex::new(1., 0.)),
            (7, Complex::new(0., 0.)),
            (7, Complex::new(1., 0.)),
        ]
    );
    assert_eq!(counts.actions.get(), 0);
    let op = O::<f64>::primitive(Operator(0, &counts));
    let sum = O::try_sum([Ok(op.clone()), Ok(op.scaled(0.0)), Ok(op)]).unwrap();
    let OperatorNode::Sum(parts) = sum.node() else {
        panic!("expected retained sum")
    };
    assert_eq!(parts.len(), 3);
    assert!(matches!(parts.as_slice()[1].node(), OperatorNode::Scale(_)));
    assert!(matches!(
        S::<f64>::try_sum([]).unwrap().node(),
        StateNode::Sum(Operands::Empty)
    ));
    assert!(matches!(
        O::<f64>::try_sum([]).unwrap().node(),
        OperatorNode::Sum(Operands::Empty)
    ));
}

#[test]
fn local_identity_trait_and_constructor_store_the_primitive() {
    struct Unit;
    struct Opaque;
    impl crate::Identity for Unit {
        fn identity() -> Self {
            Self
        }
    }
    fn identity<T: crate::Identity>() -> T {
        T::identity()
    }

    let node: OperatorNode<Unit, Opaque> = identity();
    assert!(matches!(node, OperatorNode::Primitive(_)));
    for op in [
        identity::<LocalOperator<Unit, Opaque>>(),
        LocalOperator::identity(),
        LocalOperator::product([]),
    ] {
        assert!(matches!(op.node(), OperatorNode::Primitive(_)));
    }
}

#[test]
fn term_iterators_preserve_zero_duplicates_and_delayed_actions() {
    let counts = Counts::default();
    let state = S::primitive(State(1, &counts));
    let pending = state.act(&O::primitive(Operator(1, &counts)));
    let terms = [(0.0, pending.clone()), (2.0, pending), (-1.0, state)];
    let sum = S::from_terms(terms.into_iter().map(|(coefficient, operand)| Term {
        coefficient: Complex::new(coefficient, 0.0),
        operand,
    }));
    assert_eq!(counts.actions.get(), 0);
    assert_eq!(
        coefficients(&sum.evaluate()),
        [(2, Complex::new(2.0, 0.0)), (1, Complex::new(-1.0, 0.0)),]
    );
    assert_eq!(counts.actions.get(), 1);
    assert!(coefficients(&S::from_terms([]).evaluate()).is_empty());
    let single = S::from_terms([Term {
        coefficient: Complex::new(3.0, 0.0),
        operand: S::primitive(State(4, &counts)),
    }]);
    assert_eq!(
        coefficients(&single.evaluate()),
        [(4, Complex::new(3.0, 0.0))]
    );
}

#[test]
fn collected_terms_share_primitive_payloads_across_reconstruction() {
    let counts = Counts::default();
    let source = S::<f64>::primitive(State(7, &counts));
    let StateNode::Primitive(original) = source.node() else {
        panic!("state leaf")
    };
    let terms = source.evaluated_terms();
    let (_, payload) = terms.values().next().unwrap();
    assert!(core::ptr::eq(original.as_ref(), payload));
    let rebuilt = (&source + S::zero()).evaluate();
    let StateNode::Primitive(shared) = rebuilt.node() else {
        panic!("rebuilt leaf")
    };
    assert!(Arc::ptr_eq(original, shared));
    drop(source);
    drop(terms);
    assert_eq!(counts.drops.get(), 0);
    drop(rebuilt);
    assert_eq!(counts.drops.get(), 1);
}

#[test]
fn compact_collection_reuses_the_operator_primitive() {
    #[derive(PartialEq)]
    struct Unit;
    impl crate::Product<f64> for Unit {
        type Term = Self;
        fn product(&self, _: &Self) -> LinearCombination<Self, f64> {
            LinearCombination::primitive(Unit)
        }
    }
    impl Adjoint<f64> for Unit {
        type Term = Self;
        fn adjoint(&self) -> LinearCombination<Self, f64> {
            LinearCombination::primitive(Unit)
        }
    }
    let source = LocalOperator::<Unit, f64>::primitive(Unit);
    let rebuilt = source.collect_terms_compact();
    let (OperatorNode::Primitive(a), OperatorNode::Primitive(b)) = (source.node(), rebuilt.node())
    else {
        panic!("primitive expected")
    };
    assert!(Arc::ptr_eq(a, b));
}
