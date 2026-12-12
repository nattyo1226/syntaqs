# Phase 2 — Lie evaluation and core integration

Preserve the [Lie validation contract](../../../design/lie.md) and public
selection coordinates. Keep the existing hidden core entry points callable.

- [x] ARCH-01 — select shared handles directly. Check product counts and context.
- [x] ARCH-05 — let core handle the ordinary commutator fallback. Compare
  both paths with symbolic brackets on ordinary and graded spaces.
- [x] ARCH-06 — run placed analysis without a parity operator.
- [x] PERF-07 — reuse prepared overlaps for Gram columns. Check all ordered
  entries, product counts and peak allocation.
- [x] PERF-08 — generate matrix units for exactly zero adjoints. Compare
  diagnostics with dense analysis and measure allocation separately from output.

## Results

[Selection](../../../../crates/syntaqs-lie/src/family/transform.rs#L99-L125)
retains the dense selection matrix and the original context. The
[product counter](../../../../crates/syntaqs-lie/tests/operator_family.rs#L573-L606)
records only the four overlaps after selecting the first primitive twice
and leaving a product unselected. With eight local products the Gram
query performs 80 primitive products (16 to prepare operands and 64 to
contract them), for repeated handles and distinct inputs alike. The
pairwise implementation required 192 for the same operation count model.

[Core](../../../../crates/syntaqs-core/src/evaluate/collect.rs#L83-L127)
owns sparse eligibility and fallback. The existing optional collector
remains callable for compatibility. The [Lie adapter](../../../../crates/syntaqs-lie/src/expression.rs)
uses the complete operation for closure and retains the factor −i.
The minimal algebra exercises both local and placed analysis without a
parity operator.

[Full commutant tests](../../../../crates/syntaqs-lie/src/invariant/tests.rs)
compare each matrix unit and diagnostic with the dense reference in both
precisions. They check overflow and nonzero constraints classified as rank
zero. The symmetric commutant used in decomposition is unchanged.

## Measurements

A temporary downstream release binary compared `38dfe29` with Phase 2 on
Rust 1.99.1, f64, single-threaded OpenBLAS. Each value is the median of
three process medians, each with seven timed batches after warmup. Batch
sizes were 100 local Gram queries, 10 placed queries and 2 commutant queries.
Both builds used the same counting system allocator. Peak bytes measure
additional live Rust allocations during one query, including its result.
Native allocations and process overhead are excluded.

| Query | Before (µs) | After (µs) | Peak bytes before | Peak bytes after | Result bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Gram, 16 copies of Sx × Sz | 137.0 | 54.7 | 4,696 | 6,832 | 4,224 |
| Gram, Sx × (k Sz), k = 1…16 | 128.0 | 50.9 | 4,648 | 6,832 | 4,224 |
| Gram, 24 distinct sites with 2 Sz | 288.1 | 81.2 | 11,160 | 18,576 | 9,472 |
| Full commutant, same 24 sites | 5,309.1 | 61.8 | 69,078,528 | 2,718,720 | 2,718,720 |

Gram preparation trades extra live memory for fewer evaluations. These
examples support using the existing batched operation without a dedicated
two-sided cache. The commutant timing starts with a prepared adjoint
representation. Its n² output matrices still require n⁴ scalar entries.

## Verification

Both Rust 1.85.0 and 1.99.1 passed the all-feature workspace build,
the all-target check without default features and the workspace tests
(559 default, 586 all features, 558 without default features). Both also
passed the 14 focused invariant tests including the small nonzero case.

On stable, both formatting checks, Clippy and rustdoc with warnings denied
passed. The Lie-only integration run passed 20 tests. The Lie-only and
all-feature examples both returned a one-dimensional center and two
three-dimensional ideals. The downstream BLAS/LAPACK fixture passed for
f32 and f64.
