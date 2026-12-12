# Responsibilities, abstractions and maintenance

These are design concerns and proposed changes. Where the current API
documents a restriction, relaxing it is a separate decision. The
[architecture](../../architecture.md#3-dependency-direction) and existing
public module paths are constraints on the proposals.

## [P2] ARCH-01 Select family members without rebuilding unrelated terms

**Resolved in [Phase 2](phase-2/README.md).** At the reviewed revision,
[OperatorFamily::select](../../../crates/syntaqs-lie/src/family/transform.rs#L99-L125)
built a dense selection matrix and routed it through
[transform](../../../crates/syntaqs-lie/src/family/transform.rs#L74-L97).
[Reconstruction](../../../crates/syntaqs-lie/src/family.rs#L98-L113) builds
a scaled term for every source operator, including those with coefficient
zero. Each selected operator thus retained the unselected inputs as well.
A family with n inputs and k selections built n × k scaled operands in
addition to retaining the required matrix.

This affected subsequent computations. Selecting only index 0 of local
`[Sx, (Sx + Sz)^12]` and computing its 1×1 Gram matrix took 16,377
primitive products for the expected 1/4. The [local adapter](../../../crates/syntaqs-lie/src/expression.rs#L49-L51)
collected both sides of the overlap, including the zero-weight power.
For `[Sx, NaN × Sz]` the selected family's Gram check returned `NonFinite`.
The latter result illustrates the coupling under [special-value semantics](../../design/numerics.md).
It does not establish a promise to accept nonfinite analysis inputs.

- [x] Validate indices before allocating the matrix, select
  the requested shared handles in order, and preserve the common context
  and selection matrix. Test repeated indices, empty and invalid selections,
  unbound inputs in an explicit family, and an instrumented unselected
  operator. Keep full context checks at family construction and preserve
  nonzero weights in general transforms.
  [Existing selection tests](../../../crates/syntaqs-lie/tests/representations.rs#L312-L348)

## [P2] ARCH-02 Separate Gram validation from LU factorization

**Resolved in [Phase 1](phase-1/README.md).** The original orthogonalization
path ran two eigensolves and one LU on the input Gram matrix. Independent
rank policies in projection and the numerical kernel could drift.

- [x] Share [one Gram analysis](../../../crates/syntaqs-lie/src/family/gram.rs)
  between rank classification and the transform. Require full rank only
  where needed. Keep [LU](../../../crates/syntaqs-lie/src/family/projection.rs#L153-L168)
  on the coordinate solve path.
- [x] [Check counts and thresholds](../../../crates/syntaqs-lie/src/family/gram/tests.rs).
  A basis change has one input spectrum, one independent output check and no LU.

## [P2] ARCH-03 Keep state shape invariants inside the term table

**Resolved in [Phase 3](phase-3/README.md).** The action scheduler previously
assumed that zero was the first interned shape. It read lookup keys and
reconstructed children directly, mixing shape IDs and factor positions.

- [x] The [term table](../../../crates/syntaqs-core/src/evaluate/state_terms.rs)
  owns private shape IDs and the zero and unit entries. Each shape stores its
  reconstruction data. The table selects the affected tensor range and
  updates it after the action.
- [x] The [scheduler](../../../crates/syntaqs-core/src/evaluate/composite.rs#L349-L411)
  retains action order, scope and grading. Tests check
  [early stopping, collapsed sums and sharing](../../../crates/syntaqs-core/src/evaluate/tests/stopping.rs)
  and [state collection](../../../crates/syntaqs-core/src/evaluate/tests/state.rs).

## [P2] ARCH-04 Give core sole ownership of flat coordinate numbering

**Resolved in [Phase 4](phase-4/README.md).** Core and export previously
implemented rightmost-fastest numbering and overflow checks separately.
No mismatch was observed for valid coordinates.

- [x] [Core](../../../crates/syntaqs-core/src/basis.rs) shares one checked
  calculation between borrowed and consuming iterators. The latter moves
  coefficients without `Clone`. [Vector export](../../../crates/syntaqs-export/src/vector/export.rs)
  and [matrix columns](../../../crates/syntaqs-export/src/matrix/export.rs)
  consume these iterators directly.
- [x] Verify the [coordinate numbering contract](../../design/basis.md#72-coordinate-interpretation-and-indices)
  for unit and empty inputs, nested and graded spaces, nonorthogonal bases,
  leading zeros, exact iterator lengths and per-entry overflow.

## [P2] ARCH-05 Make the core and Lie integration boundary explicit

**Resolved in [Phase 2](phase-2/README.md).** At the reviewed revision,
three public methods hidden from rustdoc implemented
[compact local collection](../../../crates/syntaqs-core/src/evaluate/collect.rs#L29-L44),
[conditional commutator collection](../../../crates/syntaqs-core/src/evaluate/collect.rs#L83-L127)
and [batched HS contraction](../../../crates/syntaqs-core/src/evaluate/operator/contraction.rs#L287-L318).
The [Lie adapter](../../../crates/syntaqs-lie/src/expression.rs#L87-L134)
had to interpret `None` as a request to rebuild the symbolic bracket, decide
where to bind, and choose between ordinary and prepared overlaps. The
[closure caller](../../../crates/syntaqs-lie/src/representation.rs#L244-L257)
also relies on output order and cardinality when constructing coordinates.
Changing fast-path eligibility or context handling previously required
coordinated changes in both crates.

- [x] Give core one operation that returns an ordinary
  commutator with a defined fallback and explicit space policy. Keep the Lie
  factor `−i` and rejection of conflicting family bindings in Lie. Document
  which cross-crate operations are supported, including ordered output and
  query lifetime for batched HS, before changing any callable signatures.
  Test optimized and fallback paths against the same ordered brackets,
  including graded disjoint odd pairs and incompatible bindings.
  [Lie integration tests](../../../tests/tests/lie_analysis.rs)

## [P2] ARCH-06 Drop the unused parity-operator requirement from placed Lie analysis

**Resolved in [Phase 2](phase-2/README.md).** At the reviewed revision,
the [placed FamilyExpression implementation](../../../crates/syntaqs-lie/src/expression.rs#L67-L77)
required `ParityOperator`. The [core capability table](../../design/composite-expression.md#42-shared-apis-and-minimal-capabilities)
distinguishes parity classification for operator contractions from creating
a parity operator for state action. The Lie adapter only uses the former.
The [minimal fixture](../../../crates/syntaqs-lie/tests/operator_family.rs#L529-L609)
originally implemented both, so it could not detect this dependency.

A custom two-element algebra with XOR multiplication, even parity, identity,
adjoint and trace compiled and ran core collection, commutator preparation
and both HS paths. Adding `OperatorFamily::new_in([x], &space)` failed with
`E0277` for `ParityOperator` alone. The [Lie contract](../../design/lie.md#1-scope-and-contexts) now requires
only parity classification for these operator-only calculations.

- [x] Narrow the placed adapter bound and update that
  contract together. Run the fixture without `ParityOperator` through family
  validation, projection and closure. Keep the grading requirements for
  actual state action and test odd placed brackets independently.

## [P2] ARCH-07 Make matrix layout describe the selected container

**Resolved in [Phase 4](phase-4/README.md).** A spin-half `Sp` exported
with `SzBasis` previously reported row-major layout even though the data
was correctly stored as compressed sparse columns.

- [x] Record [backend storage](../../../crates/syntaqs-export/src/backend.rs)
  in [matrix metadata](../../../crates/syntaqs-export/src/matrix/metadata.rs).
  The [export contract](../../design/export.md#22-exported-and-metadata)
  distinguishes dense layout from CSC. The return type of `layout()` changed
  to `Option<Layout>`.
- [x] Verify asymmetric matrices through Vec, direct ndarray, Vec-to-ndarray
  and CSC, including [extracted metadata](../../../crates/syntaqs-export/tests/exports.rs).

## [P3] ARCH-08 Share spin-chain pairing and validation policy

**Resolved in [Phase 5](phase-5/README.md).** The spin models previously validated a
site mapping twice and interpreted dynamic Cartesian rows at each call site.

- [x] [Geometry](../../../crates/syntaqs-geometry/src/mapping.rs) yields
  borrowed nearest-neighbor leaf pairs from one validated mapper.
- [x] [Spin-half XYZ](../../../crates/syntaqs-spin-half/src/models.rs)
  and [spin-one XYZ and BLBQ](../../../crates/syntaqs-spin-one/src/models.rs)
  keep ambient-space validation and physical couplings. BLBQ squares each
  pair separately. The [Hubbard equal-spin rule](../../../crates/syntaqs-fermion/src/models.rs#L110-L154)
  is unchanged.

## [P3] ARCH-09 Define each built-in basis order once

**Resolved in [Phase 5](phase-5/README.md).** Independent arrays, reverse matches and
literal expansion indices previously encoded the same basis order.

- [x] Each [spin-half](../../../crates/syntaqs-spin-half/src/basis.rs),
  [spin-one](../../../crates/syntaqs-spin-one/src/basis.rs) and
  [fermion](../../../crates/syntaqs-fermion/src/basis.rs) basis owns one
  ordered member array. For example, `Q1p` now names `Qzx` and `Qyz`.
- [x] Preserve observable order and existing coefficient bounds. The test
  references stay independent of the implementation arrays.

## [P3] ARCH-10 Confine the unused solver and restore numerical lint coverage

**Resolved in [Phase 5](phase-5/README.md).** The numerical module previously suppressed
unused-code warnings for every kernel to accommodate a test-only solver.

- [x] The [general solver](../../../crates/syntaqs-lie/src/numerical/kernels.rs)
  is now a private test reference for SVD rank policy. The module-wide
  allowance is gone.
- [x] [Projection](../../../crates/syntaqs-lie/src/family/projection.rs)
  still applies the Gram cutoff and reuses its LU factorization. A
  [call-count test](../../../crates/syntaqs-lie/src/family/gram/tests.rs)
  now projects multiple targets after one factorization.

## [P3] ARCH-11 Reassess action flags maintained only for inspection

**Resolved in [Phase 5](phase-5/README.md).** State handles previously propagated a bit
used for inspection. An action-free sum can still require collection.

- [x] Remove the flags from [local](../../../crates/syntaqs-core/src/expression/local.rs)
  and [composite](../../../crates/syntaqs-core/src/expression/composite.rs)
  state handles. Structural Debug retains the actual action nodes.
- [x] Check shared inputs, delayed execution and reuse after evaluation.
  Record size, construction time and retained allocation measurements in
  the phase report.
