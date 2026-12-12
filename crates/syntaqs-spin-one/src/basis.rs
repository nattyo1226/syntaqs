//! Ordered spin-1 state and dipole/quadrupole operator bases.

use crate::{
    SpinOneOperator as O, SpinOneState as S,
    coefficient::{half, imaginary},
};
use core::ops::{Add, Div, Neg};
use num_traits::One;
use syntaqs_core::{
    basis::{Basis, BasisElements},
    coefficient::ImaginaryUnit,
    expression::parts::linear_combination::LinearCombination,
};

/// The orthonormal state basis in the order `Plus, Zero, Minus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SzBasis;

/// The orthogonal Hermitian basis `I, Sx, Sy, Sz, Dxy, Q0, Qxy, Qyz, Qzx`.
///
/// The dimension-normalized inner product `Tr(A†B)/3` gives squared norm 1
/// for `I` and 2/3 for each spin or quadrupole component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CartesianBasis;

/// The orthogonal basis `I, Sp, Sm, Sz, Q0, Q1p, Q1m, Q2p, Q2m`.
///
/// Dimension-normalized squared norms are 1 for `I`, 2/3 for `Sz` and `Q0`,
/// and 4/3 for the six ladder elements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LadderBasis;

impl SzBasis {
    const MEMBERS: [S; 3] = [S::Plus, S::Zero, S::Minus];
}

impl BasisElements<S> for SzBasis {
    fn index(&self, primitive: &S) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<S> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C: One> Basis<S, C> for SzBasis {
    fn expand_indices(&self, primitive: &S) -> LinearCombination<usize, C> {
        LinearCombination::primitive(self.index(primitive).expect("basis primitive"))
    }
}

impl CartesianBasis {
    const MEMBERS: [O; 9] = {
        use O::*;
        [I, Sx, Sy, Sz, Dxy, Q0, Qxy, Qyz, Qzx]
    };
}

impl BasisElements<O> for CartesianBasis {
    fn index(&self, primitive: &O) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<O> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C: One + Neg<Output = C> + ImaginaryUnit> Basis<O, C> for CartesianBasis {
    fn expand_indices(&self, primitive: &O) -> LinearCombination<usize, C> {
        use LinearCombination as Lc;
        use O::*;
        let slot = |member| self.index(&member).expect("basis member");
        match primitive {
            Sp => Lc::primitive(slot(Sx)) + Lc::term(imaginary(C::one()), slot(Sy)),
            Sm => Lc::primitive(slot(Sx)) + Lc::term(imaginary(-C::one()), slot(Sy)),
            Q1p => Lc::primitive(slot(Qzx)) + Lc::term(imaginary(C::one()), slot(Qyz)),
            Q1m => Lc::primitive(slot(Qzx)) + Lc::term(imaginary(-C::one()), slot(Qyz)),
            Q2p => Lc::primitive(slot(Dxy)) + Lc::term(imaginary(C::one()), slot(Qxy)),
            Q2m => Lc::primitive(slot(Dxy)) + Lc::term(imaginary(-C::one()), slot(Qxy)),
            _ => Lc::primitive(slot(*primitive)),
        }
    }
}

impl LadderBasis {
    const MEMBERS: [O; 9] = {
        use O::*;
        [I, Sp, Sm, Sz, Q0, Q1p, Q1m, Q2p, Q2m]
    };
}

impl BasisElements<O> for LadderBasis {
    fn index(&self, primitive: &O) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<O> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C> Basis<O, C> for LadderBasis
where
    C: One + Add<Output = C> + Div<Output = C> + Neg<Output = C> + ImaginaryUnit,
{
    fn expand_indices(&self, primitive: &O) -> LinearCombination<usize, C> {
        use LinearCombination as Lc;
        use O::*;
        let slot = |member| self.index(&member).expect("basis member");
        match primitive {
            Sx => Lc::term(half(), slot(Sp)) + Lc::term(half(), slot(Sm)),
            Sy => {
                Lc::term(imaginary(-half::<C>()), slot(Sp)) + Lc::term(imaginary(half()), slot(Sm))
            }
            Qzx => Lc::term(half(), slot(Q1p)) + Lc::term(half(), slot(Q1m)),
            Qyz => {
                Lc::term(imaginary(-half::<C>()), slot(Q1p))
                    + Lc::term(imaginary(half()), slot(Q1m))
            }
            Dxy => Lc::term(half(), slot(Q2p)) + Lc::term(half(), slot(Q2m)),
            Qxy => {
                Lc::term(imaginary(-half::<C>()), slot(Q2p))
                    + Lc::term(imaginary(half()), slot(Q2m))
            }
            _ => Lc::primitive(slot(*primitive)),
        }
    }
}
