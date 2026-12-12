# Phase 3 — State evaluation

Use the shared state evaluator and preserve the public coefficient bounds,
first-occurrence order, exact cancellation and graded action semantics.

- [x] ARCH-03 — move shape recognition and tensor ranges into the term table.
  Check early stopping, collapsed sums, child sharing and nested odd actions.
- [x] PERF-05 — index composite sums by ordered shape IDs. Check coefficient
  comparisons on final and intermediate sums and test nonreflexive inputs.
- [x] PERF-06 — share state evaluation within one normalized expectation.
  Check action counts, error precedence, binding overrides and minimal bounds.

The baseline at `4c8d9b6` already shared the local evaluator within one
inner product. Both paths used 257 actions for a normalized expectation
with 128 pending identity actions.

## Decisions and regression coverage

- [State terms](../../../../crates/syntaqs-core/src/evaluate/state_terms.rs)
  store reconstruction data in each shape. Only the term table interprets
  a shape ID. A tensor update carries the selected child range back to that
  table. The [scheduler](../../../../crates/syntaqs-core/src/evaluate/composite.rs)
  still decides whether a graded action visits the prefix. Tests cover
  [partial updates and collapsed sums](../../../../crates/syntaqs-core/src/evaluate/tests/stopping.rs)
  and [ordered sums with equal, differing and NaN weights](../../../../crates/syntaqs-core/src/evaluate/tests/state.rs).
- The ordered sequence of child IDs indexes possible matching sums. Compare
  weights only among candidates in this group. The first implementation
  scanned every common prefix. With 128 sums differing only in the last
  weight it needed 553,216 comparisons and was about 34% slower than the
  baseline. Starting at the last mismatch reduced that to 41,215. Tests
  vary the first, middle and last positions. A match still requires checking
  all weights. With many distinct coefficient vectors in one group the
  number of candidate comparisons can still grow quadratically.
- Two hidden [core operations](../../../../crates/syntaqs-core/src/evaluate/inner_product.rs)
  provide the contractions to [normalize](../../../../crates/syntaqs-normalize/src/expectation.rs).
  Local preparation returns a denominator and a deferred numerator.
  Composite preparation returns a numerator and a deferred self-overlap.
  [Regression tests](../../../../crates/syntaqs-normalize/tests/expectation.rs)
  cover the [error order and binding policy](../../../design/normalization.md)
  and count primitive actions. No evaluator or cache needs to outlive the query.

## Measurements

A temporary downstream binary used release builds of `4c8d9b6` and Phase 3
with Rust 1.99.1. The two binaries alternated order over five runs each.
Times are medians of process medians, each based on five batches after
warmup. Batch sizes were 100 for delayed identities, 10 for evaluating
the spin state, 5 for its expectations and 1 for each sum. Peak bytes
measure additional live Rust allocations during one call, including its
result, with a counting system allocator. Timings include instrumentation.
Small timing differences may reflect run-to-run variation.

### Composite sums

Each root sum enumerates all K binary product states with constant weight 2
or distinct weights 2 through K+1. The intermediate case applies an
identity primitive on the first factor before returning the state.

| K | Root comparisons, constant | Root comparisons, distinct | Intermediate comparisons, constant | Intermediate comparisons, distinct |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 255 → 192 | 2,208 → 192 | 575 → 576 | 4,544 → 576 |
| 1,024 | 4,095 → 3,072 | 526,848 → 3,072 | 9,215 → 9,216 | 1,055,744 → 9,216 |
| 4,096 | 16,383 → 12,288 | 8,398,848 → 12,288 | 36,863 → 36,864 | 16,805,888 → 36,864 |

| Query | Time (µs), before → after | Peak bytes, before → after |
| --- | ---: | ---: |
| Root, 4,096 constant | 3,225 → 2,752 | 4,368,760 → 3,913,072 |
| Root, 4,096 distinct | 11,729 → 2,906 | 4,375,688 → 3,916,848 |
| Intermediate, 4,096 constant | 4,184 → 3,541 | 4,443,120 → 3,921,896 |
| Intermediate, 4,096 distinct | 20,310 → 3,848 | 4,450,048 → 3,925,672 |
| 128 sums of 64 terms, all weights shifted | 4,085 → 3,480 | 1,743,720 → 1,326,736 |
| 128 sums of 64 terms, last weight varies | 3,745 → 3,613 | 1,743,720 → 1,327,200 |

### Normalized expectations

Each path returned one for the normalized identity. Counts include the
final operator. Both paths require N+1 primitive actions.

| N | Actions on either path | Local (µs) | Composite (µs) |
| ---: | ---: | ---: | ---: |
| 1 | 3 → 2 | 0.75 → 0.34 | 2.16 → 1.28 |
| 16 | 33 → 17 | 4.09 → 2.00 | 7.94 → 4.40 |
| 128 | 257 → 129 | 22.42 → 10.53 | 52.07 → 22.25 |

The [six-site open Heisenberg chain](../../../../examples/src/bin/heisenberg.rs)
used J = 1 and a Néel input. The query state had two pending Hamiltonian
actions. Both builds returned a normalized energy of 2.2437369519832986.

| Query | Time (µs), before → after | Peak bytes, before → after |
| --- | ---: | ---: |
| Evaluate H²ψ | 63.54 → 61.45 | 52,712 → 39,232 |
| Normalized energy of H²ψ | 298.34 → 237.83 | 117,568 → 78,256 |

The evaluated state retained 3,360 bytes in both builds. On Phase 3,
explicitly materializing it and then computing two independent contractions
took 262.08 µs at 58,760 peak bytes. The shared path was faster and used
more peak memory than this alternative.

## Verification

Rust 1.85.0 and 1.99.1 passed the workspace build with all features,
the all-target check without default features and all three test runs
per toolchain (566 default, 593 all features, 565 without defaults).
Stable also passed both formatting checks, Clippy and rustdoc with warnings
denied. The Heisenberg example returned energy 1.25 and norm 1 with
normalization alone and with all features. Dense and sparse energies agreed.
