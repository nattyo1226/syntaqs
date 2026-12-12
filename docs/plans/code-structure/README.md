# Code structure review

The review found **23 items** in the nine-library workspace at
`4f0fb100bc5ba1046153a7b6521cc4e658ccad7d` on 2026-12-12.
At 75 sites in f32, moving a Pauli string's factors of two to the front
changed its squared Hilbert–Schmidt (HS) norm from 1 to 0. Lie projection
then incorrectly accepted it as a multiple of the identity. Start with
that result and three cases of avoidable exponential work. All existing
workspace tests passed in the [checked configurations](verification.md#workspace-checks).

The [correctness report](correctness.md) separates one reproducible
numerical limitation from three defects. The [structure report](structure.md)
covers eleven responsibility, API and maintenance concerns. The
[performance report](performance.md) covers eight computational costs.
PERF-01 and PERF-03 are implemented. Both [PERF-02 variants](perf-02/comparison.md)
have been measured and variant B was adopted. [NUM-01](num-01/README.md)
now passes the original regression cases with scaled composite contractions.
[Phase 1](phase-1/README.md) covers ARCH-02, BUG-01 and BUG-02.
[Phase 2](phase-2/README.md) covers ARCH-01, ARCH-05, ARCH-06, PERF-07 and PERF-08.
[Phase 3](phase-3/README.md) covers ARCH-03, PERF-05 and PERF-06.
[Phase 4](phase-4/README.md) covers PERF-04, ARCH-04 and ARCH-07, including
the change to `MatrixMetadata::layout()`. All P1 and P2 items are complete.

## Priorities

P1 indicates a silent wrong decision or severe resource growth from compact
inputs. P2 indicates a bounded failure or a material design or cost issue.
P3 indicates a localized diagnostic or maintenance change. Each item links
to source locations and evidence. Unchecked boxes in the reports describe
proposed changes and regression checks.

| Priority | Item | Owner | Outcome to verify |
| --- | --- | --- | --- |
| P1 | [NUM-01](correctness.md#p1-num-01-a-unit-norm-pauli-string-can-pass-a-false-span-check) | Core → Lie | Equivalent Pauli strings give the same nonzero HS norm and stay outside the identity span. |
| P1 | [PERF-01](performance.md#p1-perf-01-reject-impossible-vector-shapes-before-expansion) | Export | Reject impossible vector sizes before expanding coordinates. |
| P1 | [PERF-02](performance.md#p1-perf-02-collect-local-products-between-multiplications) | Core | Keep intermediate local products small when terms cancel. |
| P1 | [PERF-03](performance.md#p1-perf-03-validate-each-shared-operator-node-once-per-space) | Core | Validate a shared operator graph once per distinct node and space. |
| P2 | [BUG-01](correctness.md#p2-bug-01-successful-basis-changes-can-fail-their-own-orthonormality-check) | Lie | Check orthonormality on returned families, including the reconstructed center. |
| P2 | [BUG-02](correctness.md#p2-bug-02-reconstruction-failure-bypasses-the-remaining-spectral-attempts) | Lie | Retry sample-dependent reconstruction failures within the recorded budget. |
| P2 | [ARCH-01](structure.md#p2-arch-01-select-family-members-without-rebuilding-unrelated-terms) | Lie | Selection evaluates only the requested operators. |
| P2 | [ARCH-02](structure.md#p2-arch-02-separate-gram-validation-from-lu-factorization) | Lie | Use one Gram spectrum for rank and basis transformation. Reserve LU for solves. |
| P2 | [ARCH-03](structure.md#p2-arch-03-keep-state-shape-invariants-inside-the-term-table) | Core | Keep zero, unit and tensor ranges under the state term table's control. |
| P2 | [ARCH-04](structure.md#p2-arch-04-give-core-sole-ownership-of-flat-coordinate-numbering) | Core → Export | Use one rule for owned and borrowed flat coordinates. |
| P2 | [ARCH-05](structure.md#p2-arch-05-make-the-core-and-lie-integration-boundary-explicit) | Core → Lie | Specify who owns commutator fallback, binding and batched overlaps. |
| P2 | [ARCH-06](structure.md#p2-arch-06-drop-the-unused-parity-operator-requirement-from-placed-lie-analysis) | Lie | Permit operator-only families without constructing a parity operator. |
| P2 | [ARCH-07](structure.md#p2-arch-07-make-matrix-layout-describe-the-selected-container) | Export | Keep dense layout information distinct from sparse storage. |
| P2 | [PERF-04](performance.md#p2-perf-04-skip-shared-empty-subspaces-in-leaf-queries) | Core → Geometry | Skip empty shared subtrees while preserving the stored site partition. |
| P2 | [PERF-05](performance.md#p2-perf-05-avoid-a-quadratic-coefficient-search-for-the-final-state-sum) | Core | Avoid quadratic searches for weights in a final state sum. |
| P2 | [PERF-06](performance.md#p2-perf-06-reuse-delayed-state-evaluation-within-a-normalized-expectation) | Core → Normalize | Share delayed action evaluation across a normalized expectation. |
| P2 | [PERF-07](performance.md#p2-perf-07-prepare-family-operands-once-for-a-gram-matrix) | Lie | Reuse evaluated operands during Gram construction. |
| P2 | [PERF-08](performance.md#p2-perf-08-detect-a-zero-adjoint-representation-before-allocating-constraints) | Lie | Avoid the zero constraint matrix for abelian commutants. |
| P3 | [BUG-03](correctness.md#p3-bug-03-normalization-drops-the-expression-error-from-the-source-chain) | Normalize | Expose the expression error through the standard source chain. |
| P3 | [ARCH-08](structure.md#p3-arch-08-share-spin-chain-pairing-and-validation-policy) | Geometry → Spin models | Share neighbor pairing while retaining model-specific couplings. |
| P3 | [ARCH-09](structure.md#p3-arch-09-define-each-built-in-basis-order-once) | Spin and fermion bases | Define each basis order once and check against independent references. |
| P3 | [ARCH-10](structure.md#p3-arch-10-confine-the-unused-solver-and-restore-numerical-lint-coverage) | Lie | Limit the unused solver to its actual role and restore dead-code warnings. |
| P3 | [ARCH-11](structure.md#p3-arch-11-reassess-action-flags-maintained-only-for-inspection) | Core | Justify or remove stored action flags used for inspection. |

## Suggested sequence

1. Capture the [Pauli example](verification.md#pauli-string-projection),
   the Lie failure cases and the high-priority work counts as regression
   tests before changing evaluation order. The export size check and shared
   validation can proceed independently.
2. Address the numerical failures and the three P1 costs. Keep the
   [existing performance controls](../../decisions/core-evaluation-performance.md#follow-up-performance-baseline)
   for small inputs, deep trees and factored products.
3. Consolidate each invariant before optimizing its callers. Pair ARCH-02
   with BUG-01, ARCH-03 with PERF-05 and ARCH-05 with PERF-07. Review
   API compatibility for the consuming iterator (ARCH-04), hidden public
   methods (ARCH-05), trait bound (ARCH-06) and layout metadata (ARCH-07).
4. Check each accepted change against its examples and the
   [workspace matrix](../../design/verification.md#2-common-checks). Record
   effect sizes and any regressions separately from correctness.

## Boundaries to retain

The [requirements](../../requirements.md), [architecture](../../architecture.md)
and [feature contracts](../../README.md#2-feature-details) set the review scope.
The review included examples, shared tests, CI and native-provider selection.
[Verification](verification.md) records coverage and limits.

A state has a definite codomain and represents a ket `ℂ → H`. A bound
operator acts on `H → H`. Placement alone leaves spectators and the full
domain unresolved. Shared syntax storage and traversal are useful where
these contracts agree. Keep state action usable without primitive operator
multiplication and operator contractions usable without states. The
[general map question](../../future-work/state-and-operator.md) remains open.
Likewise, geometry owns site order, spaces own factor order and identities,
and the algebra-specific model decides how to pair modes. No separate
defect was identified in basic index issuance or chain boundary enumeration.

## Review status

- [x] Establish the current contracts and distinguish [deferred proposals](../../future-work.md).
- [x] Trace public entry points, internal representations and consumers.
- [x] Check findings against tests, call paths and isolated reproductions.
- [x] Prioritize the work and verify the references and document scope.

The review is complete. Each proposed item remains open until its change
is accepted and its checks pass. This directory is working material and
does not change the project's specifications.
