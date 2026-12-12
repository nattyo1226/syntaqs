use alloc::{collections::BTreeMap, vec, vec::Vec};
use core::ptr;
use num_traits::{One, Zero};

mod operator;
pub(super) use operator::OperatorEvaluator;

use super::{
    ProductAction,
    terms::{Collected, Leaf, Polynomial},
};
use crate::expression::local::{LocalOperator, LocalState, OperatorNode, StateNode};
use crate::{Act, Adjoint, Conjugate, coefficient::conjugate};

pub(super) type Ready<S, O, C> = Collected<LocalState<S, O, C>, C>;

impl<S: PartialEq, O, C: Clone + Zero + One> Ready<S, O, C> {
    pub(super) fn expression(&self) -> LocalState<S, O, C> {
        LocalState::sum(self.terms().iter().map(|(c, p)| match c {
            Some(c) => p.scaled(c.clone()),
            None => p.clone(),
        }))
    }
}

enum StateTask<S, O, C> {
    Evaluate(LocalState<S, O, C>),
    Remember(LocalState<S, O, C>),
    Apply(Ready<S, O, C>, LocalOperator<O, C>, bool),
    ThenApply(LocalOperator<O, C>),
    ContinueProduct(ProductAction<LocalOperator<O, C>>),
    Scale(C),
    SumStart,
    SumAdd,
    SumEnd,
}

fn apply_product<S, O, C>(
    tasks: &mut Vec<StateTask<S, O, C>>,
    state: Ready<S, O, C>,
    product: ProductAction<LocalOperator<O, C>>,
) {
    let (operand, adjoint, remaining) = product.advance();
    if let Some(remaining) = remaining {
        tasks.push(StateTask::ContinueProduct(remaining));
    }
    tasks.push(StateTask::Apply(state, operand, adjoint));
}

// Keeping the source handle in the memo prevents address reuse, even when this
// context is reused for several placed local actions in one composite query.
type Memo<S, O, C> = BTreeMap<*const StateNode<S, O, C>, (LocalState<S, O, C>, Ready<S, O, C>)>;
pub(super) struct Evaluator<S, O, C> {
    memo: Memo<S, O, C>,
}
impl<
    S: PartialEq + Act<C, Operator = O, Term = S>,
    O: Adjoint<C, Term = O>,
    C: Clone + Zero + One + Conjugate<Output = C>,
> Evaluator<S, O, C>
{
    pub(super) fn new() -> Self {
        Self {
            memo: BTreeMap::new(),
        }
    }
    pub(super) fn evaluate(&mut self, state: &LocalState<S, O, C>) -> Ready<S, O, C> {
        self.run(StateTask::Evaluate(state.clone()))
    }
    pub(super) fn apply(
        &mut self,
        state: Ready<S, O, C>,
        op: LocalOperator<O, C>,
    ) -> Ready<S, O, C> {
        if state.terms().is_empty() {
            state
        } else {
            self.run(StateTask::Apply(state, op, false))
        }
    }
    fn run(&mut self, first: StateTask<S, O, C>) -> Ready<S, O, C> {
        let mut tasks = vec![first];
        let mut values: Vec<Ready<S, O, C>> = Vec::new();
        let mut sums: Vec<Polynomial<LocalState<S, O, C>, C>> = Vec::new();
        while let Some(task) = tasks.pop() {
            match task {
                StateTask::Evaluate(state) => {
                    let key = ptr::from_ref(state.node());
                    if let Some((_, ready)) = self.memo.get(&key) {
                        values.push(ready.clone());
                        continue;
                    }
                    tasks.push(StateTask::Remember(state.clone()));
                    match state.node() {
                        StateNode::Primitive(_) => values.push(Ready::primitive(state)),
                        StateNode::Scale(s) => {
                            tasks.push(StateTask::Scale(s.coefficient.clone()));
                            tasks.push(StateTask::Evaluate(s.operand.clone()));
                        }
                        StateNode::Sum(s) => {
                            tasks.push(StateTask::SumEnd);
                            for child in s.iter().rev() {
                                tasks.push(StateTask::SumAdd);
                                tasks.push(StateTask::Evaluate(child.clone()));
                            }
                            tasks.push(StateTask::SumStart);
                        }
                        StateNode::Act(a) => {
                            tasks.push(StateTask::ThenApply(a.operator.clone()));
                            tasks.push(StateTask::Evaluate(a.state.clone()));
                        }
                    }
                }
                StateTask::Remember(source) => {
                    self.memo.insert(
                        ptr::from_ref(source.node()),
                        (source, values.last().unwrap().clone()),
                    );
                }
                StateTask::ThenApply(op) => {
                    if !values.last().unwrap().terms().is_empty() {
                        tasks.push(StateTask::Apply(values.pop().unwrap(), op, false));
                    }
                }
                StateTask::ContinueProduct(product) => {
                    if !values.last().unwrap().terms().is_empty() {
                        apply_product(&mut tasks, values.pop().unwrap(), product);
                    }
                }
                StateTask::Apply(state, op, adjoint) => match op.node() {
                    OperatorNode::Scale(s) => {
                        let c = s.coefficient.clone();
                        tasks.push(StateTask::Scale(if adjoint { conjugate(c) } else { c }));
                        tasks.push(StateTask::Apply(state, s.operand.clone(), adjoint));
                    }
                    OperatorNode::Sum(s) => {
                        tasks.push(StateTask::SumEnd);
                        for child in s.iter().rev() {
                            tasks.push(StateTask::SumAdd);
                            tasks.push(StateTask::Apply(state.clone(), child.clone(), adjoint));
                        }
                        tasks.push(StateTask::SumStart);
                    }
                    OperatorNode::Product(_) => {
                        apply_product(&mut tasks, state, ProductAction::new(op, adjoint));
                    }
                    OperatorNode::Adjoint(a) => {
                        tasks.push(StateTask::Apply(state, a.operand.clone(), !adjoint))
                    }
                    OperatorNode::Primitive(p) if adjoint => tasks.push(StateTask::Apply(
                        state,
                        LocalOperator::from_terms(p.adjoint().map(LocalOperator::primitive)),
                        false,
                    )),
                    OperatorNode::Primitive(op) => {
                        let mut terms = Vec::new();
                        for (outer, p) in state.terms() {
                            Ready::add_rule(&mut terms, outer.clone(), p.value().act(op));
                        }
                        values.push(Ready::finish(terms));
                    }
                },
                StateTask::Scale(c) => {
                    let state = values.pop().unwrap();
                    values.push(state.scaled(c));
                }
                StateTask::SumStart => sums.push(Vec::new()),
                StateTask::SumAdd => {
                    let state = values.pop().unwrap();
                    state.add_to(sums.last_mut().unwrap());
                }
                StateTask::SumEnd => values.push(Ready::finish(sums.pop().unwrap())),
            }
        }
        values.pop().expect("one normalized result")
    }
}

impl<S, O, C> LocalState<S, O, C> {
    pub(crate) fn evaluated_terms(&self) -> Ready<S, O, C>
    where
        C: Clone + Zero + One + Conjugate<Output = C>,
        S: PartialEq + Act<C, Operator = O, Term = S>,
        O: Adjoint<C, Term = O>,
    {
        Evaluator::new().evaluate(self)
    }
    /// Evaluates actions and collects PartialEq-matching primitive terms after
    /// every action, without choosing a basis or requiring operator Product.
    /// Action-free inputs are collected too. Only exact-zero coefficients are
    /// removed; primitive linear dependence is left to basis expansion.
    pub fn evaluate(&self) -> Self
    where
        C: Clone + Zero + One + Conjugate<Output = C>,
        S: PartialEq + Act<C, Operator = O, Term = S>,
        O: Adjoint<C, Term = O>,
    {
        if matches!(self.node(), StateNode::Primitive(_)) {
            return self.clone();
        }
        self.evaluated_terms().expression()
    }
}
