//! Ordered, collected local terms. Only primitive handles enter this representation.
use alloc::{sync::Arc, vec::Vec};
use core::ops::Mul;
use num_traits::{One, Zero};

use crate::{
    LinearCombination, LocalOperator, LocalState,
    expression::{
        local::{OperatorNode, StateNode},
        parts::Operands,
    },
};

pub(crate) trait Leaf: Clone {
    type Value;
    fn value(&self) -> &Self::Value;
    fn from_value(value: Self::Value) -> Self;
}

impl<S, O, C> Leaf for LocalState<S, O, C> {
    type Value = S;
    fn value(&self) -> &S {
        let StateNode::Primitive(p) = self.node() else {
            unreachable!("evaluated state primitive")
        };
        p
    }
    fn from_value(value: S) -> Self {
        Self::primitive(value)
    }
}

impl<O, C> Leaf for LocalOperator<O, C> {
    type Value = O;
    fn value(&self) -> &O {
        let OperatorNode::Primitive(p) = self.node() else {
            unreachable!("evaluated operator primitive")
        };
        p
    }
    fn from_value(value: O) -> Self {
        Self::primitive(value)
    }
}

// None preserves the implicit unit without requiring coefficient equality.
pub(super) fn times<C: Mul<Output = C>>(a: Option<C>, b: Option<C>) -> Option<C> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a * b),
        (a, None) => a,
        (None, b) => b,
    }
}

pub(super) type Polynomial<E, C> = Vec<(Option<C>, E)>;
pub(crate) struct Collected<E, C>(Arc<Operands<(Option<C>, E)>>);

impl<E, C> Clone for Collected<E, C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<E, C> Collected<E, C> {
    pub(super) fn terms(&self) -> &[(Option<C>, E)] {
        self.0.as_slice()
    }
}

impl<E: Leaf, C: Clone> Collected<E, C> {
    pub(crate) fn values(&self) -> impl Iterator<Item = (Option<C>, &E::Value)> {
        self.0.iter().map(|(c, p)| (c.clone(), p.value()))
    }
    pub(super) fn primitive(p: E) -> Self {
        Self(Arc::new(Operands::One((None, p))))
    }
}

impl<E: Leaf, C: Clone + Zero + One> Collected<E, C>
where
    E::Value: PartialEq,
{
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
    pub(super) fn collect(terms: impl IntoIterator<Item = (Option<C>, E)>) -> Self {
        let mut sum = Vec::new();
        for (c, p) in terms {
            Self::insert(&mut sum, c, p);
        }
        Self::finish(sum)
    }
    pub(super) fn add_to(&self, sum: &mut Polynomial<E, C>) {
        for (c, p) in self.0.iter() {
            Self::insert(sum, c.clone(), p.clone());
        }
    }
    pub(super) fn add_rule(
        sum: &mut Polynomial<E, C>,
        outer: Option<C>,
        rule: LinearCombination<E::Value, C>,
    ) {
        for term in rule {
            Self::insert(
                sum,
                times(outer.clone(), Some(term.coefficient)),
                E::from_value(term.operand),
            );
        }
    }
    fn insert(sum: &mut Polynomial<E, C>, c: Option<C>, p: E) {
        if c.as_ref().is_some_and(Zero::is_zero) {
            return;
        }
        let value = p.value();
        if let Some((previous, _)) = sum.iter_mut().find(|(_, other)| other.value() == value) {
            *previous = Some(previous.take().unwrap_or_else(C::one) + c.unwrap_or_else(C::one));
        } else {
            sum.push((c, p));
        }
    }
    // Retain cancelled slots until this sum ends to preserve first occurrence.
    pub(super) fn finish(mut sum: Polynomial<E, C>) -> Self {
        sum.retain(|(c, _)| !c.as_ref().is_some_and(Zero::is_zero));
        Self(Arc::new(sum.into()))
    }
}
