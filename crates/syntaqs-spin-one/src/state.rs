//! Spin-1 states and direct operator action in the orthonormal Sz basis.

use crate::{
    SpinOneOperator,
    coefficient::{inverse_sqrt_three, sqrt_two, two},
};
use num_complex::Complex;
use num_traits::{Float, One, Zero};
use syntaqs_core::{
    algebra::Act, algebra::InnerProduct, expression::parts::linear_combination::LinearCombination,
    space::Dimension, space::DimensionOverflow,
};

/// The Sz eigenstates in the order `Plus, Zero, Minus`.
/// Display writes `+1`, `0` or `-1`; state expressions add ket markers and indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpinOneState {
    /// Magnetic quantum number +1.
    Plus,
    /// Magnetic quantum number 0; a normalized state, not a zero vector.
    Zero,
    /// Magnetic quantum number -1.
    Minus,
}

impl core::fmt::Display for SpinOneState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Plus => "+1",
            Self::Zero => "0",
            Self::Minus => "-1",
        })
    }
}

impl<C: Zero + One> InnerProduct<C> for SpinOneState {
    fn inner_product(&self, rhs: &Self) -> C {
        if self == rhs { C::one() } else { C::zero() }
    }
}

impl<R: Float> Act<Complex<R>> for SpinOneState {
    type Operator = SpinOneOperator;
    type Term = Self;
    fn act(&self, operator: &SpinOneOperator) -> LinearCombination<Self, Complex<R>> {
        use LinearCombination as Lc;
        use SpinOneOperator::*;
        use SpinOneState::*;
        let real = |value| Complex::new(value, R::zero());
        let imaginary = |value| Complex::new(R::zero(), value);
        let half_sqrt_two = || sqrt_two::<R>() / two::<R>();
        match (*operator, *self) {
            (I, state) => Lc::primitive(state),
            (Q0, state @ (Plus | Minus)) => Lc::term(real(inverse_sqrt_three::<R>()), state),
            (Sz, Plus) | (Dxy, Minus) => Lc::primitive(Plus),
            (Sz, Minus) => Lc::term(real(-R::one()), Minus),
            (Dxy, Plus) => Lc::primitive(Minus),
            (Q0, Zero) => Lc::term(real(-two::<R>() * inverse_sqrt_three::<R>()), Zero),
            (Sp, Zero) | (Q1p, Zero) => Lc::term(real(sqrt_two()), Plus),
            (Sp, Minus) | (Sm, Plus) | (Q1m, Plus) => Lc::term(real(sqrt_two()), Zero),
            (Sm, Zero) => Lc::term(real(sqrt_two()), Minus),
            (Q1p, Minus) => Lc::term(real(-sqrt_two::<R>()), Zero),
            (Q1m, Zero) => Lc::term(real(-sqrt_two::<R>()), Minus),
            (Sx, Plus | Minus) | (Qzx, Plus) => Lc::term(real(half_sqrt_two()), Zero),
            (Qzx, Minus) => Lc::term(real(-half_sqrt_two()), Zero),
            (Sx, Zero) => {
                Lc::term(real(half_sqrt_two()), Plus) + Lc::term(real(half_sqrt_two()), Minus)
            }
            (Qzx, Zero) => {
                Lc::term(real(half_sqrt_two()), Plus) + Lc::term(real(-half_sqrt_two()), Minus)
            }
            (Sy, Plus) | (Qyz, Plus | Minus) => Lc::term(imaginary(half_sqrt_two()), Zero),
            (Sy, Minus) => Lc::term(imaginary(-half_sqrt_two()), Zero),
            (Sy, Zero) => {
                Lc::term(imaginary(-half_sqrt_two()), Plus)
                    + Lc::term(imaginary(half_sqrt_two()), Minus)
            }
            (Qyz, Zero) => {
                Lc::term(imaginary(-half_sqrt_two()), Plus)
                    + Lc::term(imaginary(-half_sqrt_two()), Minus)
            }
            (Qxy, Plus) => Lc::term(imaginary(R::one()), Minus),
            (Qxy, Minus) => Lc::term(imaginary(-R::one()), Plus),
            (Q2p, Minus) => Lc::term(real(two::<R>()), Plus),
            (Q2m, Plus) => Lc::term(real(two::<R>()), Minus),
            (Sz | Dxy | Qxy, Zero)
            | (Sp | Q1p, Plus)
            | (Sm | Q1m, Minus)
            | (Q2p, Plus | Zero)
            | (Q2m, Zero | Minus) => Lc::zero(),
        }
    }
}

impl Dimension for SpinOneState {
    fn dim() -> Result<core::num::NonZeroUsize, DimensionOverflow> {
        Ok(core::num::NonZeroUsize::new(3).unwrap())
    }
}
impl syntaqs_core::algebra::HomogeneousParity for SpinOneState {
    fn parity(&self) -> syntaqs_core::algebra::Parity {
        syntaqs_core::algebra::Parity::Even
    }
}
