# Responsibilities, abstractions and maintenance

These are design concerns and proposed changes. Where the current API
documents a restriction, relaxing it is a separate decision. The
[architecture](../../architecture.md#3-dependency-direction) and existing
public module paths are constraints on the proposals.

## [P2] ARCH-01 Select family members without rebuilding unrelated terms

[OperatorFamily::select](../../../crates/syntaqs-lie/src/family/transform.rs#L99-L111)
builds a dense selection matrix and routes it through
[transform](../../../crates/syntaqs-lie/src/family/transform.rs#L74-L97).
[Reconstruction](../../../crates/syntaqs-lie/src/family.rs#L98-L113) builds
a scaled term for every source operator, including those with coefficient
zero. Each selected operator thus retains the unselected inputs as well.
A family with n inputs and k selections builds n × k scaled operands in
addition to retaining the required matrix.

This affects subsequent computations. Selecting only index 0 of local
`[Sx, (Sx + Sz)^12]` and computing its 1×1 Gram matrix took 16,377
primitive products for the expected 1/4. The [local adapter](../../../crates/syntaqs-lie/src/expression.rs#L49-L51)
collects both sides of the overlap, including the zero-weight power.
For `[Sx, NaN × Sz]` the selected family's Gram check returned `NonFinite`.
The latter result illustrates the coupling under [special-value semantics](../../design/numerics.md).
It does not establish a promise to accept nonfinite analysis inputs.

- [ ] Validate indices before allocating the matrix, select
  the requested shared handles in order, and preserve the common context
  and selection matrix. Test repeated indices, empty and invalid selections,
  unbound inputs in an explicit family, and an instrumented unselected
  operator. Keep full context checks at family construction and preserve
  nonzero weights in general transforms.
  [Existing selection tests](../../../crates/syntaqs-lie/tests/representations.rs#L290-L326)

## [P2] ARCH-02 Separate Gram validation from LU factorization

[GramMatrix::independence](../../../crates/syntaqs-lie/src/family/projection.rs#L228-L254)
and [gram_spectrum](../../../crates/syntaqs-lie/src/numerical/kernels.rs#L216-L244)
independently compute the spectral cutoff, negative-eigenvalue policy and
rank. The first discards the eigenvectors. The second requires full rank.
Changing the cutoff classification requires both implementations to agree.

[orthogonal_transform_matrix](../../../crates/syntaqs-lie/src/family/transform.rs#L175-L189)
calls [factorize](../../../crates/syntaqs-lie/src/family/projection.rs#L276-L305)
and discards its LU result, then requests the spectrum again. That path
performs two symmetric eigensolves and one LU factorization on the same
Gram data. [Center extraction](../../../crates/syntaqs-lie/src/invariant.rs#L226-L237)
inherits the same cost. These counts follow from the call graph.

- [ ] Compute the eigenpairs and rank diagnostics together. Let each
  caller decide whether to report or reject dependence. Share Hermiticity
  and imaginary-entry checks, reserve LU
  for solving coordinates, and preserve the independent SVD cutoff. Verify
  one eigensolve and no LU per basis change, acceptance at the cutoff boundary,
  error precedence and [reconstructed output checks](correctness.md#p2-bug-01-successful-basis-changes-can-fail-their-own-orthonormality-check).

## [P2] ARCH-03 Keep state shape invariants inside the term table

[Terms::new](../../../crates/syntaqs-core/src/evaluate/state_terms.rs#L100-L126)
reserves zero and unit by insertion order. The [action scheduler](../../../crates/syntaqs-core/src/evaluate/composite.rs#L210-L233)
assumes the raw number 0 means an annihilated state. It also
[constructs child values and interprets keys](../../../crates/syntaqs-core/src/evaluate/composite.rs#L353-L446)
directly. The table stores parallel [key, payload and factor-count data](../../../crates/syntaqs-core/src/evaluate/state_terms.rs#L46-L85)
whose agreement is checked in part through `unreachable!` and
[debug assertions](../../../crates/syntaqs-core/src/evaluate/state_terms.rs#L412-L454).

Changing initial interning order or the representation of a normalized
tensor therefore affects zero stopping, placement ranges and reconstruction
in separate modules. A shape ID, a factor position and a coefficient ID
are all represented by `usize`.

- [ ] Give the term table ownership of zero/unit recognition,
  child construction and affected ranges. Use a private shape ID where this
  prevents mixing positions and IDs. Leave action order, scope and graded
  parity in the scheduler. Keep [stopping](../../../crates/syntaqs-core/src/evaluate/tests/stopping.rs),
  [collection](../../../crates/syntaqs-core/src/evaluate/tests/state.rs) and
  nested odd actions as regression cases. Include a sum that collapses to
  a tensor, and verify that unaffected children are reused.

## [P2] ARCH-04 Give core sole ownership of flat coordinate numbering

[Coordinates::flat_entries](../../../crates/syntaqs-core/src/basis.rs#L140-L160)
and [export's flat_index](../../../crates/syntaqs-export/src/coordinates.rs#L6-L28)
each encode rightmost-fastest numbering and overflow checks. The
[borrowed vector path](../../../crates/syntaqs-export/src/vector/export.rs#L31-L52)
uses the former, while [owned vectors](../../../crates/syntaqs-export/src/vector/export.rs#L13-L28)
and [matrix columns](../../../crates/syntaqs-export/src/matrix/export.rs#L92-L96)
use the latter. Only one copy includes explicit digit validation.
No mismatched result was observed for valid coordinates.

- [ ] Supply a consuming flat-entry iterator alongside the
  borrowed one, sharing one checked fold in core. Export can then restrict
  itself to shape, storage and backend errors. Preserve coefficient moves
  without `Clone`, exact iterator length and per-entry overflow even if the
  total dimension does not fit. Compare owned and borrowed paths on empty,
  nested, nonorthogonal and graded examples, including a leading-zero key.
  [Coordinate numbering contract](../../design/basis.md#72-coordinate-interpretation-and-indices)

## [P2] ARCH-05 Make the core and Lie integration boundary explicit

Three public methods hidden from rustdoc implement
[compact local collection](../../../crates/syntaqs-core/src/evaluate/collect.rs#L63-L79),
[conditional commutator collection](../../../crates/syntaqs-core/src/evaluate/collect.rs#L108-L143)
and [batched HS contraction](../../../crates/syntaqs-core/src/evaluate/operator/contraction.rs#L301-L331).
The [Lie adapter](../../../crates/syntaqs-lie/src/expression.rs#L89-L135)
must interpret `None` as a request to rebuild the symbolic bracket, decide
where to bind, and choose between ordinary and prepared overlaps. The
[closure caller](../../../crates/syntaqs-lie/src/representation.rs#L244-L257)
also relies on output order and cardinality when constructing coordinates.
Dependency direction is intact. The maintenance issue is that a change to
fast-path eligibility or context handling spans two crates.

- [ ] Give core one operation that returns an ordinary
  commutator with a defined fallback and explicit space policy. Keep the Lie
  factor `−i` and rejection of conflicting family bindings in Lie. Document
  which cross-crate operations are supported, including ordered output and
  query lifetime for batched HS, before changing any callable signatures.
  Test optimized and fallback paths against the same ordered brackets,
  including graded disjoint odd pairs and incompatible bindings.
  [Lie integration tests](../../../tests/tests/lie_analysis.rs)

## [P2] ARCH-06 Drop the unused parity-operator requirement from placed Lie analysis

The [placed FamilyExpression implementation](../../../crates/syntaqs-lie/src/expression.rs#L67-L77)
requires `ParityOperator`. The [core capability table](../../design/composite-expression.md#42-shared-apis-and-minimal-capabilities)
distinguishes parity classification for operator contractions from creating
a parity operator for state action. The Lie adapter only uses the former.
The [minimal fixture](../../../crates/syntaqs-lie/tests/operator_family.rs#L521-L565)
currently implements both, so it cannot detect this dependency.

A custom two-element algebra with XOR multiplication, even parity, identity,
adjoint and trace compiled and ran core collection, commutator preparation
and both HS paths. Adding `OperatorFamily::new_in([x], &space)` failed with
`E0277` for `ParityOperator` alone. This matches the current
[Lie contract](../../design/lie.md#1-scope-and-contexts) but burdens
operator-only users with a capability that the calculation never invokes.

- [ ] Narrow the placed adapter bound and update that
  contract together. Run the fixture without `ParityOperator` through family
  validation, projection and closure. Keep the grading requirements for
  actual state action and test odd placed brackets independently.

## [P2] ARCH-07 Make matrix layout describe the selected container

[MatrixMetadata::layout](../../../crates/syntaqs-export/src/matrix/metadata.rs#L38-L46)
always returns `RowMajor`. The [shared constructor](../../../crates/syntaqs-export/src/matrix/export.rs#L46-L56)
also supplies this method on a [compressed sparse column (CSC) result](../../../crates/syntaqs-export/src/backend/sprs.rs#L68-L76).
Exporting local spin-half `Sp` with `SzBasis` to `sprs::CsMat` yielded
`metadata().layout() == RowMajor` and `data().storage() == CSC`.

The [contract](../../design/export.md#22-exported-and-metadata) limits the
meaning of `layout()` to dense output. The stored entries and orientation
were correct. Generic code can nevertheless ask for the wrong interpretation
because the metadata carries no storage distinction.

- [ ] Associate physical layout with the backend or expose
  a storage-aware query on the paired result. Keep mathematical row/column
  order, tensor digit order and storage format separate. Plan compatibility
  for the existing dense method. Verify an asymmetric matrix through Vec,
  ndarray, Vec-to-ndarray and CSC, including a caller that extracts metadata.

## [P3] ARCH-08 Share spin-chain pairing and validation policy

[Spin-half XYZ](../../../crates/syntaqs-spin-half/src/models.rs#L28-L84),
[spin-one XYZ](../../../crates/syntaqs-spin-one/src/models.rs#L27-L87) and
[BLBQ](../../../crates/syntaqs-spin-one/src/models.rs#L138-L157) repeat
the same sequence. Each validates a mapper in `model_space`, discards it,
creates another mapper, handles an infallible neighbor rule and indexes
two entries from a dynamically sized Cartesian row. A change in the
[site-pair contract](../../design/models.md#42-public-construction-and-spaces)
would require coordinated updates in three loops.

- [ ] Retain the validated mapper and give the existing
  [geometry mapping code](../../../crates/syntaqs-geometry/src/mapping.rs#L119-L144)
  a focused way to yield borrowed neighbor leaf pairs if it removes these
  repeated assumptions. Keep ambient tensor construction, physical signs and
  the square for each BLBQ pair with the models. Preserve the
  [Hubbard equal-spin rule](../../../crates/syntaqs-fermion/src/models.rs#L110-L154).
  Test both spin crates with empty and nested sites, two periodic sites,
  zero couplings, duplicates and non-Clone indices.

## [P3] ARCH-09 Define each built-in basis order once

The same order appears in forward arrays, reverse matches and expansion
literals in the [spin-half](../../../crates/syntaqs-spin-half/src/basis.rs#L62-L125),
[spin-one](../../../crates/syntaqs-spin-one/src/basis.rs#L53-L131) and
[fermion](../../../crates/syntaqs-fermion/src/basis.rs#L52-L117) bases.
For example, the spin-one expansion of `Q1p` refers to slots 8 and 7.
A basis edit can leave both numbers in range while changing the physical
meaning of the expansion. [Index validation](../../../crates/syntaqs-core/src/basis/expansion/local.rs#L15-L30)
cannot detect that error.

- [ ] Use named slots or a single ordered member definition
  within each algebra. Keep coefficient capabilities separate from element
  lookup and avoid imposing new comparison bounds on user-defined bases.
  Retain independent order expectations and matrix references in tests, so
  the checks cannot inherit the same mistake. Preserve the externally
  observable order of existing coordinates.

## [P3] ARCH-10 Confine the unused solver and restore numerical lint coverage

The [Lie crate root](../../../crates/syntaqs-lie/src/lib.rs#L73-L80) suppresses
`dead_code` for the entire numerical module. Compiling its library with
`--force-warn dead-code` reported the [general solver](../../../crates/syntaqs-lie/src/numerical/kernels.rs#L185-L214).
Only [kernel tests](../../../crates/syntaqs-lie/src/numerical/kernels/tests.rs#L20-L57)
use it. It applies the SVD rank policy. The production
[projection solve](../../../crates/syntaqs-lie/src/family/projection.rs#L349-L365)
uses a retained LU after a separate Gram cutoff. Tests of the former do
not exercise that production path.

- [ ] Scope the general solver to tests if it still serves
  as a reference, or retire it if the reference is no longer needed. Remove the
  module-wide allowance. Keep the rank and Gram policies independent and
  verify forced warnings plus the [production projection tests](../../../crates/syntaqs-lie/tests/operator_family.rs).

## [P3] ARCH-11 Reassess action flags maintained only for inspection

[LocalState](../../../crates/syntaqs-core/src/expression/local.rs#L94-L109)
and [StateExpr](../../../crates/syntaqs-core/src/expression/composite.rs#L142-L155)
compute an action bit on every construction. It propagates through clones,
sums and tensors. The [evaluator](../../../crates/syntaqs-core/src/evaluate/composite.rs#L151-L163)
uses node structure for its fast paths. The remaining consumers are flag
propagation, derived Debug and [tests of bookkeeping](../../../crates/syntaqs-core/tests/formatting.rs#L463-L485).
An action-free sum can still require collection, so the flag cannot
establish normalized form.

- [ ] Decide whether the diagnostic warrants storing the
  bit on every state handle. If only inspection needs it, derive that
  information when inspecting syntax and test observable action behavior
  and sharing. Account for the [existing description](../../design/composite-expression.md#114-natural-state-collection-between-actions)
  and Debug tests. Measure handle size and construction work before changing
  storage. No runtime speedup is assumed.
