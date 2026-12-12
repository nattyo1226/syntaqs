//! Shared three-level algebra and independent matrix reference for tests.

use std::{fmt::Debug, num::NonZeroUsize, ops::Neg};

use num_complex::Complex;
use num_traits::{FromPrimitive, Num, ToPrimitive};
use syntaqs_core::{
    algebra::Act,
    algebra::Adjoint,
    algebra::Identity,
    algebra::InnerProduct,
    algebra::Product,
    algebra::Trace,
    basis::{Basis, BasisElements},
    expression::parts::linear_combination::LinearCombination,
    expression::parts::linear_combination::Term,
    space::Dimension,
    space::DimensionOverflow,
};

pub trait Real:
    syntaqs_core::coefficient::binary_scale::BinaryScale
    + Num
    + Copy
    + PartialOrd
    + Neg<Output = Self>
    + Debug
    + FromPrimitive
    + ToPrimitive
{
    const TOLERANCE: f64;
}
impl Real for f32 {
    const TOLERANCE: f64 = 2e-5;
}
impl Real for f64 {
    const TOLERANCE: f64 = 1e-12;
}

pub fn c<T: Real>(re: f64, im: f64) -> Complex<T> {
    Complex::new(T::from_f64(re).unwrap(), T::from_f64(im).unwrap())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Axis {
    A,
    B,
    C,
}
pub const AXES: [Axis; 3] = [Axis::A, Axis::B, Axis::C];
impl Axis {
    pub fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
            Self::C => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ket {
    Unit(Axis),
    Sum,   // |0> + |1>, dependent on the canonical primitives
    Phase, // |0> + i|1>
}

pub const KETS: [Ket; 5] = [
    Ket::Unit(Axis::A),
    Ket::Unit(Axis::B),
    Ket::Unit(Axis::C),
    Ket::Sum,
    Ket::Phase,
];

impl Ket {
    pub fn coordinates<T: Real>(self) -> [Complex<T>; 3] {
        let mut result = [c(0.0, 0.0); 3];
        match self {
            Self::Unit(axis) => result[axis.index()] = c(1.0, 0.0),
            Self::Sum => {
                result[0] = c(1.0, 0.0);
                result[1] = c(1.0, 0.0);
            }
            Self::Phase => {
                result[0] = c(1.0, 0.0);
                result[1] = c(0.0, 1.0);
            }
        }
        result
    }
}

impl<T: Real> InnerProduct<Complex<T>> for Ket {
    fn inner_product(&self, rhs: &Self) -> Complex<T> {
        dot(self.coordinates(), rhs.coordinates())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Operator {
    Unit(Axis, Axis),
    Identity, // A dependent primitive, outside the matrix-unit basis.
}

impl<T: Real> Product<Complex<T>> for Operator {
    type Term = Self;
    fn product(&self, rhs: &Self) -> LinearCombination<Self, Complex<T>> {
        match (*self, *rhs) {
            (Self::Identity, op) | (op, Self::Identity) => LinearCombination::primitive(op),
            (Self::Unit(i, j), Self::Unit(k, l)) if j == k => {
                LinearCombination::primitive(Self::Unit(i, l))
            }
            _ => LinearCombination::zero(),
        }
    }
}

impl<T: Real> Act<Complex<T>> for Ket {
    type Operator = Operator;
    type Term = Self;
    fn act(&self, operator: &Operator) -> LinearCombination<Self, Complex<T>> {
        match *operator {
            Operator::Identity => LinearCombination::primitive(*self),
            Operator::Unit(i, j) => {
                LinearCombination::term(self.coordinates::<T>()[j.index()], Self::Unit(i))
            }
        }
    }
}

impl<T: Real> Adjoint<Complex<T>> for Operator {
    type Term = Self;
    fn adjoint(&self) -> LinearCombination<Self, Complex<T>> {
        LinearCombination::primitive(match *self {
            Self::Unit(i, j) => Self::Unit(j, i),
            Self::Identity => Self::Identity,
        })
    }
}

impl<T: Real> Trace<Complex<T>> for Operator {
    fn trace(&self) -> Complex<T> {
        match *self {
            Self::Identity => c(3.0, 0.0),
            Self::Unit(i, j) => c(if i == j { 1.0 } else { 0.0 }, 0.0),
        }
    }
}

impl Identity for Operator {
    fn identity() -> Self {
        Self::Identity
    }
}

pub struct Canonical;
impl BasisElements<Ket> for Canonical {
    fn index(&self, primitive: &Ket) -> Option<usize> {
        match primitive {
            Ket::Unit(i) => Some(i.index()),
            _ => None,
        }
    }

    fn element(&self, index: usize) -> Option<Ket> {
        AXES.get(index).copied().map(Ket::Unit)
    }
}

impl<T: Real> Basis<Ket, Complex<T>> for Canonical {
    fn expand_indices(&self, primitive: &Ket) -> LinearCombination<usize, Complex<T>> {
        LinearCombination::from_terms(primitive.coordinates::<T>().into_iter().enumerate().map(
            |(operand, coefficient)| Term {
                coefficient,
                operand,
            },
        ))
    }
}

pub struct NonOrthogonal;
impl BasisElements<Ket> for NonOrthogonal {
    fn index(&self, primitive: &Ket) -> Option<usize> {
        match primitive {
            Ket::Unit(Axis::A) => Some(0),
            Ket::Sum => Some(1),
            Ket::Unit(Axis::C) => Some(2),
            _ => None,
        }
    }

    fn element(&self, index: usize) -> Option<Ket> {
        [Ket::Unit(Axis::A), Ket::Sum, Ket::Unit(Axis::C)]
            .get(index)
            .copied()
    }
}

impl<T: Real> Basis<Ket, Complex<T>> for NonOrthogonal {
    fn expand_indices(&self, primitive: &Ket) -> LinearCombination<usize, Complex<T>> {
        let [a, b, d] = primitive.coordinates::<T>();
        LinearCombination::from_terms([
            Term {
                coefficient: a - b,
                operand: 0,
            },
            Term {
                coefficient: b,
                operand: 1,
            },
            Term {
                coefficient: d,
                operand: 2,
            },
        ])
    }
}

pub struct MatrixUnits;
impl BasisElements<Operator> for MatrixUnits {
    fn index(&self, primitive: &Operator) -> Option<usize> {
        match primitive {
            Operator::Unit(i, j) => Some(i.index() * 3 + j.index()),
            _ => None,
        }
    }

    fn element(&self, index: usize) -> Option<Operator> {
        Some(Operator::Unit(*AXES.get(index / 3)?, AXES[index % 3]))
    }
}

impl<T: Real> Basis<Operator, Complex<T>> for MatrixUnits {
    fn expand_indices(&self, primitive: &Operator) -> LinearCombination<usize, Complex<T>> {
        match primitive {
            Operator::Identity => LinearCombination::from_terms(AXES.map(|i| Term {
                coefficient: c(1.0, 0.0),
                operand: i.index() * 4,
            })),
            _ => LinearCombination::primitive(self.index(primitive).unwrap()),
        }
    }
}

pub type Vector<T> = [Complex<T>; 3];
pub type Matrix<T> = [[Complex<T>; 3]; 3];

pub fn dot<T: Real>(x: Vector<T>, y: Vector<T>) -> Complex<T> {
    x.into_iter()
        .zip(y)
        .fold(c(0.0, 0.0), |sum, (a, b)| sum + a.conj() * b)
}

// Matrix reference computations are independent of the delta-based local rules.
pub fn matrix<T: Real>(op: Operator) -> Matrix<T> {
    let mut result = [[c(0.0, 0.0); 3]; 3];
    match op {
        Operator::Unit(i, j) => result[i.index()][j.index()] = c(1.0, 0.0),
        Operator::Identity => {
            for (i, row) in result.iter_mut().enumerate() {
                row[i] = c(1.0, 0.0);
            }
        }
    }
    result
}

pub fn matmul<T: Real>(a: Matrix<T>, b: Matrix<T>) -> Matrix<T> {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..3).fold(c(0.0, 0.0), |sum, k| sum + a[i][k] * b[k][j]))
    })
}

pub fn matvec<T: Real>(a: Matrix<T>, x: Vector<T>) -> Vector<T> {
    a.map(|row| {
        row.into_iter()
            .zip(x)
            .fold(c(0.0, 0.0), |sum, (a, x)| sum + a * x)
    })
}

pub fn operator_value<T: Real>(sum: &LinearCombination<Operator, Complex<T>>) -> Matrix<T> {
    let mut result = [[c(0.0, 0.0); 3]; 3];
    for term in sum {
        let m = matrix(term.operand);
        for i in 0..3 {
            for j in 0..3 {
                result[i][j] = result[i][j] + term.coefficient * m[i][j];
            }
        }
    }
    result
}

pub fn state_value<T: Real>(sum: &LinearCombination<Ket, Complex<T>>) -> Vector<T> {
    let mut result = [c(0.0, 0.0); 3];
    for term in sum {
        for (i, value) in term.operand.coordinates::<T>().into_iter().enumerate() {
            result[i] = result[i] + term.coefficient * value;
        }
    }
    result
}

pub fn product<T: Real>(
    a: &LinearCombination<Operator, Complex<T>>,
    b: &LinearCombination<Operator, Complex<T>>,
) -> LinearCombination<Operator, Complex<T>> {
    LinearCombination::from_terms(a.terms().flat_map(|left| {
        b.terms().flat_map(move |right| {
            left.operand.product(&right.operand).into_iter().map(
                move |term: Term<Operator, Complex<T>>| Term {
                    coefficient: left.coefficient * right.coefficient * term.coefficient,
                    operand: term.operand,
                },
            )
        })
    }))
}

pub fn action<T: Real>(a: &LinearCombination<Operator, Complex<T>>, state: &Ket) -> Vector<T> {
    state_value(&LinearCombination::from_terms(a.terms().flat_map(|t| {
        state.act(&t.operand).scaled(t.coefficient).into_iter()
    })))
}

// Evaluation requests action explicitly, independently of metadata.
pub fn act_primitive<S, O, T>(state: &S, operator: &O) -> LinearCombination<S, Complex<T>>
where
    S: Act<Complex<T>, Operator = O, Term = S>,
{
    state.act(operator)
}

pub fn inner<T: Real>(
    a: &LinearCombination<Ket, Complex<T>>,
    b: &LinearCombination<Ket, Complex<T>>,
) -> Complex<T> {
    let mut result = c(0.0, 0.0);
    for x in a {
        for y in b {
            result =
                result + x.coefficient.conj() * y.coefficient * x.operand.inner_product(&y.operand);
        }
    }
    result
}

pub fn assert_complex<T: Real>(actual: Complex<T>, expected: Complex<T>) {
    for (actual, expected) in [(actual.re, expected.re), (actual.im, expected.im)] {
        let actual = actual.to_f64().unwrap();
        let expected = expected.to_f64().unwrap();
        assert!(
            (actual - expected).abs() <= T::TOLERANCE * (1.0 + expected.abs()),
            "{actual} != {expected}"
        );
    }
}
pub fn assert_vector<T: Real>(actual: Vector<T>, expected: Vector<T>) {
    for (a, b) in actual.into_iter().zip(expected) {
        assert_complex(a, b);
    }
}
pub fn assert_matrix<T: Real>(actual: Matrix<T>, expected: Matrix<T>) {
    for (a, b) in actual.into_iter().zip(expected) {
        assert_vector(a, b);
    }
}

impl Dimension for Ket {
    fn dim() -> Result<NonZeroUsize, DimensionOverflow> {
        Ok(NonZeroUsize::new(3).unwrap())
    }
}
impl Dimension for Operator {
    fn dim() -> Result<NonZeroUsize, DimensionOverflow> {
        Ok(NonZeroUsize::new(9).unwrap())
    }
}

impl syntaqs_core::algebra::HomogeneousParity for Ket {
    fn parity(&self) -> syntaqs_core::algebra::Parity {
        syntaqs_core::algebra::Parity::Even
    }
}
impl syntaqs_core::algebra::HomogeneousParity for Operator {
    fn parity(&self) -> syntaqs_core::algebra::Parity {
        syntaqs_core::algebra::Parity::Even
    }
}
impl syntaqs_core::algebra::ParityOperator for Operator {
    fn parity_operator() -> Self {
        Self::identity()
    }
}
