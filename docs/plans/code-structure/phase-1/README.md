# Phase 1 — Lie validation and reconstruction

Keep the public API, diagnostic types and user-selected tolerances. Validate
the expressions returned by each operation and report failure explicitly.
The [Lie contract](../../../design/lie.md) defines the checks and retry policy.

## Work and evidence

- [x] Reproduce BUG-01 and BUG-02 after NUM-01 at `30d0343`.
- [x] ARCH-02 — [share Gram rank analysis](../../../../crates/syntaqs-lie/src/family/gram.rs)
  and reserve LU for solves. [Call counts](../../../../crates/syntaqs-lie/src/family/gram/tests.rs)
  confirm one spectrum for the input and one for the actual output of
  each basis change, with no LU. Projection preparation uses one input
  spectrum and one LU. Output validation adds HS evaluations, so these
  counts alone do not imply an end-to-end speedup.
- [x] BUG-01 — verify the final orthogonal or orthonormal family, including
  component basis changes. [Center extraction](../../../../crates/syntaqs-lie/src/invariant.rs#L264-L303)
  checks each nonempty family and the joint defect with both cross blocks.
- [x] BUG-02 — validate the fixed center before sampling. Accept the actual
  reconstructed ideals only after their checks pass. [Controlled tests](../../../../crates/syntaqs-lie/src/decomposition/spectral/tests.rs)
  exercise recovery, rank loss, Hermiticity failure, exhaustion and nonfinite
  errors. A [fixed center failure](../../../../crates/syntaqs-lie/src/decomposition/tests.rs)
  consumes no draws.

## Public API probes

The [original cases](../correctness.md#p2-bug-01-successful-basis-changes-can-fail-their-own-orthonormality-check)
were repeated in a temporary downstream binary with f64 and single-threaded
OpenBLAS. These values describe one environment. Regression tests use the
reported tolerance and controlled inputs rather than requiring a particular
eigenvector basis or seed outcome.

| Case | Before | After |
| --- | --- | --- |
| `[Z, Z + 1e-4 I]` with `Z = 2 Sz` | Both basis normalization and center extraction succeeded despite a defect of 3.58e-9 above 2.41e-12 | Both return `ConstraintResidual` with the same defect and bound |
| `[Z, Z + 1e-2 I]` | Both passed | Both pass, defect 2.88e-14 |
| [Two commuting triples](../correctness.md#p2-bug-02-reconstruction-failure-bypasses-the-remaining-spectral-attempts), seed 17, one attempt | Bare reconstruction error | `DecompositionExhausted` with one rejected attempt |
| Same family and seed, eight attempts | Same bare error on attempt one | Two ideals accepted on attempt two |

The reconstruction tests retain the earlier internal validation even when
the final expressions fail. Under the existing public enum, rank loss is
recorded as `Validation` without a separate numerical rank payload.

## Verification

On Rust 1.85.0 and 1.99.1, all 581 workspace tests passed with all features
enabled. All workspace targets also passed cargo check with default features
disabled. Focused runs on each toolchain passed 129 syntaqs-lie tests and
20 Lie integration tests. The Lie-only example returned a one-dimensional
center and two three-dimensional ideals.

Formatting, Clippy with warnings denied, and rustdoc with warnings denied
passed on stable. The factorization tests count operations. They do not
measure wall-clock performance.
