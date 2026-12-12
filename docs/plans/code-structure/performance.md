# Performance findings

These costs come from the implementation at the [reviewed revision](README.md).
The [requirements](../../requirements.md#4-non-functional-requirements) allow
expression growth. The cases below isolate avoidable work, including repeated evaluation
and growth far beyond the size of the input and result. Counts are
observations from bounded public-API probes. Complexity estimates follow from
the loops and data structures.

## [P1] PERF-01 Reject impossible vector shapes before expansion

At the reviewed revision, [composite vector export](../../../crates/syntaqs-export/src/vector/export.rs#L90-L99)
first called `State::coordinates`. The [tensor traversal](../../../crates/syntaqs-core/src/basis/expansion/composite.rs#L36-L84)
could insert every digit tuple into a tree before [coordinate export](../../../crates/syntaqs-export/src/vector/export.rs#L13-L28)
checked the axis length and [dense storage](../../../crates/syntaqs-export/src/backend/vec.rs#L7-L19)
checked the byte size. For N spin-half factors in `Up + Down`, this meant
`2^N` entries with N digits each before a predictable error. The existing
[overflow test](../../../crates/syntaqs-export/tests/contracts.rs#L251-L269)
uses a zero state, which creates no such entries.

On the 64-bit host, a counting wrapper around `SzBasis::expand_indices` ran
once for an all-Up state even when the destination was impossible.

| Factors | `Vec<Complex<f64>>` | `CsVec<Complex<f64>>` |
| ---: | --- | --- |
| 59 | `SizeOverflow` (2^63 bytes) | Success, one entry |
| 64 | `Dimension` | `Dimension` |

A second probe used a two-state basis with a counting scalar over `i64`.
For 64 factors, putting `Up + Down` on the first 0, 4, 8 or 12 sites and
`Up` elsewhere caused 64, 990, 14,846 or 221,182 scalar multiplications
respectively before the same `Dimension` error. Full-support memory cost is
a deduction. The review limited the largest expansion to 4,096 entries.

- [x] Validate the destination before expansion. [Vector export](../../../crates/syntaqs-export/src/vector/export.rs#L66-L95)
  checks the axis and delegates storage limits to the backend. The
  [export contract](../../design/export.md#5-errors-and-allocation) specifies
  error precedence.
- [x] The [counting basis test](../../../crates/syntaqs-export/tests/contracts.rs#L397)
  checks zero expansions for impossible destinations, a representable
  invalid-basis case and a sparse vector whose dense layout overflows.

## [P1] PERF-02 Collect local products between multiplications

The [local product evaluator](../../../crates/syntaqs-core/src/evaluate/local.rs#L302-L368)
distributes each multiplication through both sums. Only after it constructs
the resulting syntax do [explicit collection](../../../crates/syntaqs-core/src/evaluate/collect.rs#L27-L46)
and [placed block evaluation](../../../crates/syntaqs-core/src/evaluate/operator.rs#L290-L311)
merge equal primitives. Same-factor grouping can route a long product into
this path even in a composite query.

Take `A = Sx + Sz` for spin-half. Since `A² = I/2`, every even power needs
one primitive after collection. A wrapper around the actual spin-half
`Product<Complex<f64>>` counted calls for `LocalOperator::product` of N
copies of A. Both `collect_terms().trace()` and `at(&factor)?.trace_in(&factor)`
gave the correct scalar and the following counts per query.

| N | 2 | 4 | 8 | 12 | 16 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| Primitive products | 4 | 28 | 508 | 8,188 | 131,068 |

Each successive operand doubles the number of terms before cancellation.
The total is `2^(N+1) − 4` primitive products for N ≥ 2.

- [ ] For paths that already require primitive equality and zero tests,
  accumulate a local polynomial as each product operand is consumed. Preserve
  [local trace](../../design/primitive-expression.md#4-derived-operations) and
  other APIs that work without primitive `PartialEq`. Compare the cost on small
  single-product calls before adopting a second evaluation path.
- [ ] Keep independent analytic traces and count calls as N grows.
  Exercise ordered noncommuting products, adjoints, nonreflexive primitives,
  exact cancellation and tiny nonzero terms. Include a custom operator with
  no equality bound in the local trace checks.

## [P1] PERF-03 Validate each shared operator node once per space

[Operator::validate](../../../crates/syntaqs-core/src/expression/composite.rs#L564-L583)
previously pushed every child reference. Two references to the same immutable node
scheduled its entire subtree twice. [Binding](../../../crates/syntaqs-core/src/expression/composite.rs#L540-L548),
[trace and HS](../../../crates/syntaqs-core/src/evaluate/trace.rs#L131-L159)
and [basis queries](../../../crates/syntaqs-core/src/basis/expansion/composite.rs#L294-L318)
could all incur the cost before doing arithmetic.

Start with `A = Sx[a] + Sy[b]` on two different factors. Repeat
`A = (&A + &A)?` using the same handle twice, reset an `Ord::cmp` counter
on the factor ID, then bind to the prebuilt space `a.tensor(&b)?`. Each level adds
one distinct sum to the graph.

| Doublings | 0 | 4 | 8 | 12 | 16 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| ID comparisons in one bind | 4 | 64 | 1,024 | 16,384 | 262,144 |

- [x] [Validation](../../../crates/syntaqs-core/src/expression/composite.rs#L564-L590)
  records shared nodes by address within one space check. Uniquely owned
  nodes need no set entry.
- [x] The [binding regression](../../../crates/syntaqs-core/src/expression/composite/tests.rs#L1070)
  reduced the 16-doubling case from 262,144 comparisons to the two-leaf
  baseline of four. It also checks an unshared sum and rebinding under
  zero scale to a space missing a factor.

The [arithmetic evaluator](../../../crates/syntaqs-core/src/evaluate/operator.rs#L195-L262)
still processes repeated branches. Reusing arithmetic would also have
to account for adjoint orientation and summand multiplicity.

## [P2] PERF-04 Skip shared empty subspaces in leaf queries

[Tensor metadata](../../../crates/syntaqs-core/src/space.rs#L488-L505) already
knows which subtrees have zero factors. [Dimension queries](../../../crates/syntaqs-core/src/space.rs#L413-L456)
still traverse [every child](../../../crates/syntaqs-core/src/space.rs#L597-L607).
[Basis enumeration](../../../crates/syntaqs-core/src/basis/enumeration.rs#L14-L25)
owns a second depth-first traversal. [State coordinates](../../../crates/syntaqs-core/src/basis/expansion/composite.rs#L210-L218)
and [matrix metadata](../../../crates/syntaqs-export/src/matrix/export.rs#L84-L94)
also count indices.

Start at `HilbertSpace::<usize>::unit()` and repeat `h = h.tensor(&h)?`.
Each level adds one stored node and no leaves. Walking both branches visits
`2^(depth+1) − 1` occurrences to return dimension 1. A release probe of
`dim::<SpinHalfState>()` confirmed the growth.

| Depth | 12 | 15 | 18 | 21 |
| ---: | ---: | ---: | ---: | ---: |
| Median of three calls | 11.3 µs | 80.0 µs | 652 µs | 6.37 ms |

- [ ] Let the factor count drive checked dimension calculation. Skip
  zero-factor subtrees in the shared leaf iterator and use it for basis
  collection. Keep `children()` faithful to the stored grouping, including
  empty sites used by [geometry](../../design/geometry.md#3-spaces-and-local-factors).
- [ ] Test a deeply shared unit and a nonempty factor surrounded by
  shared units. Assert dimension, lazy enumeration, factor order, and the
  one-element unit basis. Count work without imposing a timing threshold.
  A unit must never query a failing primitive dimension.

## [P2] PERF-05 Avoid a quadratic coefficient search for the final state sum

[Terms::finish_sum](../../../crates/syntaqs-core/src/evaluate/state_terms.rs#L519-L536)
assigns an ID to each non-unit weight, even for a final sum that will only
be returned. [coefficient_id](../../../crates/syntaqs-core/src/evaluate/state_terms.rs#L281-L289)
scans all previous values. With K distinct weights it performs K(K−1)/2
comparisons in addition to unit and reflexivity checks. The
[sum payload](../../../crates/syntaqs-core/src/evaluate/state_terms.rs#L72-L85)
already keeps the original coefficients for reconstruction.

A two-state fixture enumerated each binary basis state once and built one
flat sum. A counting `PartialEq` on the coefficient recorded the following
totals during `evaluate()` only. The two runs used identical primitive
sequences.

| Terms | All weights 2 | Weights 2 through K+1 |
| ---: | ---: | ---: |
| 64 | 255 | 2,208 |
| 256 | 1,023 | 33,408 |
| 1,024 | 4,095 | 526,848 |
| 4,096 | 16,383 | 8,398,848 |

- [ ] Separate final materialization from building keys for subsequent
  shape comparisons. Consider constructing coefficient IDs only when matching
  retained sums actually requires them. Keep the public `PartialEq` contract.
- [ ] Repeat both counts for root sums and nested sums participating
  in later actions. Keep [first-occurrence order, tensor structure and
  nonreflexive values](../../../crates/syntaqs-core/src/evaluate/tests/state.rs#L170-L246).
  Check both work and retained memory for repeated Hamiltonian actions.

## [P2] PERF-06 Reuse delayed state evaluation within a normalized expectation

[Local inner products](../../../crates/syntaqs-core/src/evaluate/inner_product.rs#L498-L512)
evaluate both sides in separate contexts. The
[composite path](../../../crates/syntaqs-core/src/evaluate/inner_product.rs#L581-L599)
shares one context per inner product. [Normalized expectations](../../../crates/syntaqs-normalize/src/expectation.rs#L42-L91)
start separate numerator and denominator queries, losing shared work in
both paths.

Use a one-state primitive whose identity action increments a counter and
returns the same primitive with unit coefficient. Build N delayed identity
actions and request a normalized identity expectation. At N = 128, the local
path executed 513 actions (4N+1), and the placed path executed 257 (2N+1).
The matching self-inner-products alone took 256 and 128 calls. The scalar
result was one in all cases.

- [ ] Reuse one evaluation of the input per normalized query, and
  share local normalization between the two sides of the inner product.
  Keep validation and division in their current layers. Compare the cost
  of producing intermediate syntax with sharing the evaluator for this call.
- [ ] Count actions at N = 1, 16 and 128. Preserve local zero-norm
  short-circuiting, composite expression-error precedence, explicit ambient
  overrides and the [minimal coefficient capabilities](../../../crates/syntaqs-normalize/tests/expectation.rs).

## [P2] PERF-07 Prepare family operands once for a Gram matrix

[Gram construction](../../../crates/syntaqs-lie/src/family/projection.rs#L145-L170)
calls `hs_in` for all n² ordered pairs. Each [local call](../../../crates/syntaqs-lie/src/expression.rs#L49-L64)
collects both operands. The [placed path](../../../crates/syntaqs-core/src/evaluate/operator/contraction.rs#L232-L243)
reuses a shared root within one pair. Neither shares evaluation across
the matrix. [Closure](../../../crates/syntaqs-lie/src/representation.rs#L244-L257)
already has a bulk contraction operation.

For n copies of one local `Sx * Sz` handle, a spin-half `Product` counter
recorded 12, 48, 192 and 768 calls for n = 2, 4, 8 and 16.
Each pair required two input products and one overlap product. Repeated
candidates are legal for Gram diagnostics. More generally the loops
re-evaluate each source in every row and column.

- [ ] Compare column-wise use of `prepare_hs_against` with the
  pairwise implementation, including preparation memory. Retain every
  ordered value for asymmetry and finite-data checks. Reusing an operand
  does not require inferring the lower triangle by symmetry.
- [ ] Count primitive work on distinct and repeated operators. Check
  complex non-Hermitian Gram entries, singular candidates, compatible placed
  contexts and both precisions against [independent references](../../../crates/syntaqs-lie/tests/operator_family.rs).

## [P2] PERF-08 Detect a zero adjoint representation before allocating constraints

[Full commutant construction](../../../crates/syntaqs-lie/src/invariant.rs#L279-L296)
always builds the [dense constraint matrix](../../../crates/syntaqs-lie/src/invariant.rs#L202-L218)
with n³ rows and n² columns. [Rank analysis](../../../crates/syntaqs-lie/src/numerical/kernels.rs#L142-L155)
recognizes exact zero only after the matrix exists. Even an abelian algebra
with every adjoint entry exactly zero requires n⁵ scalars in this path. The required n²
output matrices contain n⁴ scalars in total.

With n distinct placed `2 Sz` generators in f64, the measured diagnostics at
n = 24 were 13,824 × 576, rank 0, nullity 576 and zero residuals. The
constraint array alone represents 63,700,992 bytes. At n = 64 this would be
8 GiB before any other storage. These are shape-based byte counts. The
largest executed case was n = 24.

- [ ] Detect all-zero adjoint entries before constraint construction.
  Generate the matrix-unit basis and the same [diagnostic fields](../../design/lie.md#6-adjoint-commutant-and-center)
  directly, including the cutoff for the original shape. Check shape arithmetic
  before allocating general constraints.
- [ ] Compare small abelian cases with the dense path, including
  basis order, singular values, cutoff and all residual checks. Exercise an
  small nonzero input classified as rank zero. It must still undergo
  [residual validation](../../../crates/syntaqs-lie/src/invariant/tests.rs#L41-L54).
  Measure peak allocation separately from the mandatory output.
