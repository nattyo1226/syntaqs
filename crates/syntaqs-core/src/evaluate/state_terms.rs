//! Query-local natural-state shapes. IDs describe syntax, never physical bases.
use alloc::{collections::BTreeMap, sync::Arc, vec::Vec};
use core::cmp::Ordering;
use num_traits::{One, Zero};

use super::terms::{Collected, times};
use crate::{
    HilbertSpace, LocalState,
    expression::composite::{StateExpr, StateNode},
    expression::local::StateNode as LocalNode,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct ShapeId(usize);

#[derive(Clone)]
pub(super) struct Ready<C> {
    pub coefficient: Option<C>,
    shape: ShapeId,
}
impl<C> Ready<C> {
    fn unscaled(shape: ShapeId) -> Self {
        Self {
            shape,
            coefficient: None,
        }
    }
}

impl<C: PartialEq + One> Ready<C> {
    // An explicit unit produced by addition stays in the first expression,
    // but represents the same weight as an implicit unit in subsequent actions.
    fn weight(&self) -> Option<&C> {
        self.coefficient.as_ref().filter(|c| **c != C::one())
    }

    fn same_weight(&self, other: &Self) -> bool {
        match (&self.coefficient, &other.coefficient) {
            (Some(a), Some(b)) => a == b,
            (None, None) => true,
            (Some(c), None) | (None, Some(c)) => *c == C::one(),
        }
    }

    fn child(&self) -> Self
    where
        C: Clone,
    {
        Self {
            shape: self.shape,
            coefficient: self.weight().cloned(),
        }
    }
}

struct Factor<I>(HilbertSpace<I>);

impl<I: Eq> PartialEq for Factor<I> {
    fn eq(&self, rhs: &Self) -> bool {
        self.0.factor_index() == rhs.0.factor_index()
    }
}
impl<I: Eq> Eq for Factor<I> {}
impl<I: Ord> PartialOrd for Factor<I> {
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}
impl<I: Ord> Ord for Factor<I> {
    fn cmp(&self, rhs: &Self) -> Ordering {
        self.0.factor_index().cmp(&rhs.0.factor_index())
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Key<I: Ord> {
    Local(Factor<I>, Vec<(Option<usize>, usize)>),
    Tensor(Vec<ShapeId>),
}

// Each shape owns exactly the data needed to reconstruct it.
enum Shape<I, S, C> {
    Zero,
    Unit,
    Local(HilbertSpace<I>, Collected<S, C>),
    Tensor(Vec<ShapeId>),
    Sum(Vec<Ready<C>>),
}

struct Entry<I, S, O, C> {
    shape: Shape<I, S, C>,
    expression: Option<StateExpr<I, S, O, C>>,
    factor_count: usize,
    reflexive: bool,
}

pub(super) enum ShapeView<I, S, C> {
    Zero,
    Unit,
    Local(Collected<S, C>, HilbertSpace<I>),
    Tensor,
    Sum(Vec<Ready<C>>),
}

pub(super) struct TensorUpdate {
    shape: ShapeId,
    first: usize,
    pub count: usize,
}

// Sums sharing an ordered shape often differ at the same weight. Start
// equality checks there, without changing addition or reconstruction order.
#[derive(Default)]
struct SumCandidates {
    ids: Vec<ShapeId>,
    last_mismatch: usize,
}

pub(super) struct Terms<I: Ord, S, O, C> {
    entries: Vec<Entry<I, S, O, C>>,
    zero: ShapeId,
    unit: ShapeId,
    index: BTreeMap<Key<I>, ShapeId>,
    sums: BTreeMap<Vec<ShapeId>, SumCandidates>,
    primitives: Vec<Arc<S>>,
    local_coefficients: Vec<C>,
}

// A separate output order preserves first occurrence independently of lookup.
#[derive(Default)]
pub(super) struct Sum<C> {
    parts: Vec<Ready<C>>,
    positions: BTreeMap<ShapeId, usize>,
}
impl<C> Sum<C> {
    pub fn new() -> Self {
        Self {
            parts: Vec::new(),
            positions: BTreeMap::new(),
        }
    }
}
impl<I: Ord, S: PartialEq, O, C: Clone + PartialEq + Zero + One> Terms<I, S, O, C> {
    pub fn new() -> Self {
        let mut entries = Vec::new();
        let zero = Self::store(&mut entries, Shape::Zero, 0, true);
        let unit = Self::store(&mut entries, Shape::Unit, 0, true);
        Self {
            entries,
            zero,
            unit,
            index: BTreeMap::new(),
            sums: BTreeMap::new(),
            primitives: Vec::new(),
            local_coefficients: Vec::new(),
        }
    }
    fn store(
        entries: &mut Vec<Entry<I, S, O, C>>,
        shape: Shape<I, S, C>,
        factor_count: usize,
        reflexive: bool,
    ) -> ShapeId {
        let id = ShapeId(entries.len());
        entries.push(Entry {
            shape,
            expression: None,
            factor_count,
            reflexive,
        });
        id
    }
    fn zero(&self) -> Ready<C> {
        Ready::unscaled(self.zero)
    }
    pub fn unit(&self) -> Ready<C> {
        Ready::unscaled(self.unit)
    }
    pub fn is_zero(&self, ready: &Ready<C>) -> bool {
        ready.shape == self.zero
    }
    fn shape(&self, id: ShapeId) -> &Shape<I, S, C> {
        &self.entries[id.0].shape
    }
    fn factor_count(&self, id: ShapeId) -> usize {
        self.entries[id.0].factor_count
    }
    pub fn view(&self, ready: &Ready<C>) -> ShapeView<I, S, C> {
        match self.shape(ready.shape) {
            Shape::Zero => ShapeView::Zero,
            Shape::Unit => ShapeView::Unit,
            Shape::Local(factor, local) => ShapeView::Local(local.clone(), factor.clone()),
            Shape::Tensor(_) => ShapeView::Tensor,
            Shape::Sum(parts) => ShapeView::Sum(parts.iter().map(Ready::child).collect()),
        }
    }
    pub fn expression(&mut self, ready: Ready<C>) -> StateExpr<I, S, O, C> {
        let mut pending = Vec::new();
        if self.entries[ready.shape.0].expression.is_none() {
            pending.push((ready.shape, false));
        }
        while let Some((id, children_ready)) = pending.pop() {
            let entry = &self.entries[id.0];
            if entry.expression.is_some() {
                continue;
            }
            if !children_ready {
                match &entry.shape {
                    Shape::Tensor(parts) => {
                        pending.push((id, true));
                        pending.extend(parts.iter().rev().map(|&shape| (shape, false)));
                        continue;
                    }
                    Shape::Sum(parts) => {
                        pending.push((id, true));
                        pending.extend(parts.iter().rev().map(|part| (part.shape, false)));
                        continue;
                    }
                    _ => {}
                }
            }
            let expression = match &entry.shape {
                Shape::Zero => StateExpr::sum(Default::default()),
                Shape::Unit => StateExpr::new(StateNode::Unit),
                Shape::Local(factor, local) => StateExpr::new(StateNode::Local(
                    LocalState::from_collected(local),
                    factor.clone(),
                )),
                Shape::Tensor(parts) => StateExpr::tensor(
                    parts
                        .iter()
                        .map(|&part| self.materialized(part).clone())
                        .collect(),
                ),
                Shape::Sum(parts) => StateExpr::sum(
                    parts
                        .iter()
                        .map(|part| {
                            let expression = self.materialized(part.shape).clone();
                            match &part.coefficient {
                                Some(c) => expression.scaled(c.clone()),
                                None => expression,
                            }
                        })
                        .collect(),
                ),
            };
            self.entries[id.0].expression = Some(expression);
        }
        let expression = self.materialized(ready.shape).clone();
        match ready.coefficient {
            Some(c) => expression.scaled(c),
            None => expression,
        }
    }

    pub fn reflexive_sums(&self) -> impl Iterator<Item = &StateExpr<I, S, O, C>> {
        self.entries.iter().filter_map(|entry| {
            let is_sum = match &entry.shape {
                Shape::Sum(_) => true,
                Shape::Local(_, local) => local.terms().len() > 1,
                _ => false,
            };
            if entry.reflexive && is_sum {
                entry.expression.as_ref()
            } else {
                None
            }
        })
    }

    fn materialized(&self, shape: ShapeId) -> &StateExpr<I, S, O, C> {
        self.entries[shape.0]
            .expression
            .as_ref()
            .expect("materialized child")
    }

    // Save an original node if it represents the normalized shape. Compare
    // shape data and child handles without creating new expression nodes.
    pub fn reuse(&mut self, ready: &Ready<C>, source: &StateExpr<I, S, O, C>) {
        if ready.coefficient.is_some() {
            return;
        }
        let entry = &self.entries[ready.shape.0];
        if entry.expression.is_some() {
            return;
        }
        let shares = |node: &StateExpr<I, S, O, C>, shape: ShapeId| {
            self.entries[shape.0]
                .expression
                .as_ref()
                .is_some_and(|expression| node.shares_node_with(expression))
        };
        let unchanged = match (source.node(), &entry.shape) {
            (StateNode::Unit, Shape::Unit) => true,
            (StateNode::Local(x, a), Shape::Local(b, local)) => {
                a.factor_index() == b.factor_index()
                    && matches!((x.node(), local.terms()), (LocalNode::Primitive(p), [(None, y)]) if Arc::ptr_eq(p, y))
            }
            (StateNode::Tensor(a), Shape::Tensor(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(node, &shape)| shares(node, shape))
            }
            (StateNode::Sum(a), Shape::Sum(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b)
                        .all(|(node, part)| part.coefficient.is_none() && shares(node, part.shape))
            }
            _ => false,
        };
        if unchanged {
            self.entries[ready.shape.0].expression = Some(source.clone());
        }
    }
    pub fn scaled(&mut self, ready: Ready<C>, c: C) -> Ready<C> {
        self.normalize_coefficient(ready.shape, times(Some(c), ready.coefficient))
    }
    fn normalize_coefficient(&mut self, shape: ShapeId, c: Option<C>) -> Ready<C> {
        if let Some(c) = c {
            if let Shape::Local(factor, poly) = self.shape(shape) {
                if poly.terms().len() > 1 {
                    return self.local(poly.scaled(c), factor.clone());
                }
            }
            self.with_coefficient(shape, Some(c))
        } else {
            self.with_coefficient(shape, None)
        }
    }
    fn with_coefficient(&self, shape: ShapeId, c: Option<C>) -> Ready<C> {
        if shape == self.zero || c.as_ref().is_some_and(Zero::is_zero) {
            return self.zero();
        }
        Ready {
            shape,
            coefficient: c.filter(|c| *c != C::one()),
        }
    }
    fn local_coefficient_id(&mut self, c: &C) -> usize {
        if let Some(i) = self.local_coefficients.iter().position(|other| other == c) {
            i
        } else {
            let i = self.local_coefficients.len();
            self.local_coefficients.push(c.clone());
            i
        }
    }
    fn intern(
        &mut self,
        key: Key<I>,
        shape: Shape<I, S, C>,
        factor_count: usize,
        reflexive: bool,
    ) -> ShapeId {
        if !reflexive {
            return Self::store(&mut self.entries, shape, factor_count, false);
        }
        *self
            .index
            .entry(key)
            .or_insert_with(|| Self::store(&mut self.entries, shape, factor_count, true))
    }
    pub fn local(&mut self, poly: Collected<S, C>, factor: HilbertSpace<I>) -> Ready<C> {
        if poly.terms().is_empty() {
            return self.zero();
        }
        let (outer, poly) = if poly.terms().len() == 1 {
            let (c, p) = &poly.terms()[0];
            (c.clone(), Collected::primitive(p.clone()))
        } else {
            (None, poly)
        };
        let mut reflexive = true;
        let mut terms = Vec::new();
        for (c, p) in poly.terms() {
            let value = p.as_ref();
            reflexive &= PartialEq::eq(value, value);
            let primitive = match self
                .primitives
                .iter()
                .position(|other| other.as_ref() == value)
            {
                Some(id) => id,
                None => {
                    self.primitives.push(p.clone());
                    self.primitives.len() - 1
                }
            };
            let c = c.as_ref().filter(|c| **c != C::one());
            if let Some(c) = c {
                reflexive &= PartialEq::eq(c, c);
            }
            terms.push((c.map(|c| self.local_coefficient_id(c)), primitive));
        }
        let id = self.intern(
            Key::Local(Factor(factor.clone()), terms),
            Shape::Local(factor, poly),
            1,
            reflexive,
        );
        self.with_coefficient(id, outer)
    }
    pub fn tensor(&mut self, children: Vec<Ready<C>>) -> Ready<C> {
        let mut pending: Vec<_> = children.into_iter().rev().collect();
        let mut parts = Vec::new();
        let mut coefficient = None;
        let mut factor_count = 0;
        while let Some(child) = pending.pop() {
            if self.is_zero(&child) {
                return self.zero();
            }
            coefficient = times(coefficient, child.coefficient);
            match self.shape(child.shape) {
                Shape::Unit => {}
                Shape::Tensor(ids) => {
                    pending.extend(ids.iter().rev().copied().map(Ready::unscaled))
                }
                _ => {
                    factor_count += self.factor_count(child.shape);
                    parts.push(child.shape);
                }
            }
        }
        let id = self.intern_tensor(parts, factor_count);
        self.normalize_coefficient(id, coefficient)
    }

    fn intern_tensor(&mut self, parts: Vec<ShapeId>, factor_count: usize) -> ShapeId {
        match parts.as_slice() {
            [] => self.unit,
            [id] => *id,
            _ => {
                let reflexive = parts.iter().all(|id| self.entries[id.0].reflexive);
                self.intern(
                    Key::Tensor(parts.clone()),
                    Shape::Tensor(parts),
                    factor_count,
                    reflexive,
                )
            }
        }
    }

    // Visit the affected children in stack order. A prefix may include
    // a complete subtree preceding the target. Flat tensors use direct indexing.
    pub fn affected_tensor(
        &self,
        state: &Ready<C>,
        start: usize,
        target: usize,
        include_prefix: bool,
    ) -> (TensorUpdate, impl Iterator<Item = (Ready<C>, usize)> + '_) {
        let Shape::Tensor(children) = self.shape(state.shape) else {
            unreachable!("tensor shape")
        };
        let width = self.factor_count(state.shape);
        let flat = width == children.len();
        let (end, mut position) = if target >= start + width {
            debug_assert!(include_prefix);
            (children.len(), start + width)
        } else if flat {
            (target - start + 1, target + 1)
        } else {
            let mut position = start;
            let child = children
                .iter()
                .position(|&shape| {
                    position += self.factor_count(shape);
                    target < position
                })
                .expect("target covered by tensor");
            (child + 1, position)
        };
        let first = if include_prefix { 0 } else { end - 1 };
        let update = TensorUpdate {
            shape: state.shape,
            first,
            count: end - first,
        };
        let visits = children[first..end].iter().rev().map(move |&shape| {
            position -= if flat { 1 } else { self.factor_count(shape) };
            (Ready::unscaled(shape), position)
        });
        (update, visits)
    }

    // A local action preserves each nonzero child's factor range. Its result
    // may have a different shape, including a tensor exposed by a collapsed sum.
    pub fn update_tensor(
        &mut self,
        update: TensorUpdate,
        updates: impl Iterator<Item = Ready<C>>,
    ) -> Ready<C> {
        let TensorUpdate { shape, first, .. } = update;
        let Shape::Tensor(children) = self.shape(shape) else {
            unreachable!("tensor shape");
        };
        let mut coefficient = None;
        let mut parts = None;
        let mut next = first;
        for update in updates {
            if self.is_zero(&update) {
                return self.zero();
            }
            debug_assert_eq!(
                self.factor_count(update.shape),
                self.factor_count(children[next])
            );
            coefficient = times(coefficient, update.coefficient);
            if update.shape != children[next] && parts.is_none() {
                let mut prefix = Vec::with_capacity(children.len());
                prefix.extend_from_slice(&children[..next]);
                parts = Some(prefix);
            }
            if let Some(parts) = &mut parts {
                match self.shape(update.shape) {
                    Shape::Tensor(nested) => parts.extend_from_slice(nested),
                    _ => parts.push(update.shape),
                }
            }
            next += 1;
        }
        let shape = if let Some(mut parts) = parts {
            parts.extend_from_slice(&children[next..]);
            self.intern_tensor(parts, self.factor_count(shape))
        } else {
            shape
        };
        self.normalize_coefficient(shape, coefficient)
    }
    pub fn add(&self, sum: &mut Sum<C>, part: Ready<C>) {
        let mut pending = alloc::vec![part];
        while let Some(part) = pending.pop() {
            if self.is_zero(&part) || part.coefficient.as_ref().is_some_and(Zero::is_zero) {
                continue;
            }
            if let Shape::Sum(children) = self.shape(part.shape) {
                pending.extend(children.iter().rev().map(|child| Ready {
                    shape: child.shape,
                    coefficient: times(part.coefficient.clone(), child.weight().cloned()),
                }));
                continue;
            }
            let slot = if self.entries[part.shape.0].reflexive {
                sum.positions.get(&part.shape).copied()
            } else {
                None
            };
            if let Some(slot) = slot {
                let previous = &mut sum.parts[slot];
                previous.coefficient = Some(
                    previous.coefficient.take().unwrap_or_else(C::one)
                        + part.coefficient.unwrap_or_else(C::one),
                );
            } else {
                if self.entries[part.shape.0].reflexive {
                    sum.positions.insert(part.shape, sum.parts.len());
                }
                sum.parts.push(part);
            }
        }
    }
    pub fn finish_sum(&mut self, sum: Sum<C>) -> Ready<C> {
        let mut parts = sum.parts;
        parts.retain(|p| !p.coefficient.as_ref().is_some_and(Zero::is_zero));
        if parts.is_empty() {
            return self.zero();
        }
        if parts.len() == 1 {
            let p = parts.pop().unwrap();
            return self.normalize_coefficient(p.shape, p.coefficient);
        }
        // A placed local sum and a sum of placed locals share one polynomial.
        if let Shape::Local(factor, _) = self.shape(parts[0].shape) {
            let same_factor = |part: &Ready<C>| match self.shape(part.shape) {
                Shape::Local(f, _) => f.factor_index() == factor.factor_index(),
                _ => false,
            };
            if parts.iter().all(same_factor) {
                let mut terms = Vec::new();
                for part in parts {
                    let Shape::Local(_, poly) = self.shape(part.shape) else {
                        unreachable!("checked local terms")
                    };
                    terms.extend(
                        poly.terms()
                            .iter()
                            .map(|(c, p)| (times(part.coefficient.clone(), c.clone()), p.clone())),
                    );
                }
                return self.local(Collected::collect(terms), factor.clone());
            }
        }
        self.intern_sum(parts)
    }

    // The key identifies the ordered children, not their weights. Compare
    // weights only within this bucket and never merge nonreflexive sums.
    fn intern_sum(&mut self, parts: Vec<Ready<C>>) -> Ready<C> {
        let width = self.factor_count(parts[0].shape);
        let reflexive = parts.iter().all(|part| {
            self.entries[part.shape.0].reflexive
                && part.weight().is_none_or(|c| PartialEq::eq(c, c))
        });
        if !reflexive {
            return Ready::unscaled(Self::store(
                &mut self.entries,
                Shape::Sum(parts),
                width,
                false,
            ));
        }
        let key = parts.iter().map(|p| p.shape).collect();
        let candidates = self.sums.entry(key).or_default();
        for &id in &candidates.ids {
            let Shape::Sum(previous) = &self.entries[id.0].shape else {
                unreachable!("sum index")
            };
            let start = candidates.last_mismatch;
            let mut indices = (start..parts.len()).chain(0..start);
            if let Some(i) = indices.find(|&i| !previous[i].same_weight(&parts[i])) {
                candidates.last_mismatch = i;
            } else {
                return Ready::unscaled(id);
            }
        }
        let id = Self::store(&mut self.entries, Shape::Sum(parts), width, true);
        candidates.ids.push(id);
        Ready::unscaled(id)
    }
}
