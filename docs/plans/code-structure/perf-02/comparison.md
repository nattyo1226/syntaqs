# PERF-02 comparison of local term representations

**Variant B makes the primitive invariant explicit.** It reduced the time
for prebuilt spin-half product traces by 11–15% in this run, at the cost
of a second allocation when constructing each primitive expression. The
six-site calculation including construction changed by only 2.1% in elapsed
time and required 42 more allocations.

I recommend B for the stronger internal types and the repeated product
workload. A remains attractive when creating many short-lived expressions
or materializing state action results dominates the workload. The working
tree contains B. The [earlier baseline](README.md) is a separate comparison
against the implementation before incremental collection.

## What changed

| Concern | A at `a58777f` | B |
| --- | --- | --- |
| Collected state term | `LocalState<S, O, C>` handle | `Arc<S>` |
| Collected operator term | `LocalOperator<O, C>` handle | `Arc<O>` |
| Primitive access | The internal `Leaf` trait matches a node and assumes other variants are unreachable. | The [term type](../../../../crates/syntaqs-core/src/evaluate/terms.rs) holds the primitive directly. |
| Fresh syntax leaf | One allocation contains the node and payload. | The [node](../../../../crates/syntaqs-core/src/expression/local.rs) and payload use separate shared allocations. |
| Reconstruction | Reuses the leaf node. | Builds a new leaf node sharing the original payload. |
| Placed operator coordinates | Evaluates a primitive expression again. | [Expands the stored primitive](../../../../crates/syntaqs-core/src/basis/expansion/operator.rs) directly. |

Both versions use the same public bounds, including `O: PartialEq` and
`C: One` for local operator reductions. Neither requires primitive `Clone`,
`Eq`, `Hash` or ordering. State terms in B no longer need the operator type
parameter. Matching compares payloads using `PartialEq`, preserving
nonreflexive behavior even for identical pointers. The type ensures that
each operand is a primitive. The accumulator still enforces ordering,
coefficient collection and exact-zero removal.

## Matched measurements

Each time is the median of six process medians, in nanoseconds per query.
Time change is `100 × (B / A − 1)`, so negative values indicate less time.
The count column reports how often B took less time in six adjacent pairs.
Allocations include reallocations. They measure calls, with no byte or peak
memory measurement.

### Original local cases

| Case | A ns | B ns | Time change | B faster | A allocations | B allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `construct` | 11.9 | 21.1 | +77.7% | 0/6 | 1 | 2 |
| `primitive_trace` | 17.1 | 17.6 | +2.3% | 3/6 | 1 | 1 |
| `pair_hs` | 231.1 | 227.1 | -1.7% | 3/6 | 15 | 15 |
| `state_action` | 507.1 | 633.7 | +25.0% | 0/6 | 22 | 24 |
| `trace_4` | 615.9 | 534.2 | -13.3% | 6/6 | 28 | 28 |
| `trace_8` | 1,044.6 | 892.6 | -14.6% | 6/6 | 49 | 49 |
| `trace_12` | 1,385.9 | 1,226.2 | -11.5% | 6/6 | 69 | 69 |
| `trace_16` | 1,769.0 | 1,542.9 | -12.8% | 6/6 | 90 | 90 |
| `placed_trace` | 1,820.9 | 1,572.8 | -13.6% | 5/6 | 95 | 95 |
| `collect` | 1,824.7 | 1,589.1 | -12.9% | 5/6 | 92 | 93 |
| `coordinates` | 2,499.7 | 1,646.7 | -34.1% | 6/6 | 94 | 94 |
| `shared_sum` | 1,932.4 | 1,855.5 | -4.0% | 5/6 | 71 | 71 |

The [original probe](probe.rs) uses `Complex<f64>` and reuses one
`Sx + Sz` handle for each operand in a product. For `trace_16` both
versions allocate 90 times. Each retains incremental cancellation.
The difference between A and B is much smaller than the original gain
from eliminating exponential expansion. The absolute time for A's
coordinate query varied between the original and matched runs (1.82 µs
and 2.50 µs). Treat its percentage change as specific to this comparison.

### Construction and six-site workloads

| Case | A ns | B ns | Time change | B faster | A allocations | B allocations |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh_trace_16` | 4,171.1 | 3,983.0 | -4.5% | 6/6 | 234 | 266 |
| `build_chain` | 3,404.2 | 3,608.4 | +6.0% | 1/6 | 145 | 181 |
| `chain_action` | 11,441.3 | 11,130.8 | -2.7% | 5/6 | 362 | 368 |
| `chain_expectation` | 14,241.3 | 14,853.3 | +4.3% | 0/6 | 451 | 457 |
| `chain_coordinates` | 7,508.9 | 7,507.6 | <0.1% | 4/6 | 304 | 300 |
| `chain_total` | 17,923.0 | 17,555.1 | -2.1% | 6/6 | 596 | 638 |

[Additional cases](workflows.rs) include construction and destruction of
16 independently built sums in `fresh_trace_16`. Its extra 32 allocations
track the two new primitive payloads in each sum. The chain cases reuse six
factor spaces for an open spin-half Heisenberg chain with unit coupling.
They check a Néel energy of 1.25 and 15 Cartesian operator coordinates.
`build_chain` builds the state and Hamiltonian. The next three rows reuse
both inputs. `chain_total` builds both and computes the expectation in one
call. It is timed separately, so the individual medians need not add up.
The small differences here do not establish a consistent chain speedup.

## Reproduction

The two binaries used identical probe source and dependency locks, Rust
1.99.1, release mode and `aarch64-apple-darwin`. A came from a clean
archive of `a58777f`. B came from this working tree. Each suite ran in
the order A B B A repeated three times, with no concurrent builds during
measurement. Each process calibrated a batch to at least 5 ms, timed nine
batches with `Instant`, and counted allocations in one separate call using
the existing [test allocator](../../../../tests/tests/core_allocation.rs).
The [raw process medians](comparison.csv) retain all six runs for each
version in execution order within that version.

For a single run, use the two commands below in the checkout being tested.
Use the absolute path of B's [runner](run.sh) when measuring A. For matched
runs, build each binary once, then alternate executions in the order above.

```sh
sh docs/plans/code-structure/perf-02/run.sh local
sh docs/plans/code-structure/perf-02/run.sh workflows
```

## Verification of B

Rust 1.99.1 passed formatting, the workspace all-target check without
default features, all-feature Clippy and rustdoc with warnings denied.
The all-feature workspace suite passed 552 tests. Only the eight previously
failing [NUM-01 cases](../../../../tests/tests/scaled_contractions.rs)
failed. The [new sharing checks](../../../../crates/syntaqs-core/src/expression/local/tests.rs#L622)
cover operator reconstruction, a non-Clone borrowed state payload and its
final drop. Rust 1.85.0 passed 73 core unit tests and 20 shared tests
for local collection, placed collection and HS. Both runner modes were
also executed separately to check reproduction.
