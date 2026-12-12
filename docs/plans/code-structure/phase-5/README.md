# Phase 5 — Remaining maintenance work

Baseline: `682dc8b`. Preserve public basis ordering, numerical policies,
model signs, site order and lazy evaluation.

- [x] BUG-03 — expose expression causes and test display and downcasting.
- [x] ARCH-10 — restrict the general solve to tests and check production
  warnings and Gram projection.
- [x] ARCH-09 — define built-in basis orders once and compare expansions
  against independent matrices.
- [x] ARCH-08 — share chain neighbor pairing and validate both spin models.
- [x] ARCH-11 — remove action flags, test sharing and measure state handles,
  construction times and allocations.

## Implementation and evidence

- [BUG-03](../correctness.md#p3-bug-03-normalization-drops-the-expression-error-from-the-source-chain).
  Before the change, the [source regression](../../../../crates/syntaqs-normalize/tests/expectation.rs)
  observed `None` for `MissingIndex`. Both placement errors now retain their
  display and downcast through `Error::source()`. Zero norm has no cause.
- [ARCH-10](../structure.md#p3-arch-10-confine-the-unused-solver-and-restore-numerical-lint-coverage).
  Keep the SVD rank tests and their solver under `cfg(test)`. The
  [Gram tests](../../../../crates/syntaqs-lie/src/family/gram/tests.rs)
  check that projecting two targets after factorization requires no further
  spectral analysis or LU. The [matrix reference tests](../../../../crates/syntaqs-lie/tests/operator_family.rs)
  also cover nonorthogonal projections and independent rank settings.
- [ARCH-09](../structure.md#p3-arch-09-define-each-built-in-basis-order-once).
  Each of the nine built-in bases uses one constant array for lookup in
  both directions. Reverse lookup scans at most nine members. Numeric
  expansion uses named members. Independent order, matrix and minimal
  coefficient tests exercise all three algebras.
- [ARCH-08](../structure.md#p3-arch-08-share-spin-chain-pairing-and-validation-policy).
  [SiteMapper](../../../../crates/syntaqs-geometry/src/mapping.rs) returns
  borrowed tuples for the built-in chain relation. The right leaf varies
  fastest. The iterator reopens the right leaf stream for each left leaf
  and allocates no vector per pair. The [geometry tests](../../../../crates/syntaqs-geometry/tests/space.rs)
  check the order against the generic Cartesian iterator, two-site
  periodic boundaries, empty sites and indices without Clone or Eq.
  [Spin-half](../../../../crates/syntaqs-spin-half/tests/systems.rs) and
  [spin-one](../../../../crates/syntaqs-spin-one/tests/models.rs) retain
  their independent checks of model semantics and validation.
- [ARCH-11](../structure.md#p3-arch-11-reassess-action-flags-maintained-only-for-inspection).
  Derived Debug shows the existing `Act` nodes. The `has_action` and
  `pending_action` fields are gone. Re-evaluating a collected state
  performs no further primitive actions. The original state and
  unaffected tensor children retain their shared nodes.

## State construction measurements

A temporary downstream binary compared release builds of `682dc8b` and
Phase 5 on Rust 1.99.1. On this target, `LocalState<u8,u8,f64>` shrank
from 16 to 8 bytes and `State<usize,u8,u8,f64>` from 32 to 24 bytes.
These sizes depend on the compiler and target.

Each input had 4,096 terms, delayed actions or tensor factors. Sums shared
one primitive state. The action chains reused one operator and the placed
operator was bound. The tensor used distinct factors. Inputs were prepared
before timing. Times exclude result destruction and evaluation. They are
medians of 15 process medians per build, with 101 timed constructions per
process after warmup. Each case ran in a separate process with the default
allocator. A separate counting allocator measured additional live Rust
allocation bytes while holding the result.

| Construction | Time before (µs) | Time after (µs) | Bytes before | Bytes after |
| --- | ---: | ---: | ---: | ---: |
| Local sum | 7.54 | 6.50 | 65,584 | 32,808 |
| Placed sum | 25.04 | 21.50 | 65,592 | 32,816 |
| Local action chain | 35.83 | 28.13 | 196,608 | 163,840 |
| Placed action chain | 61.17 | 49.79 | 229,376 | 196,608 |
| Tensor | 76.08 | 70.33 | 131,128 | 98,352 |

Initial runs timed several cases in one process with allocation counting
enabled. Local action times varied enough to reverse the comparison.
The table separates timing and allocation measurement. It describes these
construction workloads only.

## Verification

Rust 1.85.0 and 1.99.1 passed the all-feature workspace build and the
all-target check without defaults. Each passed 572 default tests, 599
all-feature tests and 571 tests without defaults.

Stable passed both formatting checks, workspace Clippy and rustdoc with
warnings denied. Compiling the Lie library with `--force-warn dead-code`
produced no warnings. The Lie-only integration tests passed all 20 cases.
Both example configurations reported a one-dimensional center and two
three-dimensional ideals. The downstream BLAS/LAPACK fixture passed for
f32 and f64.
