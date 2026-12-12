//! Ordered, collected local terms. Only primitive handles enter this representation.
use alloc::{sync::Arc, vec::Vec};
use core::ops::Mul;
use num_traits::{One, Zero};

use crate::{LinearCombination, expression::parts::Operands};

// None preserves the implicit unit without requiring coefficient equality.
pub(super) fn times<C: Mul<Output = C>>(a: Option<C>, b: Option<C>) -> Option<C> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a * b),
        (a, None) => a,
        (None, b) => b,
    }
}

type LocalTerm<P, C> = (Option<C>, Arc<P>);
pub(super) type Polynomial<P, C> = Vec<LocalTerm<P, C>>;
// The syntax leaf and any reconstructed expressions share the same P.
// There is no expression handle to inspect when consuming a term.
pub(crate) struct Collected<P, C>(Arc<Operands<LocalTerm<P, C>>>);

impl<P, C> Clone for Collected<P, C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<P, C> Collected<P, C> {
    pub(super) fn terms(&self) -> &[LocalTerm<P, C>] {
        self.0.as_slice()
    }
}

impl<P, C: Clone> Collected<P, C> {
    pub(crate) fn values(&self) -> impl Iterator<Item = (Option<C>, &P)> {
        self.0.iter().map(|(c, p)| (c.clone(), p.as_ref()))
    }
    pub(super) fn primitive(p: Arc<P>) -> Self {
        Self(Arc::new(Operands::One((None, p))))
    }
}

impl<P: PartialEq, C: Clone + Zero + One> Collected<P, C> {
    pub(super) fn scaled(&self, c: C) -> Self {
        let terms = self
            .0
            .iter()
            .filter_map(|(inner, p)| {
                let value = times(Some(c.clone()), inner.clone())?;
                (!value.is_zero()).then(|| (Some(value), p.clone()))
            })
            .collect();
        Self(Arc::new(terms))
    }
    pub(super) fn collect(terms: impl IntoIterator<Item = LocalTerm<P, C>>) -> Self {
        let mut sum = Vec::new();
        for (c, p) in terms {
            Self::insert(&mut sum, c, p);
        }
        Self::finish(sum)
    }
    pub(super) fn add_to(&self, sum: &mut Polynomial<P, C>) {
        for (c, p) in self.0.iter() {
            Self::insert(sum, c.clone(), p.clone());
        }
    }
    pub(super) fn add_rule(
        sum: &mut Polynomial<P, C>,
        outer: Option<C>,
        rule: LinearCombination<P, C>,
    ) {
        for term in rule {
            Self::insert(
                sum,
                times(outer.clone(), Some(term.coefficient)),
                Arc::new(term.operand),
            );
        }
    }
    fn insert(sum: &mut Polynomial<P, C>, c: Option<C>, p: Arc<P>) {
        if c.as_ref().is_some_and(Zero::is_zero) {
            return;
        }
        let value = p.as_ref();
        if let Some((previous, _)) = sum.iter_mut().find(|(_, other)| other.as_ref() == value) {
            *previous = Some(previous.take().unwrap_or_else(C::one) + c.unwrap_or_else(C::one));
        } else {
            sum.push((c, p));
        }
    }
    // Retain cancelled slots until this sum ends to preserve first occurrence.
    pub(super) fn finish(mut sum: Polynomial<P, C>) -> Self {
        sum.retain(|(c, _)| !c.as_ref().is_some_and(Zero::is_zero));
        Self(Arc::new(sum.into()))
    }
}
