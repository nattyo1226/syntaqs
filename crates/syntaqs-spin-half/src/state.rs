//! Spin-1/2 states, their orthonormal inner product, and operator actions.

use core::ops::{Add, Div, Neg};

use num_traits::{One, Zero};
use syntaqs_core::{
    algebra::Act, algebra::InnerProduct, coefficient::ImaginaryUnit,
    expression::parts::linear_combination::LinearCombination, space::Dimension,
    space::DimensionOverflow,
};

use crate::{
    SpinHalfOperator,
    coefficient::{half, imaginary},
};

/// The eigenstates of `Sz`, independent of coefficient precision.
/// Display writes `up` or `down`. State expressions add ket markers and indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpinHalfState {
    /// The state with `Sz` eigenvalue `+1/2`, first in the state basis.
    Up,
    /// The state with `Sz` eigenvalue `-1/2`, second in the state basis.
    Down,
}

impl core::fmt::Display for SpinHalfState {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Up => "up",
            Self::Down => "down",
        })
    }
}

impl<C: Zero + One> InnerProduct<C> for SpinHalfState {
    fn inner_product(&self, rhs: &Self) -> C {
        if self == rhs { C::one() } else { C::zero() }
    }
}

impl<C> Act<C> for SpinHalfState
where
    C: One + Add<Output = C> + Div<Output = C> + Neg<Output = C> + ImaginaryUnit,
{
    type Operator = SpinHalfOperator;
    type Term = Self;

    fn act(&self, operator: &SpinHalfOperator) -> LinearCombination<Self, C> {
        use LinearCombination as Lc;
        use SpinHalfOperator::*;
        use SpinHalfState::*;

        match (*operator, *self) {
            (I, state) => Lc::primitive(state),
            (Sx, Up) => Lc::term(half::<C>(), Down),
            (Sx, Down) => Lc::term(half::<C>(), Up),
            (Sy, Up) => Lc::term(imaginary(half::<C>()), Down),
            (Sy, Down) => Lc::term(imaginary(-half::<C>()), Up),
            (Sz, Up) => Lc::term(half::<C>(), Up),
            (Sz, Down) => Lc::term(-half::<C>(), Down),
            (Sp, Up) | (Sm, Down) => Lc::zero(),
            (Sp, Down) => Lc::primitive(Up),
            (Sm, Up) => Lc::primitive(Down),
        }
    }
}

impl Dimension for SpinHalfState {
    fn dim() -> Result<core::num::NonZeroUsize, DimensionOverflow> {
        Ok(core::num::NonZeroUsize::new(2).unwrap())
    }
}

impl syntaqs_core::algebra::HomogeneousParity for SpinHalfState {
    fn parity(&self) -> syntaqs_core::algebra::Parity {
        syntaqs_core::algebra::Parity::Even
    }
}
