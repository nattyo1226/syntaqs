//! Complete ordered occupation, ladder, and Majorana bases.

use crate::{
    FermionOperator, FermionState,
    coefficient::{half, imaginary},
};
use core::ops::{Add, Div, Neg};
use num_traits::One;
use syntaqs_core::{
    basis::{Basis, BasisElements},
    coefficient::ImaginaryUnit,
    expression::parts::linear_combination::LinearCombination,
};

/// The orthonormal state basis `[Empty, Occupied]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct OccupationBasis;

/// The operator basis `[I, Annihilate, Create, Number]`.
///
/// Complete, but not orthogonal: `Tr(I† Number) = 1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LadderBasis;

/// The Hermite operator basis `[I, Mx, My, Mz]`.
///
/// Orthonormal under the dimension-normalized inner product `Tr(A† B)/2`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MajoranaBasis;

impl OccupationBasis {
    const MEMBERS: [FermionState; 2] = [FermionState::Empty, FermionState::Occupied];
}

impl BasisElements<FermionState> for OccupationBasis {
    fn index(&self, primitive: &FermionState) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<FermionState> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C: One> Basis<FermionState, C> for OccupationBasis {
    fn expand_indices(&self, primitive: &FermionState) -> LinearCombination<usize, C> {
        LinearCombination::primitive(self.index(primitive).expect("basis primitive"))
    }
}

impl LadderBasis {
    const MEMBERS: [FermionOperator; 4] = {
        use FermionOperator::*;
        [I, Annihilate, Create, Number]
    };
}

impl BasisElements<FermionOperator> for LadderBasis {
    fn index(&self, primitive: &FermionOperator) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<FermionOperator> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C> Basis<FermionOperator, C> for LadderBasis
where
    C: One + Add<Output = C> + Neg<Output = C> + ImaginaryUnit,
{
    fn expand_indices(&self, primitive: &FermionOperator) -> LinearCombination<usize, C> {
        use FermionOperator::*;
        use LinearCombination as Lc;
        let slot = |member| self.index(&member).expect("basis member");
        match primitive {
            Mx => Lc::primitive(slot(Annihilate)) + Lc::primitive(slot(Create)),
            My => {
                Lc::term(imaginary(-C::one()), slot(Annihilate))
                    + Lc::term(imaginary(C::one()), slot(Create))
            }
            Mz => Lc::primitive(slot(I)) + Lc::term(-(C::one() + C::one()), slot(Number)),
            _ => Lc::primitive(slot(*primitive)),
        }
    }
}

impl MajoranaBasis {
    const MEMBERS: [FermionOperator; 4] = {
        use FermionOperator::*;
        [I, Mx, My, Mz]
    };
}

impl BasisElements<FermionOperator> for MajoranaBasis {
    fn index(&self, primitive: &FermionOperator) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<FermionOperator> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C> Basis<FermionOperator, C> for MajoranaBasis
where
    C: One + Add<Output = C> + Div<Output = C> + Neg<Output = C> + ImaginaryUnit,
{
    fn expand_indices(&self, primitive: &FermionOperator) -> LinearCombination<usize, C> {
        use FermionOperator::*;
        use LinearCombination as Lc;
        let slot = |member| self.index(&member).expect("basis member");
        match primitive {
            Annihilate => Lc::term(half(), slot(Mx)) + Lc::term(imaginary(half()), slot(My)),
            Create => Lc::term(half(), slot(Mx)) + Lc::term(imaginary(-half::<C>()), slot(My)),
            Number => Lc::term(half(), slot(I)) + Lc::term(-half::<C>(), slot(Mz)),
            _ => Lc::primitive(slot(*primitive)),
        }
    }
}
