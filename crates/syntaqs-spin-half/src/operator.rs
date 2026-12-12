//! Spin primitives and direct product, adjoint, and trace rules.

use core::ops::{Add, Div, Neg};

use num_traits::{One, Zero};
use syntaqs_core::{
    algebra::Adjoint, algebra::Identity, algebra::Product, algebra::Trace,
    coefficient::ImaginaryUnit, expression::parts::linear_combination::LinearCombination,
    space::Dimension, space::DimensionOverflow,
};

use crate::coefficient::{half, imaginary, quarter};

/// The identity and physical spin-1/2 operators with `hbar = 1`.
///
/// The Cartesian components satisfy `Sx² + Sy² + Sz² = 3I/4`.
///
/// These six primitives span the four-dimensional operator space and are
/// linearly dependent. Structural equality distinguishes their variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpinHalfOperator {
    /// The identity operator.
    I,
    /// Half the Pauli X matrix.
    Sx,
    /// Half the Pauli Y matrix.
    Sy,
    /// Half the Pauli Z matrix.
    Sz,
    /// The raising operator `Sx + i Sy`.
    Sp,
    /// The lowering operator `Sx - i Sy`.
    Sm,
}

impl core::fmt::Display for SpinHalfOperator {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::I => "I",
            Self::Sx => "Sx",
            Self::Sy => "Sy",
            Self::Sz => "Sz",
            Self::Sp => "Sp",
            Self::Sm => "Sm",
        })
    }
}

impl<C> Product<C> for SpinHalfOperator
where
    C: One + Add<Output = C> + Div<Output = C> + Neg<Output = C> + ImaginaryUnit,
{
    type Term = Self;
    fn product(&self, rhs: &Self) -> LinearCombination<Self, C> {
        use LinearCombination as Lc;
        use SpinHalfOperator::*;
        // Direct rules: analytically zero terms are omitted; each result keeps basis order.
        match (*self, *rhs) {
            (I, op) | (op, I) => Lc::primitive(op),
            (Sx, Sx) | (Sy, Sy) | (Sz, Sz) => Lc::term(quarter::<C>(), I),
            (Sx, Sy) => Lc::term(imaginary(half::<C>()), Sz),
            (Sy, Sx) => Lc::term(imaginary(-half::<C>()), Sz),
            (Sy, Sz) => Lc::term(imaginary(half::<C>()), Sx),
            (Sz, Sy) => Lc::term(imaginary(-half::<C>()), Sx),
            (Sz, Sx) => Lc::term(imaginary(half::<C>()), Sy),
            (Sx, Sz) => Lc::term(imaginary(-half::<C>()), Sy),
            (Sx, Sp) | (Sm, Sx) => Lc::term(quarter::<C>(), I) + Lc::term(-half::<C>(), Sz),
            (Sx, Sm) | (Sp, Sx) => Lc::term(quarter::<C>(), I) + Lc::term(half::<C>(), Sz),
            (Sm, Sp) => Lc::term(half::<C>(), I) + Lc::term(-C::one(), Sz),
            (Sp, Sm) => Lc::term(half::<C>(), I) + Lc::primitive(Sz),
            (Sy, Sp) => {
                Lc::term(imaginary(quarter::<C>()), I) + Lc::term(imaginary(-half::<C>()), Sz)
            }
            (Sy, Sm) => {
                Lc::term(imaginary(-quarter::<C>()), I) + Lc::term(imaginary(-half::<C>()), Sz)
            }
            (Sp, Sy) => {
                Lc::term(imaginary(quarter::<C>()), I) + Lc::term(imaginary(half::<C>()), Sz)
            }
            (Sm, Sy) => {
                Lc::term(imaginary(-quarter::<C>()), I) + Lc::term(imaginary(half::<C>()), Sz)
            }
            (Sz, Sp) => Lc::term(half::<C>(), Sp),
            (Sz, Sm) => Lc::term(-half::<C>(), Sm),
            (Sp, Sz) => Lc::term(-half::<C>(), Sp),
            (Sm, Sz) => Lc::term(half::<C>(), Sm),
            (Sp, Sp) | (Sm, Sm) => Lc::zero(),
        }
    }
}

impl<C: One> Adjoint<C> for SpinHalfOperator {
    type Term = Self;

    fn adjoint(&self) -> LinearCombination<Self, C> {
        LinearCombination::primitive(match self {
            Self::Sp => Self::Sm,
            Self::Sm => Self::Sp,
            _ => *self,
        })
    }
}

impl<C: Zero + One> Trace<C> for SpinHalfOperator {
    fn trace(&self) -> C {
        if *self == Self::I {
            C::one() + C::one()
        } else {
            C::zero()
        }
    }
}

impl Identity for SpinHalfOperator {
    fn identity() -> Self {
        Self::I
    }
}
impl Dimension for SpinHalfOperator {
    fn dim() -> Result<core::num::NonZeroUsize, DimensionOverflow> {
        Ok(core::num::NonZeroUsize::new(4).unwrap())
    }
}

impl syntaqs_core::algebra::HomogeneousParity for SpinHalfOperator {
    fn parity(&self) -> syntaqs_core::algebra::Parity {
        syntaqs_core::algebra::Parity::Even
    }
}
impl syntaqs_core::algebra::ParityOperator for SpinHalfOperator {
    fn parity_operator() -> Self {
        Self::I
    }
}
