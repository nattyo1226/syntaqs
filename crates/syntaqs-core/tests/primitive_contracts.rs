//! Primitive capabilities and index structure are independent.

use core::num::NonZeroUsize;
use syntaqs_core::{
    algebra::Identity, basis::dim_op, basis::dim_state, expression::local::LocalOperator,
    expression::local::LocalState, space::Dimension, space::DimensionOverflow, space::HilbertSpace,
};

struct Ket;
struct Op;
struct OtherKet;
struct OtherOp;
struct Opaque;

impl Identity for Op {
    fn identity() -> Self {
        Self
    }
}
impl Dimension for Ket {
    fn dim() -> Result<NonZeroUsize, DimensionOverflow> {
        Ok(NonZeroUsize::new(3).unwrap())
    }
}
impl Dimension for Op {
    fn dim() -> Result<NonZeroUsize, DimensionOverflow> {
        Ok(NonZeroUsize::new(9).unwrap())
    }
}

#[test]
fn unrelated_primitive_types_share_and_bind_the_same_index_structure() {
    let factor = HilbertSpace::factor(7u8);
    // Neither coefficient nor primitives implement numeric rules or Clone.
    let first = LocalState::<Ket, Op, Opaque>::primitive(Ket)
        .at(&factor)
        .unwrap();
    let second = LocalState::<OtherKet, OtherOp, Opaque>::primitive(OtherKet)
        .at(&factor)
        .unwrap();
    assert!(first.space().shares_node_with(second.space()));
    let op = LocalOperator::<Op, Opaque>::primitive(Op::identity())
        .at(&factor)
        .unwrap()
        .bind(&factor)
        .unwrap();
    let other = LocalOperator::<OtherOp, Opaque>::primitive(OtherOp)
        .at(&factor)
        .unwrap()
        .bind(&factor)
        .unwrap();
    assert!(op.space().unwrap().shares_node_with(other.space().unwrap()));
    assert!(first.act(&op).unwrap().space().shares_node_with(&factor));
    assert!(
        second
            .act(&other)
            .unwrap()
            .space()
            .shares_node_with(&factor)
    );
}

#[test]
fn span_queries_distinguish_state_and_operator_spaces_without_squaring_twice() {
    assert_eq!(dim_state::<Ket>(), Ok(3));
    assert_eq!(dim_op::<Op>(), Ok(9));
    let space =
        HilbertSpace::tensor_all([HilbertSpace::factor(1u8), HilbertSpace::factor(2)]).unwrap();
    assert_eq!(space.dim::<Ket>(), Ok(9));
    assert_eq!(space.dim::<Op>(), Ok(81));
    // Querying a dimension does not attach its primitive type to the space.
    assert_eq!(space.dim_with(NonZeroUsize::new(2).unwrap()), Ok(4));
    assert_eq!(space.indices().copied().collect::<Vec<_>>(), [1, 2]);
}

struct Overflow;
impl Dimension for Overflow {
    fn dim() -> Result<NonZeroUsize, DimensionOverflow> {
        Err(DimensionOverflow)
    }
}

#[test]
fn local_dimension_errors_are_requested_only_for_queries_on_actual_factors() {
    let space = HilbertSpace::factor(0u8);
    let state = LocalState::<Overflow, Op, Opaque>::zero()
        .at(&space)
        .unwrap();
    assert!(state.space().shares_node_with(&space));
    assert_eq!(dim_state::<Overflow>(), Err(DimensionOverflow));
    assert_eq!(dim_op::<Overflow>(), Err(DimensionOverflow));
    assert_eq!(space.dim::<Overflow>(), Err(DimensionOverflow));
    assert_eq!(HilbertSpace::<u8>::unit().dim::<Overflow>(), Ok(1));
}

#[test]
fn identities_share_a_trait_without_numeric_or_unrelated_primitive_bounds() {
    fn identity<T: syntaqs_core::algebra::Identity>() -> T {
        T::identity()
    }

    let _: Op = identity();
    let local: LocalOperator<Op, Opaque> = identity();
    let factor = HilbertSpace::factor(0u8);
    assert!(local.at(&factor).is_ok());
    let _: LocalOperator<Op, Opaque> = LocalOperator::product([]);

    // Neither index, operator primitive nor coefficient has any capabilities.
    let unbound: syntaqs_core::expression::composite::Operator<Opaque, OtherOp, Opaque> =
        identity();
    assert!(unbound.space().is_none());
    let composite: syntaqs_core::expression::composite::Operator<u8, OtherOp, Opaque> = identity();
    assert!(
        composite
            .bind(&factor)
            .unwrap()
            .space()
            .unwrap()
            .shares_node_with(&factor)
    );
}

#[test]
fn moved_common_parts_and_dimension_capabilities_keep_their_public_paths() {
    fn dim<P: syntaqs_core::space::Dimension>() -> usize {
        P::dim().unwrap().get()
    }
    assert_eq!(dim::<Ket>(), 3);
    assert_eq!(dim::<Op>(), 9);
    let terms = syntaqs_core::expression::parts::linear_combination::LinearCombination::term(
        Opaque, OtherOp,
    );
    let _: syntaqs_core::expression::parts::linear_combination::LinearCombination<OtherOp, Opaque> =
        terms;
}

#[test]
fn local_trace_accepts_an_operator_without_identity() {
    use syntaqs_core::{
        algebra::{Adjoint, Product, Trace},
        expression::parts::linear_combination::LinearCombination as Lc,
    };

    #[derive(PartialEq)]
    struct MatrixUnit(u8, u8);

    impl Product<f64> for MatrixUnit {
        type Term = Self;
        fn product(&self, rhs: &Self) -> Lc<Self, f64> {
            if self.1 == rhs.0 {
                Lc::primitive(Self(self.0, rhs.1))
            } else {
                Lc::zero()
            }
        }
    }

    impl Adjoint<f64> for MatrixUnit {
        type Term = Self;
        fn adjoint(&self) -> Lc<Self, f64> {
            Lc::primitive(Self(self.1, self.0))
        }
    }

    impl Trace<f64> for MatrixUnit {
        fn trace(&self) -> f64 {
            f64::from(self.0 == self.1)
        }
    }

    let off_diagonal = LocalOperator::<_, f64>::primitive(MatrixUnit(0, 1));
    let expression = (off_diagonal.adjoint() * &off_diagonal).scaled(3.0) + off_diagonal;
    assert_eq!(expression.trace(), 3.0);
}

#[test]
fn local_identity_uses_primitive_rules_without_dimension_queries() {
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
    use syntaqs_core::{
        algebra::Act, algebra::Adjoint, algebra::InnerProduct, algebra::Product, algebra::Trace,
        expression::parts::linear_combination::LinearCombination as Lc,
    };

    static ACTIONS: AtomicUsize = AtomicUsize::new(0);
    static PRODUCTS: AtomicUsize = AtomicUsize::new(0);
    static ADJOINTS: AtomicUsize = AtomicUsize::new(0);
    #[derive(PartialEq)]
    struct UnitState;
    #[derive(PartialEq)]
    struct UnitOperator;
    impl syntaqs_core::algebra::HomogeneousParity for UnitOperator {
        fn parity(&self) -> syntaqs_core::algebra::Parity {
            syntaqs_core::algebra::Parity::Even
        }
    }
    impl syntaqs_core::algebra::ParityOperator for UnitOperator {
        fn parity_operator() -> Self {
            Self
        }
    }
    impl Identity for UnitOperator {
        fn identity() -> Self {
            Self
        }
    }
    impl Act<f64> for UnitState {
        type Operator = UnitOperator;
        type Term = Self;
        fn act(&self, _: &UnitOperator) -> Lc<Self, f64> {
            ACTIONS.fetch_add(1, Relaxed);
            Lc::primitive(Self)
        }
    }
    impl InnerProduct<f64> for UnitState {
        fn inner_product(&self, _: &Self) -> f64 {
            1.0
        }
    }
    impl Product<f64> for UnitOperator {
        type Term = Self;
        fn product(&self, _: &Self) -> Lc<Self, f64> {
            PRODUCTS.fetch_add(1, Relaxed);
            Lc::primitive(Self)
        }
    }
    impl Adjoint<f64> for UnitOperator {
        type Term = Self;
        fn adjoint(&self) -> Lc<Self, f64> {
            ADJOINTS.fetch_add(1, Relaxed);
            Lc::primitive(Self)
        }
    }
    impl Trace<f64> for UnitOperator {
        fn trace(&self) -> f64 {
            1.0
        }
    }

    let identity = LocalOperator::<UnitOperator, f64>::identity();
    let state = LocalState::primitive(UnitState);
    assert_eq!(state.act(&identity).inner_product(&state), 1.0);
    assert_eq!(ACTIONS.load(Relaxed), 1);
    assert_eq!((identity.clone() * &identity).trace(), 1.0);
    assert_eq!(PRODUCTS.load(Relaxed), 1);
    assert_eq!(identity.adjoint().trace(), 1.0);
    assert_eq!(ADJOINTS.load(Relaxed), 1);
}

#[test]
fn canonical_paths_and_prelude_expose_the_same_contracts() {
    use std::any::TypeId;
    use syntaqs_core::{algebra, expression, prelude, space};
    struct Primitive;
    impl space::Dimension for Primitive {
        fn dim() -> Result<std::num::NonZeroUsize, space::DimensionOverflow> {
            Ok(std::num::NonZeroUsize::MIN)
        }
    }
    fn require_dimension<T: space::Dimension>() {}
    require_dimension::<Primitive>();
    assert_eq!(
        TypeId::of::<prelude::LinearCombination<(), i32>>(),
        TypeId::of::<expression::parts::linear_combination::LinearCombination<(), i32>>()
    );
    assert_eq!(
        TypeId::of::<prelude::State<u8, (), (), i32>>(),
        TypeId::of::<expression::composite::State<u8, (), (), i32>>()
    );
    assert_eq!(algebra::Parity::Even, algebra::Parity::Even);
}
