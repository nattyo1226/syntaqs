# Recursive Hilbert spaces

Updated: 2026-12-12

## 1. Scope and contract

`HilbertSpace<I>` records factor identities, their order, and ordinary or graded
tensor grouping. It is independent of local algebra, dimensions, and basis
choice, allowing the same space structure to support different primitive-typed
systems. Space construction does not require geometry; see
[section 9](#9-public-apis) for the public API.

A space is either a basic factor or an ordered tensor product of child spaces.
Its grouping is the tree's parenthesization. Construction, enumeration,
compatibility, and subsystem checks inspect this structure. Explicit
`flatten()` and `tensor_flatten()` remove one level of grouping. `Factor` and
`Tensor` name private node variants behind the public `HilbertSpace` handle.

Spaces store no local algebra types. Primitive and coefficient type parameters
(`S`, `O`, `C`) on expressions enforce homogeneous composition; sharing space
structure does not allow implicit mixing of primitive types.

## 2. Factors and tensors

`HilbertSpace` is the single public space type. A degree of freedom is its
indexed `Factor` leaf, without a separate degree-of-freedom type or conversion
to a one-factor space. Leaves are retained and shared for tensor inputs and
placement. Local placement requires a basic factor and does not infer one from
a tensor; see [section 9](#9-public-apis) for constructors and accessors.

| Object | Information and role |
| --- | --- |
| `Factor` | An indexed leaf; local dimensions come from query inputs. |
| `Tensor` | Ordinary/graded kind and ordered child spaces, which may be factors or tensors. |

```text
Hilbert space
├─ Factor(Index)
└─ Tensor(tensor kind, ordered child Hilbert spaces)
```

`dim::<P>()` applies the span dimension of `P: Dimension` to each leaf;
`dim_with(dim_local)` supplies the local dimension explicitly. Both methods use
checked exponentiation with the stored factor count. An empty tensor has
dimension one without querying the primitive dimension.

Total dimension need not fit `usize` for construction. Dimension queries use
checked arithmetic and return `Result<usize, DimensionOverflow>`.
Compatibility, subsystem checks, and matrix-free actions, inner products, and
traces do not require an integer total dimension.

```math
\dim \operatorname{Tensor}(k;\mathcal H_1,\ldots,\mathcal H_n)
=\prod_{j=1}^{n}\dim\mathcal H_j,
\qquad
\dim\mathcal H_{\varnothing}=1.
```

Bases are chosen separately. Building trees or enumerating factors does not expand all bases, expressions, or matrices.

## 3. Indices and factor order

Only factors carry degree-of-freedom indices. Tensor construction issues no extra identity. Supply previously issued indices under the [index contract](index.md); construction, cloning, and reuse do not issue them implicitly.

Factor order is the left-to-right leaf order, available as an ordered index sequence, independent of index value ordering. Binary tensor products place left-operand leaves before right-operand leaves.

Duplicate checks cover every basic leaf, including combining a parent with its internal factor or using a shared subspace twice. Retaining multiple descriptions of an existing factor is distinct from adding it independently twice.

## 4. Stored trees and compatibility

Retain caller-selected grouping without mandatory flattening at construction. Traverse factors when needed under these identifications:

- Empty tensors of either kind identify with the same one-dimensional unit space; its state 1 is even in graded composition.
- A singleton tensor identifies with its child.
- Products of the same kind are associative for compatibility; changing parentheses alone has no effect.
- An indexed one-dimensional factor remains distinct from an empty tensor; dimension alone does not remove identity.

Spaces are compatible when their basic indices, order, and effective tensor structures match under those rules. Expressions hold primitive types/rules; space comparison has no definition label. Grouping alone does not affect compatibility, and neither object identity nor dimension alone establishes it.

Reject a single space whose ordinary/graded mixture remains after unit/singleton identification. Compatibility does not change kinds.

`flatten()` replaces each immediate tensor child with that child's ordered
children. An immediate empty tensor contributes no children. The operation
preserves the factor handles, their order, and the effective kind. When
promotion makes a wrapper's kind effective, the wrapper adopts the original
effective kind. For example, `T_o(T_g(a,b)).flatten()` gives `T_g(a,b)`.
Deeper grouping remains until another call. Factors and tensors whose
immediate children are all factors share their original node. A new tensor
root shares the original factor-position index.

`a.tensor_flatten(&b)` directly constructs the group structure of
`a.tensor(&b)?.flatten()`. The graded and explicit-kind forms follow the
same rule. Construction tests the original operands for mixed kinds and
duplicate indices in that order. Their factor-position tables provide the
entries for the resulting root because promotion preserves factor positions.

These rules concern mathematical compatibility, not mandatory deletion of stored/displayed grouping. Numeric precision, scalars, and grading conditions are also checked separately under [numeric conventions](numerics.md).

## 5. Grouping, geometry, and local composite algebras

Callers represent a site's multiple degrees of freedom as internal tensor factors. Core manages trees; Chain stores only site count and boundary. Callers manage site-ordered spaces, ambient spaces, and grouping without internal labels or mandatory geometry.

```text
Global space: Tensor
├─ Tensor                         ← Mapped to site 0 by the placement layer
│  ├─ Factor(Index u0, mode)      ← Factor 0 within the Site
│  └─ Factor(Index d0, mode)      ← Factor 1 within the Site
└─ Tensor                         ← Mapped to site 1 by the placement layer
   ├─ Factor(Index u1, mode)      ← Factor 0 within the Site
   └─ Factor(Index d1, mode)      ← Factor 1 within the Site
```

In this spinful example, multi-factor tensors are graded and leaf order is `u0, d0, u1, d1`. Placement/model construction maps site and internal order explicitly to that sequence; core uses the supplied child order.

Local composite algebras use the same recursive space structure. Shared composition/evaluation combines child products, actions, inner products, adjoints, traces, and grading under [local-expression responsibilities](primitive-expression.md). Grouping does not require new basic primitives or rules.

A composite space carries the conceptual responsibility for consistent composition from child structures, factor order, and product kind. Shared machinery preserves local contracts under associativity and unit/singleton identification without a separate composite-structure type. See [composite expressions](composite-expression.md) for capability and embedding contracts.

## 6. Subsystem checks

Subsystem here means a space made of tensor factors, not a general linear subspace or state embedding map.

For valid K and H, K is a subsystem of H when:

1. Every basic index of K exists in H.
2. K's factor sequence is a subsequence of H's, preserving relative order without permutation.
3. Effective product kinds agree after unit/singleton identification. A multi-factor K must have H's kind; empty/single-factor cases follow section 4.

K need not be a stored subtree or a contiguous factor range. Callers may construct K from retained factors. H is its own subsystem; the empty tensor is a subsystem of every space. An indexed one-dimensional factor requires its matching index.

Precision compatibility is separate and checked at operation boundaries under [numerics](numerics.md). Subsystem checks compare two supplied structures without extracting or regrouping spaces.

## 7. Enumeration and immutable sharing

Callers retain constructed leaf or tensor spaces for later action targets or
future operations such as [partial trace](../future-work/partial-trace.md).
Three lazy enumerations inspect existing structure:

| Capability | Enumerates | Order and contract |
| --- | --- | --- |
| Tensor children | Immediate child spaces | Construction order, retaining nested grouping. |
| Leaves | Actual factor handles inside nesting | Borrowed in factor order through `leaves()`; a leaf yields itself, an empty tensor yields nothing. |
| Indices | Every factor index in the nested tree | Left-to-right factor order; one for a factor, none for an empty tensor. |

Iterators primarily borrow: `children()` reads direct children, `leaves()` all
factor handles, and `indices()` all indices (see [section 9](#9-public-apis)).
Factors and empty tensors have no direct children. No eager collection is
required. Enumeration reads stored grouping regardless of mathematical
identifications, without modifying spaces, indices, local structure, or
grouping and without expression, basis, or matrix expansion.

This inspects existing structure rather than extracting a new subsystem; see
[geometry](geometry.md) for how site-ordered spaces connect to geometry and
model construction.

Embedding checks the specified index against ambient basic factors. A tensor
node shares an immutable table of factor handles and their positions in leaf
order, sorted by index for binary search. Placement validation and operator
evaluation use this lookup under the [composite expression contracts](composite-expression.md).
The public `Eq`-based membership and subsystem queries still accept indices
without an ordering operation.

`HilbertSpace` shares immutable nodes through `Arc`. Cloning preserves indices
and avoids deep copies. Traversal and final-owner destruction use explicit work
stacks rather than depth-proportional recursion. Ordinary compatibility compares
leaf sequences; subsystems use ordered subsequences without changing stored
trees.

## 8. Examples and verification

Let a, b, c be distinct compatible factors of one local structure; `T_o` and `T_g` denote ordinary/graded tensors, and E an empty tensor. Graded examples describe implemented behavior, not heterogeneous local algebras.

| Object / operation | Result |
| --- | --- |
| Compare `T_o(T_o(a,b),c)` and `T_o(a,T_o(b,c))` | Compatible: same factors, order, and kind. |
| Compare `T_o(a,b)` and `T_o(b,a)` | Incompatible factor order. |
| Construct `T_o(T_o(a,b),a)` | Reject duplicate leaf index. |
| Combine `T_o(a,b)` with itself | Reject duplicate basic factors. |
| Compare `T_o()` and `T_g()` | Compatible unit spaces. |
| Compare `T_o(E,a)`, `T_g(a)`, and a | Compatible after unit/singleton identification. |
| Construct `T_o(a,T_g(b,c))` | Reject remaining kind mixture. |
| Compare an indexed one-dimensional factor and E | Incompatible: the factor's index remains. |
| Reuse a constructed factor in placement/composition | Retain its index and grouping. |

For subsystem examples, take `H = T_o(T_o(a,b),c)`:

| Candidate K | Subsystem of H? |
| --- | --- |
| `T_o(a,b)` | Yes. |
| `T_o(a,c)` | Yes: preserves order without being a subtree. |
| `T_o(c,a)` | No: different relative order. |
| H | Yes. |
| Empty tensor E | Yes. |
| Factor with an index absent from H | No. |
| `T_g(a,b)` | No: incompatible multi-factor kind. |
| `T_g(a)` | Yes: identifies with a. |

Only spaces identified with an empty tensor are subsystems of an empty tensor. Even a one-dimensional indexed factor is not, since its index is absent.

Hierarchical evaluation and basic-factor evaluation must agree for the same order and kind. Enumerating factors must not generate full bases, state expressions, or matrices.

`H`'s direct children are `[T_o(a,b), c]` and its indices are `[Index(a), Index(b), Index(c)]`. A singleton retains one child; an empty tensor has no children or indices. Verification checks that enumeration preserves identities, order, and grouping.

## 9. Public APIs

| API | Result and constraints |
| --- | --- |
| `HilbertSpace::factor(index)`, `unit()` | Construct an existing-index factor or empty tensor; no index Clone/Default. |
| `tensor_all_with(kind, children)`, `tensor_all(children)`, `tensor_all_g(children)` | Explicit, ordinary, or graded construction. Requires `I: Ord` to check duplicates. Returns `Result<Self, SpaceError>`. |
| `tensor_with(kind, &rhs)`, `tensor(&rhs)`, `tensor_g(&rhs)` | Corresponding binary forms, left factors before right. |
| `tensor_flatten_with(kind, &rhs)`, `tensor_flatten(&rhs)`, `tensor_flatten_g(&rhs)` | Corresponding binary forms with one-level promotion and the checks of `tensor_with()` for the selected kind. |
| `kind()`, `effective_kind()` | Stored tensor kind and effective `Option<TensorKind>` after unit/singleton identification. |
| `factor_count()` | Return the number of indexed factors in constant time, excluding unit spaces. |
| `factor_index()`, `children()` | Borrow a factor's `Option<&I>` or immediate children, including empty sites. |
| `leaves()`, `indices()` | Borrow factor handles or their indices in tensor order, skipping zero-factor subtrees. |
| `flatten()` | Promote the children of immediate tensors by one level and preserve leaf order and effective kind. Requires no index comparison or cloning. |
| `is_compatible_with(&rhs)`, `is_subsystem_of(&ambient)` | Eq-based factor/relative order and effective-kind checks. |
| `dim::<P>()` | Apply `P: Dimension` per factor; return `Result<usize, DimensionOverflow>`. |
| `dim_with(dim_local)` | Supply `NonZeroUsize` explicitly; return the same Result. |
| `clone()`, `shares_node_with(&rhs)` | Clone/compare shared handles without cloning indices. |

`dim::<S>()` queries state-space dimension and `dim::<O>()` queries operator-space
dimension. An Operator carries no S; use `dim_with` to supply the local
action-space dimension when needed. Empty tensors have dimension one even if
P's local dimension overflows.

Comparison, placement, and binding register no primitive definitions. Different
primitive-typed expressions can therefore use the same space structure.

Specify `TensorKind::{Ordinary, Graded}` at construction. tensor_all/tensor are ordinary and tensor_all_g/tensor_g graded conveniences over explicit-kind constructors. Kinds are not inferred from children/primitives or changed on existing spaces. kind() is None for a factor and the stored kind for tensors including empty/singleton wrappers. unit() stores an ordinary empty tensor and is compatible with `tensor_all_g([])`.

### 9.1. Effective kinds and internal lookup tables

Handles retain the effective kind, and the factor index supplies the leaf count.
Let `m` count nonempty children:

1. `m = 0` is the unit with effective kind `None`.
2. `m = 1` inherits its sole nonempty child's effective kind; the outer kind does not affect compatibility.
3. `m >= 2` uses the parent kind, which must match every child with an effective kind.

Thus `T_o(E, T_g(a, b))` is allowed while `T_o(a, T_g(b, c))` returns
`SpaceError::MixedTensorKinds`. Zero- and one-leaf spaces have no effective
kind and both rules agree. Multi-factor compatibility, subsystem checks, and
evaluation use `effective_kind()`.

Trees retain child grouping. A tensor with one nonempty child reuses its
lookup table. A tensor with multiple nonempty children checks effective kinds
before merging their sorted entries and rejecting duplicate indices. The merge
offsets each child's positions by the preceding children's total leaf count.
Each branching node owns its combined table, so nested tensors retain the
tables of their child nodes as well. Traversal and destruction remain
iterative.
