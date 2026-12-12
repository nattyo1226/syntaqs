# Basis expansion, coordinates, and enumeration

Updated: 2026-12-12

## 1. Scope and contract

`BasisElements<P>` defines the ordered primitive members of a complete basis.
`Basis<P, C>` extends it with the coefficients of a primitive in that order.
Core uses the members to enumerate tensor-product bases and extends the
expansion rules to whole expressions and sparse coordinates.

Core owns basis capabilities, whole-expression expansion, composite bases, and coordinates. Concrete algebras implement local bases and primitive expansion rules; export stores the resulting coefficients in numerical containers.

A basis value such as `CartesianBasis` has one member order for each primitive
type it supports. Calls such as `SzBasis.element(0)` need only `BasisElements`
in scope. Each expansion implementation supplies the numeric bounds it needs.
Each built-in spin and fermion basis defines its order in a single member
array. Element lookup and reverse lookup use that array. Expansion rules
refer to basis members by name when selecting their coordinates.

| Processing | State primitive `S` | Operator primitive `O` |
| --- | --- | --- |
| Lookup and enumeration | `B: BasisElements<S>` | `B: BasisElements<O>` |
| Expansion and coordinates | `B: Basis<S, C>` | `B: Basis<O, C>` |

Local basis elements are a linearly independent, complete subset of the corresponding primitives, not arbitrary expressions. Orthonormality is not required, and the full primitive set may be dependent.

Users determine the local algebra, its definition parameters, and whether the
target is a state or operator; the primitive type parameter establishes which
members the basis uses (see [local algebra](local-structure.md)).

Composite bases apply one local basis to all factors of the same `S`/`O` types,
without per-factor basis choices (see
[local algebra and basis extensions](../future-work.md#21-local-algebra-and-basis-extensions)).
This is an API and storage scope decision rather than a mathematical consequence
of homogeneous primitive types. A custom algebra's basis can be used in a
separate homogeneous system.

## 2. Element access and expansion

| Trait | Method | Result and contract |
| --- | --- | --- |
| `BasisElements<P>` | `element(&self, index: usize)` | `Some(P)` for a basis element within range, `None` outside the basis. |
| `BasisElements<P>` | `index(&self, primitive: &P)` | `Some(usize)` for a basis member, `None` for a nonmember. |
| `BasisElements<P>` | `elements(&self)` | Lazily yields owned elements in index order. The default calls `element()`. |
| `Basis<P, C>` | `expand_indices(&self, primitive: &P)` | `LinearCombination<usize, C>` with zero-based indices and coefficients. |

For `B={b_0,…,b_(n−1)}` and every target primitive p:

```math
p=\sum_{\mu=0}^{n-1}c_\mu(p)b_\mu.
```

Independence makes these coefficients unique. Expansion represents the whole object without projection/pruning. Nonmembers expand but have no index identifying themselves.

`expand(&self, primitive: &P)` returns `Result<LinearCombination<P, C>, BasisError>`.
It maps each index to an owned basis element and preserves the coefficients and
term order. A missing element returns `InvalidEnumeration`. Indices represent
coordinates in the selected basis independently of factor identity and
primitive ordering.

## 3. Deriving basis sizes

Derive sizes from local structure and target kind. For local Hilbert dimension d:

| Space | Basis size |
| --- | --- |
| State space | d |
| Full operator space | d² |

Basis has no independent size capability. Convenience queries also derive these values, rather than defining size by primitive variant count or a completed iterator count.

This contract assumes complete bases, excluding subspace/projection and fermion-even-only bases. `dim_state<S>()`/`dim_op<O>()` query Dimension and return `Result<usize, DimensionOverflow>`. O already has span dimension d² and is not squared again. Representability errors occur at queries, not storage/construction.

## 4. Capability consistency

- Enumerate each basis element once; element k has index k.
- Enumeration and indexing agree for the same definition/parameters.
- Enumeration count equals the derived dimension.
- A basis member expands to its index with coefficient 1.
- Every index returned by `expand_indices()` is in the local basis range.
- Preserve primitive linear relations, giving mathematically identical coordinates for equivalent expressions.

These laws, independence, and completeness are implementation contracts and verification obligations, not runtime automatic proofs over every possible primitive. Precision, special values, and comparisons follow [numerics](numerics.md).

## 5. Expressions, coordinates, and numerical conversion

Core extends `Basis::expand_indices()` linearly to expressions. It evaluates
local and composition rules and aggregates contributions with equal basis
indices. Both expression queries use the resulting indexed coefficients.

Choose the result according to how it will be used:

| Operation | Result and purpose |
| --- | --- |
| `expand(&basis)` | An ordinary expression in selected basis members, usable in further algebra. |
| `coordinates(&basis)` | Aggregated sparse coefficients with basis/space interpretation, suitable for numerical conversion. |
| Ordinary evaluation | Actions or scalar contractions from local rules, without selecting a basis. |

Both basis operations preserve the input. Coordinates are mathematically unique
without requiring an optimal expression normal form or a prior call to expand.
The API does not require separate single-component access or unaggregated
contribution enumeration. Section 7 defines the result interfaces and numbering.

Inner products, Gram matrices, and dual bases may implement expansion, but are
not mandatory `Basis` capabilities. Direct rules suffice even for
non-orthonormal bases, without a shared generic Gram solver or extra numeric
dependency. Operator inner products use the
[dimension-normalized Hilbert–Schmidt (HS) inner product](primitive-expression.md#41-dimension-normalized-hilbertschmidt-inner-products),
`Tr(A†B)/D`, where `D` is the action-space dimension.

For a complete Hermitian basis with `Tr(B_mu B_nu) = D δ_{mu,nu}`, coefficients
are `a_mu = Tr(B_mu A)/D`. Tensor products of normalized orthonormal local
operator bases stay orthonormal under total-dimension-normalized HS.
Verification checks graded orthogonality against ordinary action matrices with
parity strings as well.

Ordinary evaluation/coordinates do not approximately discard components. Explicit pruning remains [future expression work](../future-work.md#22-expression-and-space-operations).

Basis processing expands only the parts required by the explicit request and
aggregates by basis index, without a complete numerical matrix intermediate.

Distribution, local multiplication, and coefficient handling are internal expansion steps, not independently selectable simplification APIs. Follow [numerics](numerics.md); comparison tolerances never silently discard components.

### 5.1. Composite tensor-product bases

Apply one local basis uniformly in Hilbert-space factor order, using state bases for states and operator bases for operators. Core derives the composite basis from the local basis and space; callers construct no separate object. Custom multi-factor or entangled bases are outside this contract, without limiting representable objects because each local basis is complete.

Composite bases use mixed-radix order with the rightmost factor varying
fastest. For local indices `s_i` and local dimensions `d_i` (all equal when
every factor shares the same local basis), flat indices are defined as:

```math
\operatorname{index}(s_0,\ldots,s_{N-1})
=\sum_{i=0}^{N-1}s_i\prod_{j=i+1}^{N-1}d_j.
```

Two spin-1/2 `SzBasis` factors enumerate `|up,up>`, `|up,down>`, `|down,up>`,
`|down,down>` at indices 0, 1, 2, 3, shared by dense and sparse output.

Sizes multiply. Grouping changes parentheses only, not coordinates for equal
factors, bases, and order. The empty tensor basis is `{1}` and a singleton uses
its local basis.

Graded operator bases follow [composite composition](composite-expression.md).
Operator tensor notation expresses mathematical rules, not another constructor
or node. Operations process only the needed elements and components rather than
materializing all elements. Choosing bases does not change factor order or
compatibility.

### 5.2. Expansion returns ordinary expression trees

The basis is an operation input, not expression metadata. Expansion transfers
local LinearCombination results into ordinary syntax in selected members, with
no basis labels, coordinate containers, expanded markers, or caches on the tree.
It preserves indices, local algebra, and definite state/ambient spaces. Original
sources are not automatically retained.

Expanded expressions support products, actions, inner products, traces, and expansion again. Re-expanding in a different basis needs neither previous basis metadata nor a separate tree basis-change mechanism. Direct expansion and re-expansion have equal mathematical coordinates, subject to ordinary floating-point ordering differences.

Numerical vectors/matrices require a definite basis/order for interpretation, distinct from storing basis metadata on expression trees.

## 6. CartesianBasis example and verification

Spin-1/2 `CartesianBasis` implements `Basis` for operators in order
`{I, Sx, Sy, Sz}` under [local conventions](local-structure.md#6-spin-12-conventions):

| Primitive | Expansion | Index |
| --- | --- | --- |
| `I` | `I` | `0` |
| `Sx` | `Sx` | `1` |
| `Sy` | `Sy` | `2` |
| `Sz` | `Sz` | `3` |
| `Sp` | `Sx + i Sy` | `None` |

State dimension `d = 2` gives operator basis size `d² = 4`. Expanding `Sp + Sm`
in `CartesianBasis` collects coefficients to give `2 Sx`; expanding `Sx Sx`
evaluates the local product to give `I/4`. Re-expansion without basis metadata
is illustrated by expanding `Sx` into `(Sp + Sm)/2` in `LadderBasis`
(`{I, Sp, Sm, Sz}`) and recovering `Sx` in `CartesianBasis`.

Verification covers enumeration/index/expansion consistency, equal coordinates
for equivalent primitive expressions, member-only outputs across `SzBasis`,
`CartesianBasis`, and `LadderBasis` at both precisions, custom local algebras
and non-orthonormal bases, unchanged inputs and retained spaces, grouping-independent
composite coordinates, rightmost-fastest order, and empty/singleton spaces.

## 7. Public APIs

### 7.1. Expansion and aggregated coordinates

| Target | API | Result |
| --- | --- | --- |
| LocalState / LocalOperator | `expand(&basis)` | Same local expression type, aggregated in the basis. |
| State | `expand(&basis)` | Ordinary state sharing its original space. |
| Operator | `expand(&basis)` | Ordinary operator on its binding; unbound is an error. |
| Operator | `expand_in(&basis, &ambient)` | Ordinary operator bound to the explicit, preferred space. |
| Local expressions / State / Operator | `coordinates(&basis)` | Independent aggregated sparse Coordinates. |
| Operator | `coordinates_in(&basis, &ambient)` | Coordinates using the preferred explicit space. |

All return `Result<_,BasisError>`, applying the same local basis to all factors after evaluating local rules. States use their own space. Operators prefer explicit space, then binding. Composite operator queries require `I: Ord` and share a factor position lookup across membership checks, graded ordering, and coordinate placement. They use primitive `PartialEq` to collect terms and coefficient `PartialEq` to match common blocks. The selected basis applies to identity spectators too. Zero retains its selected space as an empty sum. Zero-factor states and operators use unit and scalar identity syntax respectively.

State evaluation collects natural-state terms using PartialEq before basis
expansion, without primitive Product. Local state queries require coefficient
One. Composite state queries additionally require `I: Ord` and coefficient
`PartialEq`. Local and composite operator queries collect matching primitives before
applying basis rules. They require `O: PartialEq + Identity`, Product and Adjoint.
Coefficient capabilities include Clone, Zero, One, multiplication and conjugation.
Only surviving terms invoke expansion rules. Shared processing needs neither Float nor division, though
concrete rules and bases may. Ordinary action, inner product, and trace operate
independently of a basis.

Composite operator queries first validate the original expression, then use
[operator block evaluation](composite-expression.md#117-operator-block-evaluation)
to resolve products, adjoints, graded signs, and exact cancellation. Operator
generation shares spectator identity expansion and emits complete contributions
for the surviving terms.

### 7.2. Coordinate interpretation and indices

`Coordinates<'b,B,C,H=()>` borrows the basis and owns coefficients. H is () locally or a shared HilbertSpace<I> for composites. It does not borrow its source expression and remains usable after that expression is dropped while the basis lives.

Coordinates does not retain a primitive type parameter. If B implements Basis for multiple primitives, callers determine interpretation from the source type/context; expression export has that information.

- `basis()`, `space()`, `factor_count()`, and `dim_local()` expose basis, space, and order interpretation.
- `entries()` returns unique `(&[usize], &C)` in basis order, one local basis digit per ordered factor. Local expressions have one digit; zero-factor spaces have an empty sequence.
- `flat_entries()` yields `Result<(usize, &C), DimensionOverflow>` using rightmost-fastest mixed radix and per-entry overflow checks. The empty index is zero.
- `into_flat_entries()` moves each coefficient without a `Clone` bound and yields `Result<(usize, C), DimensionOverflow>`. Both flat iterators report the exact remaining length and use the same checked calculation.
- `dim()` checks total coordinate dimension. Retaining or enumerating entries or expanding does not require that dimension to fit; small flat indices remain available despite global overflow.
- `len()` and `is_empty()` describe stored entries; `into_entries()` moves digit sequences and coefficients out in basis order.

For `2(Up⊗Down)+3(Up⊗Down)−(Down⊗Up)`, SzBasis coordinates are 5 at `[0,1]` and −1 at `[1,0]`, with flat indices 1 and 2.

Internally, `BTreeMap` aggregates sparse digit keys. Exact zeros are removed
during aggregation and composite state scaling. Every index returned by a
reached basis rule is checked against the local dimension, including indices
with zero coefficients. `LinearCombination` preserves order, duplicates, and
zero coefficients. Coordinates store the aggregated sparse coefficients.

#### State coordinate generation

A composite state query reuses validated basis conversions for equal local
primitives. Each tensor child contributes a choice of an entire digit tuple,
preserving correlations inside that block. A reusable key holds the selected
tuples in factor order. The tensor traversal writes completed coordinates into
the result map. Sums aggregate overlapping coordinates before their maps are
used as tensor children.

#### Operator coordinate generation

The generator receives specified primitives in ambient position order with
graded signs resolved. It reuses the indexed conversion of each specified
primitive and expands identity at the first spectator gap in the query.
A local product evaluated to the natural identity uses the same spectator
expansion.

For a single-component identity `I = gamma B_q`, a reusable working key starts
with digit q at every factor. Only specified positions are overwritten, then
restored for the next term. Coefficient multiplication follows ambient order,
including gamma at each spectator when gamma differs from one. Multiplying
gamma in sequence avoids the additional overflow or underflow that can arise
from computing powers first.
For a multi-component identity, all spectator
axes borrow the same choices and an iterative traversal enumerates required
combinations. Single-choice products use a direct path; general enumeration uses
an explicit work stack. No spectator tensor map or factor-by-factor coordinate
prefix maps are constructed.

Every complete contribution enters one final sparse accumulator. Full-length
keys and genuinely large basis output retain their storage and enumeration
costs.

For each surviving term, the generator validates the specified factors and the
first needed spectator identity in ambient order. An empty basis conversion at
one factor still leaves the other conversions subject to validation.

Operator coordinates are operator-basis coefficients, distinct from action matrices. [Export](export.md) stores coordinates numerically and generates action-matrix columns by applying operators to state-basis inputs.

#### Reconstructing expanded expressions

`expand()` resolves only the basis indices that remain after aggregation. It
shares a local basis-expression node for each index and a placed node for each
pair of factor position and index. Each term uses those shared nodes in a
state tensor or ordered operator product on the selected space.

### 7.3. Lazy composite enumeration

`HilbertSpace::basis_states::<S,O,C,B>(&basis)` and `basis_operators::<O,C,B>(&basis)` lazily enumerate ordinary states and bound operators from one local basis, returning `Result<impl Iterator<Item=Result<Expression,BasisError>>,BasisError>`. No separate composite basis object is needed.

Generation requires `Dimension` on the primitive and `BasisElements` on the
basis. The caller selects `C` through the result type or generic arguments.
Enumeration shares factor handles and reads owned elements directly from the
basis. It requires no index comparison, primitive cloning, primitive algebra
rules, or coefficient arithmetic. The iterator follows leaf order and increments
digit sequences without computing a total count, allowing initial elements of
huge spaces. The rightmost digit changes fastest, and the unit space yields one
unit element.

### 7.4. Errors and examples

`BasisError` distinguishes missing membership (`NonBasisElement`), out-of-range
indices (`IndexOutOfBounds`), missing elements or inconsistent ordering and
counts (`InvalidEnumeration`), dimension overflow (`Dimension`), and invalid
expression spaces (`Expression`). Core validates placements before applying
basis rules to terms that survive evaluation and collection. `coordinates()`
checks the local index bounds. Expression expansion and lazy composite
enumeration also check the retrieved element against `index()` when they
materialize it.

`BasisElements`, `Basis`, `BasisError`, and `Coordinates` are defined in
`syntaqs_core::basis`, and the core prelude exports both traits. See the
[custom basis tests](../../crates/syntaqs-core/tests/basis.rs),
[basis expansion example](../../examples/src/bin/basis_expansion.rs), and
[CartesianBasis example and verification](#6-cartesianbasis-example-and-verification).

## 8. Graded bases

Tensor state bases add no sign and preserve space kind in enumeration,
expansion, and coordinates. Operator bases are factor-ordered placement
products: `expand`, `coordinates`, and their explicit-space variants use
intrinsic sorted terms rather than ordinary action matrices containing parity
strings, and reconstruct placements bound to the original space so action and
coordinates are preserved under re-expansion.

For example, for second-mode annihilation `c_1`, intrinsic `I ⊗g a` has
coefficient `1` while its ordinary state-basis matrix is `P ⊗ a`; reconstructing
ordinary `P_0 a_1` placements would insert `P` twice and is invalid for
operator coordinates. `basis_operators` enumerates ordered placements without
local `Product` evaluation or full matrices.

The empty basis `{1}`, rightmost-fastest order, and non-orthonormal state bases
retain the same contracts. See
[common evaluation bounds](composite-expression.md#42-shared-apis-and-minimal-capabilities)
and [intrinsic/ordinary representations](composite-expression.md#111-intrinsic-terms-and-ordinary-representations).
