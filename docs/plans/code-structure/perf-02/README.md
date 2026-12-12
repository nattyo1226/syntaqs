# PERF-02 local evaluation

Implement variant A with shared expression handles, then measure the change
against the implementation at `5d4491e`. Keep state action independent of
operator products. Local operator reductions may require primitive equality
and a coefficient unit. Keep the public expression and basis types intact.

- [x] Record the baseline on spin-half products, shared syntax and small controls.
- [x] Share local term collection, collect after each multiplication, and
  reuse shared operands within one query.
- [x] Check numerical behavior, required capabilities, deep trees and work counts.
- [x] Run the same release probe and record results and limitations.

Variant A is complete. The comparison with variant B is deferred.

## Implementation

[Collected](../../../../crates/syntaqs-core/src/evaluate/terms.rs) shares a
sequence of local expression handles and optional coefficients. One implicit
unit can be carried without comparing coefficients. Equal primitives accumulate
in first-occurrence order. The [operator evaluator](../../../../crates/syntaqs-core/src/evaluate/local/operator.rs)
keeps a separate result for each orientation of a shared node. Local traces,
basis queries and placed blocks read those terms directly.

The handle type still admits nonprimitive syntax. The evaluator must maintain
the leaf invariant internally. This is the type guarantee to evaluate against
the cost of dedicated primitive handles in variant B. The agreed bounds
`O: PartialEq` and `C: One` are source-level requirements for custom local
operator reductions. Storage and delayed construction keep their previous
bounds. See [local evaluation](../../../design/primitive-expression.md#31-collected-local-terms).

## Measurements

On spin-half with `Complex<f64>`, let `A = Sx + Sz`. The trace, collection
and coordinate cases use an ordered product of N copies of A. The placed
case binds it to one factor. The final three product cases use N = 16.
The shared sum starts with `Sx * Sx` and adds the same handle to itself
12 times. Small controls cover construction of Sx, its trace, HS of A with
itself and action of A on Up.

| Case | Baseline ns | A ns | Baseline / A | Baseline allocations | A allocations |
| --- | ---: | ---: | ---: | ---: | ---: |
| `construct` | 10.7 | 11.2 | 0.96× | 1 | 1 |
| `primitive_trace` | 37.6 | 17.4 | 2.16× | 3 | 1 |
| `pair_hs` | 880.5 | 225.0 | 3.91× | 44 | 15 |
| `state_action` | 451.4 | 461.0 | 0.98× | 23 | 22 |
| `trace_4` | 3,786.8 | 583.2 | 6.49× | 200 | 28 |
| `trace_8` | 63,936.8 | 1,025.0 | 62.38× | 3,772 | 49 |
| `trace_12` | 1,137,375.0 | 1,310.8 | 867.70× | 61,341 | 69 |
| `trace_16` | 19,039,084.0 | 1,722.8 | 11,051.24× | 982,912 | 90 |
| `placed_trace` | 19,945,666.0 | 1,786.7 | 11,163.41× | 1,015,689 | 95 |
| `collect` | 20,392,208.0 | 1,859.8 | 10,964.73× | 982,915 | 92 |
| `coordinates` | 19,070,334.0 | 1,824.1 | 10,454.65× | 982,916 | 94 |
| `shared_sum` | 446,135.4 | 2,022.3 | 220.61× | 20,492 | 71 |

The product cases exercise strong cancellation. Since `A² = I/2`, at most
two primitives survive a multiplication. These speedups cannot be extrapolated
to arbitrary algebras. Construction and state action had slightly higher median
times. The [individual runs](measurements.csv) show the variation. No general
regression or improvement for those small controls follows from these timings.

## Reproduction

Run from the checkout root with Rust and Cargo available.

```sh
sh docs/plans/code-structure/perf-02/run.sh
```

The [runner](run.sh) uses a temporary Cargo package, the current checkout,
the [existing test allocator](../../../../tests/tests/core_allocation.rs) and
the [probe](probe.rs). To compare another checkout, invoke the same runner
by absolute path with that checkout as the working directory. Keep the
toolchain and resolved dependencies fixed.

The recorded runs used Rust 1.99.1 on `aarch64-apple-darwin` in release
mode. Each process doubles a batch until it takes at least 5 ms and reports
the median of nine batches in wall-clock nanoseconds per query. Timings
include dropping the output. Allocations count allocation, zeroed allocation
and reallocation calls in one separate query on the same thread. They do
not measure bytes or peak memory. The table reports medians of three process
runs per version in order baseline, A, A, baseline, baseline, A.

## Verification

Rust 1.99.1 passed formatting, all-feature Clippy with warnings denied,
the workspace all-target check without default features and all-feature
rustdoc with warnings denied. The all-feature workspace test run passed
550 tests. The eight existing NUM-01 cases in
[scaled contractions](../../../../tests/tests/scaled_contractions.rs) still
fail. No other target failed. The isolated Lie analysis suite passed 16 tests.

The [eight local regressions](../../../../tests/tests/local_operator_collection.rs)
also passed in release mode. They bound primitive products by 3N − 2 for
even powers through N = 32, and verify reuse, noncommutative order,
adjoints, nonreflexive values and extreme coefficients. In particular,
the final HS contraction normalizes contributions before summing the
large weights of a raising operator. This protects the local example
without solving general overflow or underflow in composite contractions.

Rust 1.85.0 passed 71 core unit tests and 20 shared tests across
`local_operator_collection`, `core_collect_terms` and `core_hs_inner_product`.
