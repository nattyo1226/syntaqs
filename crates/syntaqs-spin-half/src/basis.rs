//! Ordered state, Cartesian-spin, and ladder-operator bases.

use core::ops::{Add, Div, Neg};

use num_traits::One;
use syntaqs_core::{
    basis::{Basis, BasisElements},
    coefficient::ImaginaryUnit,
    expression::parts::linear_combination::LinearCombination,
};

use crate::{
    SpinHalfOperator, SpinHalfState,
    coefficient::{half, imaginary},
};

/// The orthonormal `Sz` eigenbasis in the order `Up, Down`.
///
/// ```
/// use syntaqs_core::prelude::BasisElements;
/// use syntaqs_spin_half::{basis::SzBasis, state::SpinHalfState};
///
/// let first = SzBasis.element(0);
/// assert_eq!(first, Some(SpinHalfState::Up));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SzBasis;

/// The operator basis in the order `I, Sx, Sy, Sz`.
///
/// The elements are orthogonal under `Tr(A†B)/2`, with squared norm 1 for
/// `I` and 1/4 for each physical spin component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct CartesianBasis;

/// The operator basis in the order `I, Sp, Sm, Sz`.
///
/// The elements are orthogonal under `Tr(A†B)/2`, with squared norms
/// 1, 1/2, 1/2, and 1/4, respectively.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LadderBasis;

impl SzBasis {
    const MEMBERS: [SpinHalfState; 2] = [SpinHalfState::Up, SpinHalfState::Down];
}

impl BasisElements<SpinHalfState> for SzBasis {
    fn index(&self, primitive: &SpinHalfState) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<SpinHalfState> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C: One> Basis<SpinHalfState, C> for SzBasis {
    fn expand_indices(&self, primitive: &SpinHalfState) -> LinearCombination<usize, C> {
        LinearCombination::primitive(self.index(primitive).expect("basis primitive"))
    }
}

impl CartesianBasis {
    const MEMBERS: [SpinHalfOperator; 4] = {
        use SpinHalfOperator::*;
        [I, Sx, Sy, Sz]
    };
}

impl BasisElements<SpinHalfOperator> for CartesianBasis {
    fn index(&self, primitive: &SpinHalfOperator) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<SpinHalfOperator> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C: One + Neg<Output = C> + ImaginaryUnit> Basis<SpinHalfOperator, C> for CartesianBasis {
    fn expand_indices(&self, primitive: &SpinHalfOperator) -> LinearCombination<usize, C> {
        use SpinHalfOperator::*;
        let slot = |member| self.index(&member).expect("basis member");
        match primitive {
            Sp => {
                LinearCombination::primitive(slot(Sx))
                    + LinearCombination::term(C::imaginary_unit(), slot(Sy))
            }
            Sm => {
                LinearCombination::primitive(slot(Sx))
                    + LinearCombination::term(-C::imaginary_unit(), slot(Sy))
            }
            _ => LinearCombination::primitive(slot(*primitive)),
        }
    }
}

impl LadderBasis {
    const MEMBERS: [SpinHalfOperator; 4] = {
        use SpinHalfOperator::*;
        [I, Sp, Sm, Sz]
    };
}

impl BasisElements<SpinHalfOperator> for LadderBasis {
    fn index(&self, primitive: &SpinHalfOperator) -> Option<usize> {
        Self::MEMBERS.iter().position(|member| member == primitive)
    }

    fn element(&self, index: usize) -> Option<SpinHalfOperator> {
        Self::MEMBERS.get(index).copied()
    }
}

impl<C> Basis<SpinHalfOperator, C> for LadderBasis
where
    C: One + Add<Output = C> + Div<Output = C> + Neg<Output = C> + ImaginaryUnit,
{
    fn expand_indices(&self, primitive: &SpinHalfOperator) -> LinearCombination<usize, C> {
        use SpinHalfOperator::*;
        let slot = |member| self.index(&member).expect("basis member");
        match primitive {
            Sx => {
                LinearCombination::term(half(), slot(Sp))
                    + LinearCombination::term(half(), slot(Sm))
            }
            Sy => {
                LinearCombination::term(imaginary(-half::<C>()), slot(Sp))
                    + LinearCombination::term(imaginary(half::<C>()), slot(Sm))
            }
            _ => LinearCombination::primitive(slot(*primitive)),
        }
    }
}
