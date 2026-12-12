use alloc::vec::Vec;
use core::ops::{Add, Mul, Neg};
use num_complex::Complex64;
use num_traits::{One, Zero};
use std::cell::RefCell;

use super::super::inner_product::contract;
use crate::{
    Act, Adjoint, Conjugate, Divide, ExpressionError, HilbertSpace as H, HomogeneousParity,
    Identity, InnerProduct, LinearCombination as Lc, LocalOperator, LocalState, Operator, Parity,
    ParityOperator, State, TensorKind, Trace,
};

#[derive(Default)]
struct Counts {
    comparisons: usize,
    inner: Vec<usize>,
    traces: Vec<Option<usize>>,
    adjoints: usize,
    add: usize,
    multiply: usize,
    conjugate: usize,
    divide: usize,
}
std::thread_local! { static COUNTS: RefCell<Counts> = RefCell::new(Counts::default()); }
fn reset() {
    COUNTS.with(|c| *c.borrow_mut() = Counts::default());
}

// The low-level contraction fixture also exercises equality-free coefficients.
#[derive(Clone)]
struct Scalar<const COMPARABLE: bool = false>(f64);
impl crate::coefficient::binary_scale::BinaryScale for Scalar<true> {}
impl PartialEq for Scalar<true> {
    fn eq(&self, rhs: &Self) -> bool {
        COUNTS.with(|c| c.borrow_mut().comparisons += 1);
        self.0 == rhs.0
    }
}
impl Neg for Scalar<true> {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
impl<const COMPARABLE: bool> From<f64> for Scalar<COMPARABLE> {
    fn from(v: f64) -> Self {
        Self(v)
    }
}
impl<const COMPARABLE: bool> Add for Scalar<COMPARABLE> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        COUNTS.with(|c| c.borrow_mut().add += 1);
        Self(self.0 + rhs.0)
    }
}
impl<const COMPARABLE: bool> Mul for Scalar<COMPARABLE> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        COUNTS.with(|c| {
            let mut c = c.borrow_mut();
            c.multiply = c.multiply.saturating_add(1);
        });
        Self(self.0 * rhs.0)
    }
}
impl<const COMPARABLE: bool> Zero for Scalar<COMPARABLE> {
    fn zero() -> Self {
        Self(0.0)
    }
    fn is_zero(&self) -> bool {
        self.0 == 0.0
    }
}
impl<const COMPARABLE: bool> One for Scalar<COMPARABLE> {
    fn one() -> Self {
        Self(1.0)
    }
}
impl<const COMPARABLE: bool> Conjugate for Scalar<COMPARABLE> {
    type Output = Self;
    fn conjugate(&self) -> Self {
        COUNTS.with(|c| c.borrow_mut().conjugate += 1);
        self.clone()
    }
}
impl<const COMPARABLE: bool> Divide for Scalar<COMPARABLE> {
    type Output = Self;
    fn divide(self, rhs: Self) -> Self {
        COUNTS.with(|c| c.borrow_mut().divide += 1);
        Self(self.0 / rhs.0)
    }
}

// Distinct natural primitives can describe overlapping states. No Clone or Eq.
struct Ket {
    label: u8,
    site: usize,
}
impl PartialEq for Ket {
    fn eq(&self, rhs: &Self) -> bool {
        self.label != 6 && self.label == rhs.label && self.site == rhs.site
    }
}
impl Ket {
    fn amplitudes(&self) -> [f64; 2] {
        match self.label {
            0 => [1.0, 0.0],
            1 => [0.0, 1.0],
            2 | 6 => [1.0, 1.0],
            3 => [1.0, -1.0],
            4 => [1e-100, 0.0],
            _ => [f64::NAN, 0.0],
        }
    }
}
impl<C: From<f64>> InnerProduct<C> for Ket {
    fn inner_product(&self, rhs: &Self) -> C {
        COUNTS.with(|c| c.borrow_mut().inner.push(self.site));
        let a = self.amplitudes();
        let b = rhs.amplitudes();
        C::from(a[0] * b[0] + a[1] * b[1])
    }
}
impl<C: From<f64>> Act<C> for Ket {
    type Operator = Op;
    type Term = Self;
    fn act(&self, op: &Op) -> Lc<Self, C> {
        let a = self.amplitudes();
        Lc::from_terms((0..2).map(|i| crate::Term {
            coefficient: C::from(op.matrix[i][0] * a[0] + op.matrix[i][1] * a[1]),
            operand: Self {
                label: i as u8,
                site: self.site,
            },
        }))
    }
}

// A homogeneous real 2x2 algebra without Clone or Dimension.
#[derive(PartialEq)]
struct Op {
    matrix: [[f64; 2]; 2],
    site: Option<usize>,
}
impl Identity for Op {
    fn identity() -> Self {
        Self {
            matrix: [[1.0, 0.0], [0.0, 1.0]],
            site: None,
        }
    }
}
impl HomogeneousParity for Op {
    fn parity(&self) -> Parity {
        if self.matrix[0][0] == 0.0 && self.matrix[1][1] == 0.0 {
            Parity::Odd
        } else {
            Parity::Even
        }
    }
}
impl ParityOperator for Op {
    fn parity_operator() -> Self {
        Self {
            matrix: [[1.0, 0.0], [0.0, -1.0]],
            site: None,
        }
    }
}
impl<C: From<f64>> Adjoint<C> for Op {
    type Term = Self;
    fn adjoint(&self) -> Lc<Self, C> {
        COUNTS.with(|c| c.borrow_mut().adjoints += 1);
        Lc::term(
            C::from(1.0),
            Self {
                matrix: core::array::from_fn(|i| core::array::from_fn(|j| self.matrix[j][i])),
                site: self.site,
            },
        )
    }
}
impl<C: From<f64>> crate::Product<C> for Op {
    type Term = Self;
    fn product(&self, rhs: &Self) -> Lc<Self, C> {
        Lc::term(
            C::from(1.0),
            Self {
                matrix: core::array::from_fn(|i| {
                    core::array::from_fn(|j| {
                        self.matrix[i][0] * rhs.matrix[0][j] + self.matrix[i][1] * rhs.matrix[1][j]
                    })
                }),
                site: self.site.or(rhs.site),
            },
        )
    }
}
impl<C: From<f64>> Trace<C> for Op {
    fn trace(&self) -> C {
        COUNTS.with(|c| c.borrow_mut().traces.push(self.site));
        C::from(self.matrix[0][0] + self.matrix[1][1])
    }
}
fn sites() -> Vec<H<u8>> {
    [9, 3, 7, 1].into_iter().map(H::factor).collect()
}
fn product<C>(labels: &[u8], sites: &[H<u8>], space: &H<u8>) -> State<u8, Ket, Op, C> {
    State::tensor_in(
        labels
            .iter()
            .zip(sites)
            .enumerate()
            .map(|(site, (label, factor))| {
                LocalState::primitive(Ket {
                    label: *label,
                    site,
                })
                .at(factor)
                .unwrap()
            }),
        space,
    )
    .unwrap()
}
fn operators<C>(zero: Option<usize>, sites: &[H<u8>], space: &H<u8>) -> Operator<u8, Op, C> {
    Operator::try_product(sites.iter().enumerate().map(|(i, f)| {
        LocalOperator::primitive(Op {
            matrix: if zero == Some(i) {
                [[0.0, 1.0], [-1.0, 0.0]]
            } else {
                [[0.0, 1.0], [1.0, 0.0]]
            },
            site: Some(i),
        })
        .at(f)
    }))
    .unwrap()
    .bind(space)
    .unwrap()
}

#[test]
fn action_products_skip_remaining_sums_and_preserve_outer_branches() {
    let flip = LocalOperator::primitive(Op {
        matrix: [[0.0, 1.0], [1.0, 0.0]],
        site: Some(0),
    });
    let kill = LocalOperator::primitive(Op {
        matrix: [[0.0, 0.0], [0.0, 1.0]],
        site: Some(1),
    });
    let later = LocalOperator::sum([flip.adjoint(), flip.adjoint()]);
    let local_product = LocalOperator::product([flip.adjoint(), later, kill.clone()]);
    let local = LocalState::primitive(Ket { label: 0, site: 1 });
    reset();
    let actual = local
        .act(&(&local_product + LocalOperator::<Op, f64>::identity()))
        .evaluate();
    assert_eq!(actual.inner_product(&local), 1.0);
    assert_eq!(actual.norm_squared(), 1.0);
    COUNTS.with(|c| assert_eq!(c.borrow().adjoints, 0));

    let factors = [H::factor(9u8), H::factor(3u8)];
    let spanning_sum =
        Operator::sum(factors.iter().map(|f| flip.adjoint().at(f).unwrap())).unwrap();
    let composite_product = Operator::product([
        flip.adjoint().at(&factors[0]).unwrap(),
        spanning_sum,
        kill.at(&factors[1]).unwrap(),
    ])
    .unwrap();
    let placed_product = local_product.at(&factors[1]).unwrap();
    for space in [
        H::tensor_all(factors.iter().cloned()).unwrap(),
        H::tensor_all_g(factors.iter().cloned()).unwrap(),
    ] {
        let input = product::<f64>(&[0, 0], &factors, &space);
        for branch in [&placed_product, &composite_product] {
            let operator = (branch + Operator::identity()).unwrap();
            reset();
            let actual = input.act(&operator).unwrap().evaluate().unwrap();
            assert_eq!(actual.inner_product(&input).unwrap(), 1.0);
            assert_eq!(actual.norm_squared().unwrap(), 1.0);
            COUNTS.with(|c| assert_eq!(c.borrow().adjoints, 0));
        }
        let outside = flip.adjoint().at(&H::factor(99)).unwrap();
        let invalid = (outside * kill.at(&factors[1]).unwrap()).unwrap();
        assert!(matches!(
            input.act(&invalid),
            Err(ExpressionError::MissingIndex)
        ));
    }
}

#[test]
fn action_products_apply_operands_in_order_with_and_without_adjoint() {
    let op = |matrix| LocalOperator::<Op, f64>::primitive(Op { matrix, site: None });
    // P1 X P0 takes |0> to |1>. Its adjoint takes |1> to |0>.
    let local_product = LocalOperator::product([
        op([[0.0, 0.0], [0.0, 1.0]]),
        op([[0.0, 1.0], [1.0, 0.0]]),
        op([[1.0, 0.0], [0.0, 0.0]]),
    ]);
    let factors = [H::factor(9u8), H::factor(3u8)];
    let graded = H::tensor_all_g(factors.iter().cloned()).unwrap();
    for (operator, input_label, output_label) in [
        (local_product.clone(), 0, 1),
        (local_product.adjoint(), 1, 0),
    ] {
        let input = LocalState::primitive(Ket {
            label: input_label,
            site: 1,
        });
        let expected = LocalState::primitive(Ket {
            label: output_label,
            site: 1,
        });
        let actual = input.act(&operator).evaluate();
        assert_eq!(actual.inner_product(&expected), 1.0);
        assert_eq!(actual.norm_squared(), 1.0);

        // The occupied first mode adds a minus sign to the odd X on the second.
        let input = product::<f64>(&[1, input_label], &factors, &graded);
        let expected = product::<f64>(&[1, output_label], &factors, &graded);
        let actual = input.act(&operator.at(&factors[1]).unwrap()).unwrap();
        assert_eq!(actual.inner_product(&expected).unwrap(), -1.0);
        assert_eq!(actual.norm_squared().unwrap(), 1.0);
    }
}

#[test]
fn state_products_stop_at_first_exact_zero_and_keep_nonzero_factors() {
    let factors = sites();
    let space = H::tensor_all(factors.iter().cloned()).unwrap();
    let a = product::<f64>(&[0, 0, 0, 0], &factors, &space);
    for zero in [None, Some(0), Some(2), Some(3)] {
        let labels: Vec<_> = (0..4).map(|i| u8::from(zero == Some(i))).collect();
        let b = product::<f64>(&labels, &factors, &space);
        reset();
        assert_eq!(
            a.inner_product(&b).unwrap(),
            if zero.is_some() { 0.0 } else { 1.0 }
        );
        COUNTS.with(|c| {
            assert_eq!(
                c.borrow().inner,
                (0..zero.map_or(4, |i| i + 1)).collect::<Vec<_>>()
            )
        });
    }
    // An underflowed running product stops too; a tiny nonzero one does not.
    for (labels, expected, calls) in [([4, 4, 0, 0], 0.0, 2), ([4, 0, 0, 0], 1e-200, 4)] {
        let b = product::<f64>(&labels, &factors, &space);
        reset();
        let value = b.inner_product(&b).unwrap();
        assert_eq!(value, expected);
        COUNTS.with(|c| assert_eq!(c.borrow().inner.len(), calls));
    }
    let nan = product::<f64>(&[5, 0, 0, 0], &factors, &space);
    reset();
    assert!(nan.inner_product(&a).unwrap().is_nan());
    COUNTS.with(|c| assert_eq!(c.borrow().inner.len(), 4));
}

#[test]
fn distinct_sum_weights_do_not_require_pairwise_search() {
    type C = Scalar<true>;
    let factors: Vec<_> = (0..8).map(H::factor).collect();
    let space = H::tensor_all(factors.iter().cloned()).unwrap();
    let op = LocalOperator::primitive(Op::identity())
        .at(&factors[0])
        .unwrap();
    for distinct in [false, true] {
        let n = 256;
        let sum = State::sum(
            (0..n).map(|i| {
                let labels: Vec<_> = (0..8).map(|j| ((i >> j) & 1) as u8).collect();
                product::<C>(&labels, &factors, &space).scaled(C::from(if distinct {
                    i as f64 + 2.
                } else {
                    2.
                }))
            }),
            &space,
        )
        .unwrap();
        for state in [sum.clone(), sum.act(&op).unwrap()] {
            reset();
            let evaluated = state.evaluate().unwrap();
            assert!(
                matches!(evaluated.expression.node(), crate::expression::composite::StateNode::Sum(terms) if terms.len() == n)
            );
            let comparisons = COUNTS.with(|c| c.borrow().comparisons);
            assert!(
                comparisons <= 16 * n,
                "{comparisons} comparisons for {n} terms"
            );
        }
    }
}

#[test]
fn matching_shapes_reuse_a_distinguishing_weight_position() {
    let factors: Vec<_> = (0..5).map(H::factor).collect();
    let space = H::tensor_all(factors.iter().cloned()).unwrap();
    let states: Vec<_> = (0..32)
        .map(|i| {
            let labels: Vec<_> = (0..5).map(|j| ((i >> j) & 1) as u8).collect();
            product::<Scalar<true>>(&labels, &factors, &space)
        })
        .collect();
    for position in [0, 16, 31] {
        let sums = (2..66).map(|weight| {
            let mut parts = states.clone();
            parts[position] = parts[position].scaled(Scalar::from(weight as f64));
            State::sum(parts, &space).unwrap()
        });
        let state = State::sum(sums, &space).unwrap();
        reset();
        let result = state.evaluate().unwrap();
        let comparisons = COUNTS.with(|c| c.borrow().comparisons);
        assert!(
            comparisons < 10_000,
            "{comparisons} comparisons at position {position}"
        );
        assert!(
            matches!(result.expression.node(), crate::expression::composite::StateNode::Sum(terms) if terms.len() == 32)
        );
    }
}

#[test]
fn local_action_reuses_untouched_tensor_children() {
    use crate::expression::composite::StateNode;
    let factors = sites();
    let space = H::tensor_all(factors.iter().cloned()).unwrap();
    let input = product::<f64>(&[0, 1, 0, 1], &factors, &space);
    let flip = LocalOperator::primitive(Op {
        matrix: [[0., 1.], [1., 0.]],
        site: Some(1),
    })
    .at(&factors[1])
    .unwrap();
    let result = input.act(&flip).unwrap().evaluate().unwrap();
    let (StateNode::Tensor(before), StateNode::Tensor(after)) =
        (input.expression.node(), result.expression.node())
    else {
        panic!("expected flat tensors")
    };
    assert_eq!(after.len(), 4);
    for (i, (a, b)) in before.iter().zip(after.iter()).enumerate() {
        assert_eq!(a.shares_node_with(b), i != 1);
    }
}

#[test]
fn coefficient_only_local_action_keeps_the_tensor_shape() {
    use crate::expression::composite::StateNode;

    let factors = sites();
    let space = H::tensor_all(factors.iter().cloned()).unwrap();
    let input = product::<f64>(&[0, 1, 0, 1], &factors, &space);
    let scale = LocalOperator::primitive(Op {
        matrix: [[2.0, 0.0], [0.0, 2.0]],
        site: Some(1),
    })
    .at(&factors[1])
    .unwrap();
    let actual = input.scaled(3.0).act(&scale).unwrap().evaluate().unwrap();
    let StateNode::Scale(scaled) = actual.expression.node() else {
        panic!("scaled tensor");
    };
    assert_eq!(scaled.coefficient, 6.0);
    assert!(scaled.operand.shares_node_with(&input.expression));
}

#[test]
fn local_action_on_tensor_of_sums_preserves_prefix_sign_and_splices_collapsed_block() {
    use crate::expression::composite::StateNode;

    let f = sites();
    for (kind, parity_sign) in [(TensorKind::Ordinary, 1.0), (TensorKind::Graded, -1.0)] {
        let left = H::tensor_all_with(kind, f[..2].iter().cloned()).unwrap();
        let right = H::tensor_all_with(kind, f[2..].iter().cloned()).unwrap();
        let space = left.tensor_with(kind, &right).unwrap();
        let prefix = State::sum(
            [
                product::<f64>(&[1, 0], &f[..2], &left),
                product(&[0, 1], &f[..2], &left).scaled(2.0),
            ],
            &left,
        )
        .unwrap();
        let block = State::sum(
            [
                product::<f64>(&[0, 1], &f[2..], &right),
                product(&[1, 0], &f[2..], &right).scaled(3.0),
            ],
            &right,
        )
        .unwrap();
        let state = State::tensor_in([prefix.clone(), block], &space).unwrap();
        let op = LocalOperator::primitive(Op {
            matrix: [[0.0, 1.0], [0.0, 0.0]],
            site: Some(2),
        })
        .at(&f[2])
        .unwrap();
        let actual = state.act(&op).unwrap().evaluate().unwrap();
        let expected = State::tensor_in([prefix, product(&[0, 0], &f[2..], &right)], &space)
            .unwrap()
            .scaled(parity_sign * 3.0);
        assert_eq!(actual.inner_product(&expected).unwrap(), 45.0);
        assert_eq!(actual.norm_squared().unwrap(), 45.0);
        let StateNode::Scale(scale) = actual.expression.node() else {
            panic!("scaled product");
        };
        let StateNode::Tensor(children) = scale.operand.node() else {
            panic!("tensor with promoted local factors");
        };
        assert_eq!(children.len(), 3);
        assert!(matches!(children.as_slice()[0].node(), StateNode::Sum(_)));
    }
}

#[test]
fn sum_branches_continue_through_zero_terms_and_zero_partial_sums() {
    let f = sites();
    let pair = f[0].tensor(&f[1]).unwrap();
    let space = pair.tensor(&f[2]).unwrap();
    let rhs = product::<f64>(&[0, 0, 0], &f[..3], &space);
    let tail = LocalState::<Ket, Op, f64>::primitive(Ket { label: 0, site: 2 })
        .at(&f[2])
        .unwrap();
    // Overlaps with |00> are 1,-1,1. All shapes survive state collection.
    let parts = [(2, 1.0), (0, -1.0), (3, 1.0)]
        .map(|(label, c)| product::<f64>(&[label, 0], &f[..2], &pair).scaled(c));
    let sum = State::sum(parts, &pair).unwrap();
    let lhs = State::tensor_in([sum, tail.clone()], &space).unwrap();
    reset();
    assert_eq!(lhs.inner_product(&rhs).unwrap(), 1.0);
    COUNTS.with(|c| assert_eq!(c.borrow().inner, [0, 1, 0, 1, 0, 1, 2]));
    let sum = State::sum(
        [
            product::<f64>(&[2, 0], &f[..2], &pair),
            product::<f64>(&[0, 0], &f[..2], &pair).scaled(-1.0),
        ],
        &pair,
    )
    .unwrap();
    let lhs = State::tensor_in([sum, tail.clone()], &space).unwrap();
    reset();
    assert_eq!(lhs.inner_product(&rhs).unwrap(), 0.0);
    COUNTS.with(|c| assert_eq!(c.borrow().inner, [0, 1, 0, 1]));
    // The first pair vanishes at its first local factor, but the next pair runs.
    let lhs = State::sum(
        [product::<f64>(&[1, 0, 0], &f[..3], &space), rhs.clone()],
        &space,
    )
    .unwrap();
    reset();
    assert_eq!(lhs.inner_product(&rhs).unwrap(), 1.0);
    COUNTS.with(|c| assert_eq!(c.borrow().inner, [0, 0, 1, 2]));
}

#[test]
fn matching_nested_sums_use_symmetry_with_distinct_outer_scales() {
    let f = sites();
    let pair = f[0].tensor(&f[1]).unwrap();
    let space = pair.tensor(&f[2]).unwrap();
    let state = |c: Complex64, tail, scale| {
        let block = State::sum(
            [
                product::<Complex64>(&[0, 0], &f[..2], &pair),
                product::<Complex64>(&[2, 0], &f[..2], &pair).scaled(c),
            ],
            &pair,
        )
        .unwrap()
        .scaled(scale);
        let tail = LocalState::primitive(Ket {
            label: tail,
            site: 2,
        })
        .at(&f[2])
        .unwrap();
        State::tensor_in([block, tail], &space).unwrap()
    };
    let c = Complex64::new(0.5, 1.0);
    let lhs = state(c, 0, Complex64::new(2.0, 1.0));
    let rhs = state(c, 2, Complex64::new(-1.0, 2.0));

    reset();
    // The two-site block has amplitudes (1+c, c) on its nonzero coordinates.
    // The tail overlap is 1 and the outer scalar contribution is 5i.
    assert_eq!(lhs.inner_product(&rhs).unwrap(), Complex64::new(0.0, 22.5));
    COUNTS.with(|c| assert_eq!(c.borrow().inner, [0, 1, 0, 1, 0, 1, 2]));

    reset();
    let rhs = state(c.conj(), 2, Complex64::new(-1.0, 2.0));
    assert_eq!(lhs.inner_product(&rhs).unwrap(), Complex64::new(20.0, 2.5));
    COUNTS.with(|c| assert_eq!(c.borrow().inner, [0, 1, 0, 1, 0, 1, 0, 1, 2]));
}

#[test]
fn shared_nonreflexive_shapes_contract_all_pairs() {
    let f = sites();
    let space = f[0].tensor(&f[1]).unwrap();
    let run = |label, coefficient| {
        let sum = State::sum(
            [
                product::<f64>(&[0, 0], &f[..2], &space),
                product::<f64>(&[label, 0], &f[..2], &space).scaled(coefficient),
            ],
            &space,
        )
        .unwrap();
        reset();
        let result = sum.inner_product(&sum).unwrap();
        COUNTS.with(|c| assert_eq!(c.borrow().inner, [0, 1, 0, 1, 0, 1, 0, 1]));
        result
    };
    assert_eq!(run(6, 1.0), 5.0);
    assert!(run(2, f64::NAN).is_nan());
}

#[test]
fn zero_contractions_skip_remaining_arithmetic_without_coefficient_equality() {
    let f = sites();
    let space = H::tensor_all(f.iter().cloned()).unwrap();
    let a = product::<Scalar>(&[0, 0, 0, 0], &f, &space).scaled(Scalar(42.0));
    let b = product::<Scalar>(&[1, 0, 0, 0], &f, &space);
    reset();
    assert_eq!(contract(&a.expression, &b.expression).0, 0.0);
    COUNTS.with(|c| {
        let c = c.borrow();
        assert_eq!(c.inner, [0]);
        assert_eq!((c.multiply, c.conjugate), (0, 0));
    });
    let a =
        LocalState::<Ket, Op, Scalar>::primitive(Ket { label: 0, site: 0 }).scaled(Scalar(42.0));
    let b = LocalState::primitive(Ket { label: 1, site: 0 }).scaled(Scalar(17.0));
    reset();
    assert_eq!(a.evaluated_inner_product(&b).0, 0.0);
    COUNTS.with(|c| {
        let c = c.borrow();
        assert_eq!(c.inner, [0]);
        assert_eq!((c.multiply, c.conjugate), (0, 0));
    });
    let b = LocalState::primitive(Ket { label: 4, site: 0 }).scaled(Scalar(1e-300));
    reset();
    assert_eq!(a.evaluated_inner_product(&b).0, 0.0);
    COUNTS.with(|c| assert_eq!(c.borrow().conjugate, 0));
    let a = product::<Scalar>(&[0], &f[..1], &f[0]);
    let sum = State::sum([a.clone(), a], &f[0]).unwrap();
    let b = product::<Scalar>(&[1], &f[..1], &f[0]);
    reset();
    assert_eq!(contract(&sum.expression, &b.expression).0, 0.0);
    COUNTS.with(|c| {
        let c = c.borrow();
        assert_eq!(c.inner, [0, 0]);
        assert_eq!(c.add, 0);
    });
    let a = product::<Scalar>(&[0, 0, 0, 0], &f, &space).scaled(Scalar(0.0));
    reset();
    assert_eq!(contract(&a.expression, &a.expression).0, 0.0);
    COUNTS.with(|c| assert!(c.borrow().inner.is_empty()));
}

#[test]
fn hs_stops_local_traces_and_does_not_divide_zero_traces() {
    let f = sites();
    for kind in [crate::TensorKind::Ordinary, crate::TensorKind::Graded] {
        let space = H::tensor_all_with(kind, f.iter().cloned()).unwrap();
        let a = operators::<Scalar<true>>(None, &f, &space);
        for zero in [None, Some(0), Some(2), Some(3)] {
            let b = operators::<Scalar<true>>(zero, &f, &space);
            reset();
            let value = a.hs_inner_product(&b).unwrap();
            assert_eq!(value.0, if zero.is_some() { 0.0 } else { 1.0 });
            COUNTS.with(|c| {
                let c = c.borrow();
                assert_eq!(
                    c.traces.iter().filter_map(|i| *i).collect::<Vec<_>>(),
                    (0..zero.map_or(4, |i| i + 1)).collect::<Vec<_>>()
                );
                assert_eq!(c.divide, zero.unwrap_or(4));
            });
        }
    }
}

#[test]
fn graded_parity_rejects_before_calling_primitive_traces() {
    let f = sites();
    let space = H::tensor_all_g(f.iter().cloned()).unwrap();
    let odd = LocalOperator::<Op, Scalar<true>>::primitive(Op {
        matrix: [[0.0, 1.0], [1.0, 0.0]],
        site: Some(1),
    })
    .at(&f[1])
    .unwrap();
    let even = LocalOperator::<Op, Scalar<true>>::primitive(Op {
        matrix: [[1.0, 0.0], [0.0, 0.0]],
        site: Some(1),
    })
    .at(&f[1])
    .unwrap();
    reset();
    assert_eq!(odd.trace_in(&space).unwrap().0, 0.0);
    COUNTS.with(|c| assert!(c.borrow().traces.is_empty()));
    reset();
    assert_eq!(odd.hs_inner_product_in(&even, &space).unwrap().0, 0.0);
    COUNTS.with(|c| {
        let c = c.borrow();
        assert_eq!(c.traces, [None]); // Only Tr(I) for normalization.
        assert_eq!(c.divide, 0);
    });
}

#[test]
fn sums_keep_shared_interior_operator_blocks_factored() {
    let factors: Vec<_> = (0..12u8).rev().map(H::factor).collect();
    let local = LocalOperator::<Op, Scalar<true>>::sum([
        LocalOperator::primitive(Op {
            matrix: [[1.0, 0.0], [0.0, 0.0]],
            site: None,
        }),
        LocalOperator::primitive(Op {
            matrix: [[0.0, 0.0], [0.0, 1.0]],
            site: None,
        }),
    ]);
    let common = Operator::try_product(factors[1..11].iter().map(|f| local.at(f))).unwrap();
    let left = local.at(&factors[0]).unwrap();
    let right = local.at(&factors[11]).unwrap();
    let sum = ((left * &common).unwrap() + (common * right).unwrap()).unwrap();
    for kind in [TensorKind::Ordinary, TensorKind::Graded] {
        let space = H::tensor_all_with(kind, factors.iter().cloned()).unwrap();
        reset();
        let collected = sum.collect_terms_in(&space).unwrap();
        // Expanding a single addend would multiply coefficients for 2^11 products.
        COUNTS.with(|c| assert!(c.borrow().multiply < 256));
        for operator in [&sum, &collected] {
            reset();
            assert_eq!(operator.trace_in(&space).unwrap().0, 8192.0);
            COUNTS.with(|c| assert!(c.borrow().multiply < 256));
        }
    }
}

#[test]
fn trace_and_hs_sums_keep_other_branches_and_original_space_checks() {
    let f = sites();
    let space = H::tensor_all(f.iter().cloned()).unwrap();
    let zero = operators::<f64>(None, &f, &space); // Each X has zero trace.
    let identity = Operator::<u8, Op, f64>::identity().bind(&space).unwrap();
    let sum = Operator::sum([
        zero,
        identity.clone(),
        identity.scaled(-1.0),
        identity.clone(),
    ])
    .unwrap();
    reset();
    assert_eq!(sum.trace().unwrap(), 16.0);
    COUNTS.with(|c| assert_eq!(c.borrow().traces, [Some(0), None]));
    assert_eq!(identity.hs_inner_product(&sum).unwrap(), 1.0);
    let local = LocalOperator::<Op, Scalar>::sum([
        LocalOperator::primitive(Op {
            matrix: [[0.0, 1.0], [1.0, 0.0]],
            site: Some(0),
        }),
        LocalOperator::identity(),
    ]);
    reset();
    assert_eq!(local.trace().0, 2.0);
    let outside = H::factor(99);
    let invalid = (Operator::<u8, Op, f64>::zero()
        * LocalOperator::identity().at(&outside).unwrap())
    .unwrap();
    reset();
    assert!(matches!(
        invalid.trace_in(&space),
        Err(ExpressionError::MissingIndex)
    ));
    assert!(identity.hs_inner_product_in(&invalid, &space).is_err());
    COUNTS.with(|c| assert!(c.borrow().traces.is_empty()));
    let state = product::<f64>(&[0, 0, 0, 0], &f, &space);
    let other = State::<u8, Ket, Op, f64>::zero(&outside);
    assert!(state.inner_product(&other).is_err());
}

#[test]
fn deep_action_free_contraction_and_destruction_use_work_stacks() {
    std::thread::Builder::new()
        .stack_size(128 * 1024)
        .spawn(|| {
            use crate::expression::composite::{StateExpr, StateNode};
            let factor = H::factor(0u8);
            let local = LocalState::<Ket, Op, f64>::primitive(Ket { label: 0, site: 0 })
                .at(&factor)
                .unwrap();
            let unit = State::<u8, Ket, Op, f64>::unit().expression.scaled(0.5);
            let scalar = StateExpr::sum([unit.clone(), unit].into_iter().collect());
            // Retain action-free source syntax here: public evaluate would collect
            // these unit-space sums. This directly stresses the contraction stack.
            let mut expression = local.expression.clone();
            for _ in 0..20_000 {
                expression = StateExpr::new(StateNode::Tensor(
                    [expression, scalar.clone()].into_iter().collect(),
                ));
            }
            assert_eq!(contract(&expression, &expression), 1.0);
            drop(expression);
        })
        .unwrap()
        .join()
        .unwrap();
}
