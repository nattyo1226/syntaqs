//! Spin models built on a chain and caller-owned site spaces.

use crate::{SpinHalf, SpinHalfOperator};
use alloc::vec::Vec;
use core::ops::Neg;
use syntaqs_core::{
    expression::error::ExpressionError, space::HilbertSpace, space::SpaceError, system::OperatorOf,
};
use syntaqs_geometry::{geometry::chain::Chain, mapping::MappingError, mapping::SiteMapper};

/// Failure to construct a spin model on a site-ordered space assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ModelError {
    /// The input site count differs from the chain's count.
    #[error("{0}")]
    Mapping(#[from] MappingError),
    /// An index occurs more than once across the supplied site spaces.
    #[error("{0}")]
    Space(#[from] SpaceError),
    /// Placement or binding failed.
    #[error("{0}")]
    Expression(#[from] ExpressionError),
}

/// Model constructors for the selected SpinHalf system.
///
/// No values are stored; select the coefficient type through `SpinHalf<C>`.
pub struct SpinHalfModels<Q>(core::marker::PhantomData<fn() -> Q>);

impl<C> SpinHalfModels<SpinHalf<C>> {
    /// Builds `-sum_(i,j) sum_(a in i,b in j) (Jx Sx_a Sx_b + Jy Sy_a Sy_b + Jz Sz_a Sz_b)`.
    ///
    /// Each input space is one site, with any number of leaves. All leaf pairs
    /// across nearest-neighbor sites interact; no within-site terms are added.
    /// Empty sites retain their positions without reconnecting neighbors.
    /// The exact site count and index uniqueness are checked even without edges.
    /// The result is bound to a tensor sharing the supplied site trees in order.
    /// Zero sites return a zero Hamiltonian bound to the unit space.
    /// The primitives are physical spin components. Real couplings give a
    /// Hermitian Hamiltonian.
    pub fn xyz<I: Ord, R>(
        chain: &Chain,
        factors: &[HilbertSpace<I>],
        jx: R,
        jy: R,
        jz: R,
    ) -> Result<OperatorOf<SpinHalf<C>, I>, ModelError>
    where
        C: Clone + From<R> + Neg<Output = C>,
    {
        let mapper = SiteMapper::new(chain, factors)?;
        let space = HilbertSpace::tensor_all(mapper.values().iter().cloned())?;
        let axes = [
            (SpinHalfOperator::Sx, -C::from(jx)),
            (SpinHalfOperator::Sy, -C::from(jy)),
            (SpinHalfOperator::Sz, -C::from(jz)),
        ];
        let mut terms = Vec::new();
        for (left, right) in mapper.nearest_neighbor_leaf_pairs() {
            for (primitive, coupling) in &axes {
                let local = SpinHalf::<C>::operator(*primitive);
                terms.push((local.at(left)? * local.at(right)?)?.scaled(coupling.clone()));
            }
        }
        Ok(OperatorOf::<SpinHalf<C>, I>::sum(terms)?.bind(&space)?)
    }

    /// Builds isotropic XYZ, with positive coupling ferromagnetic.
    /// Uses the same validation, all-leaf pairing and space binding as [`Self::xyz`].
    pub fn heisenberg<I: Ord, R: Clone>(
        chain: &Chain,
        factors: &[HilbertSpace<I>],
        coupling: R,
    ) -> Result<OperatorOf<SpinHalf<C>, I>, ModelError>
    where
        C: Clone + From<R> + Neg<Output = C>,
    {
        Self::xyz(chain, factors, coupling.clone(), coupling.clone(), coupling)
    }
}
