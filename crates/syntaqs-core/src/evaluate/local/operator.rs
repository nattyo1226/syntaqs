//! Iterative local products and adjoints, collecting before the next multiplication.
use alloc::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
    vec,
    vec::Vec,
};
use core::{marker::PhantomData, ptr};
use num_traits::{One, Zero};

use super::super::terms::{Collected, Leaf, Polynomial, times};
use crate::{Adjoint, Conjugate, LocalOperator, Product, expression::local::OperatorNode};

type Terms<O, C> = Collected<LocalOperator<O, C>, C>;
type Key<O, C> = (*const OperatorNode<O, C>, bool);

enum Task<'a, O, C> {
    Visit(&'a LocalOperator<O, C>, bool),
    Remember(Key<O, C>),
    Scale(C),
    Merge,
    FinishSum,
    Multiply(bool),
}

// Sources outlive the address keys. An adjoint needs a separate result.
pub(in crate::evaluate) struct OperatorEvaluator<'a, O, C> {
    sources: PhantomData<&'a LocalOperator<O, C>>,
    memo: BTreeMap<Key<O, C>, Terms<O, C>>,
    repeated_sums: BTreeSet<*const OperatorNode<O, C>>,
}

fn shared<O, C>(op: &LocalOperator<O, C>) -> bool {
    Arc::strong_count(op.root.as_ref().expect("live operator")) > 1
}

impl<'a, O, C> OperatorEvaluator<'a, O, C>
where
    O: PartialEq + Product<C, Term = O> + Adjoint<C, Term = O>,
    C: Clone + Zero + One + Conjugate<Output = C>,
{
    pub(in crate::evaluate) fn new() -> Self {
        Self {
            sources: PhantomData,
            memo: BTreeMap::new(),
            repeated_sums: BTreeSet::new(),
        }
    }

    // An external clone must not change addition order. Count repeated sum
    // nodes within this connected sum before flattening its unique branches.
    fn addends(&mut self, root: &'a LocalOperator<O, C>) -> Vec<&'a LocalOperator<O, C>> {
        let OperatorNode::Sum(children) = root.node() else {
            return vec![root];
        };
        if !children
            .iter()
            .any(|op| matches!(op.node(), OperatorNode::Sum(_)))
        {
            return children.iter().collect();
        }
        if !self.repeated_sums.contains(&ptr::from_ref(root.node())) {
            let mut seen = BTreeSet::new();
            let mut scan: Vec<_> = children.iter().collect();
            while let Some(child) = scan.pop() {
                if let OperatorNode::Sum(parts) = child.node() {
                    let key = ptr::from_ref(child.node());
                    if shared(child) && !seen.insert(key) {
                        self.repeated_sums.insert(key);
                        continue;
                    }
                    scan.extend(parts.iter());
                }
            }
        }
        let mut pending: Vec<_> = children.iter().rev().collect();
        let mut result = Vec::new();
        while let Some(child) = pending.pop() {
            if let OperatorNode::Sum(parts) = child.node() {
                if !self.repeated_sums.contains(&ptr::from_ref(child.node())) {
                    pending.extend(parts.iter().rev());
                    continue;
                }
            }
            result.push(child);
        }
        result
    }

    // The last HS multiplication can contract each summand directly. Keep
    // its weights separate until primitive traces have been normalized.
    pub(in crate::evaluate) fn summands(
        &mut self,
        root: &'a LocalOperator<O, C>,
        adjoint: bool,
    ) -> Vec<Terms<O, C>> {
        self.addends(root)
            .into_iter()
            .map(|op| self.evaluate(op, adjoint))
            .collect()
    }

    pub(in crate::evaluate) fn evaluate(
        &mut self,
        root: &'a LocalOperator<O, C>,
        adjoint: bool,
    ) -> Terms<O, C> {
        if !adjoint && matches!(root.node(), OperatorNode::Primitive(_)) {
            return Terms::primitive(root.clone());
        }
        let mut tasks = vec![Task::Visit(root, adjoint)];
        let mut values: Vec<Terms<O, C>> = Vec::new();
        let mut sums: Vec<Polynomial<LocalOperator<O, C>, C>> = Vec::new();
        while let Some(task) = tasks.pop() {
            match task {
                Task::Visit(op, adj) => {
                    if shared(op) && (adj || !matches!(op.node(), OperatorNode::Primitive(_))) {
                        let key = (ptr::from_ref(op.node()), adj);
                        if let Some(value) = self.memo.get(&key) {
                            values.push(value.clone());
                            continue;
                        }
                        tasks.push(Task::Remember(key));
                    }
                    match op.node() {
                        OperatorNode::Primitive(p) if adj => {
                            let mut terms = Vec::new();
                            Terms::add_rule(&mut terms, None, p.adjoint());
                            values.push(Terms::finish(terms));
                        }
                        OperatorNode::Primitive(_) => values.push(Terms::primitive(op.clone())),
                        OperatorNode::Adjoint(a) => tasks.push(Task::Visit(&a.operand, !adj)),
                        OperatorNode::Scale(s) => {
                            tasks.push(Task::Scale(if adj {
                                s.coefficient.conjugate()
                            } else {
                                s.coefficient.clone()
                            }));
                            tasks.push(Task::Visit(&s.operand, adj));
                        }
                        OperatorNode::Sum(_) => {
                            sums.push(Vec::new());
                            tasks.push(Task::FinishSum);
                            for child in self.addends(op).into_iter().rev() {
                                tasks.push(Task::Merge);
                                tasks.push(Task::Visit(child, adj));
                            }
                        }
                        OperatorNode::Product(children) => {
                            let (first, rest) =
                                children.as_slice().split_first().expect("nonempty product");
                            for p in rest.iter().rev() {
                                tasks.push(Task::Multiply(adj));
                                tasks.push(Task::Visit(p, adj));
                            }
                            tasks.push(Task::Visit(first, adj));
                        }
                    }
                }
                Task::Remember(key) => {
                    self.memo.insert(key, values.last().unwrap().clone());
                }
                Task::Scale(c) => {
                    let v = values.pop().unwrap();
                    values.push(v.scaled(c));
                }
                Task::Merge => values.pop().unwrap().add_to(sums.last_mut().unwrap()),
                Task::FinishSum => values.push(Terms::finish(sums.pop().unwrap())),
                Task::Multiply(adj) => {
                    let next = values.pop().unwrap();
                    let previous = values.pop().unwrap();
                    // Preserve the original left fold: (AB)† = B† A†.
                    let (left, right) = if adj {
                        (next, previous)
                    } else {
                        (previous, next)
                    };
                    let mut result = Vec::new();
                    for (a, x) in left.terms() {
                        for (b, y) in right.terms() {
                            Terms::add_rule(
                                &mut result,
                                times(a.clone(), b.clone()),
                                x.value().product(y.value()),
                            );
                        }
                    }
                    values.push(Terms::finish(result));
                }
            }
        }
        values.pop().expect("one collected result")
    }
}

impl<O, C> LocalOperator<O, C> {
    pub(crate) fn evaluated_terms(&self) -> Terms<O, C>
    where
        O: PartialEq + Product<C, Term = O> + Adjoint<C, Term = O>,
        C: Clone + Zero + One + Conjugate<Output = C>,
    {
        OperatorEvaluator::new().evaluate(self, false)
    }
}
