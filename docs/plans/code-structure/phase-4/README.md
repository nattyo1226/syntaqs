# Phase 4 — Space traversal, coordinates and export

- [x] PERF-04 — use stored factor counts and skip empty subtrees.
- [x] ARCH-04 — share checked flat numbering in core.
- [x] ARCH-07 — record backend storage in matrix metadata and make dense
  layout optional.

## API changes

`HilbertSpace::factor_count()` returns the number of indexed factors in
constant time. It counts a one-dimensional indexed factor and skips a unit.
The [space contract](../../../design/hilbert-space.md#9-public-apis)
preserves every direct child, including empty geometry sites.

[`Coordinates::into_flat_entries()`](../../../../crates/syntaqs-core/src/basis.rs)
moves coefficients without a Clone bound. Both flat iterators use the
same rightmost-fastest numbering. Each entry is checked independently,
so a leading zero can keep an index representable even if the full dimension
overflows. Export's duplicate conversion module was removed.

**Breaking change.** `MatrixMetadata::layout()` now returns `Option<Layout>`.
For a dense check use `metadata.layout() == Some(Layout::RowMajor)`.
For backend-independent code match `metadata.storage()` against
`Storage::Dense(layout)` and `Storage::Csc`. Both enums live in
`syntaqs_export::matrix::metadata`. The [export contract](../../../design/export.md#22-exported-and-metadata)
applies equally to metadata extracted with `into_parts()`. The stored
coefficients and the orientation of the action matrix are unchanged.

## Shared-unit measurements

A temporary Rust 1.99.1 release binary compared `8166286` with Phase 4.
Starting with the unit, each level formed `h.tensor(&h)`. The mixed input
was the ordered tensor of `h`, one spin-half factor and `h`. Construction
was excluded. The basis query enumerated both spin-z states. Each value
is the median of five process medians with seven timed batches per process.
The binaries alternated order and used black-box inputs and outputs.

| Depth | Unit dimension before (µs) | Mixed basis before (µs) | Mixed basis after (µs) |
| ---: | ---: | ---: | ---: |
| 12 | 10.80 | 22.60 | 0.239 |
| 15 | 86.84 | 176.45 | 0.207 |
| 18 | 697.56 | 1,359.50 | 0.205 |
| 21 | 5,498.38 | 11,205.38 | 0.199 |

After the change the unit dimension query was below 1 ns per call in
the batched measurement, close to loop overhead. The structural check
is more useful here. At depth 64, the [leaf iterator test](../../../../crates/syntaqs-core/src/space.rs)
checks that a unit schedules no work. With two factors and two shared
units, the iterator visits exactly five nodes, the root and its four children.

### Nonempty controls

Filtering every child before pushing it slowed flat traversals. The final
iterator checks the stored factor index when visiting a tensor, skips
descent into empty subtrees and follows singleton chains directly.
The table compares median times for `indices().count()` over five runs.
Small differences between the baseline and final implementation are
within the range of timing variation observed during development.

| Input | Baseline (µs) | Filter before push (µs) | Final (µs) |
| --- | ---: | ---: | ---: |
| One factor inside 20,000 singleton tensors | 41.50 | 39.75 | 39.98 |
| 5,000 flat factors | 4.58 | 10.66 | 4.54 |
| Six flat factors | 0.042 | 0.081 | 0.043 |

## Regression coverage

- [Basis capability tests](../../../../crates/syntaqs-core/tests/basis_capabilities.rs)
  check unit enumeration with a failing primitive dimension and a single
  factor surrounded by shared units. [Geometry tests](../../../../crates/syntaqs-geometry/tests/space.rs)
  check that the original site partition survives.
- [Core unit tests](../../../../crates/syntaqs-core/src/basis.rs) move non-Clone
  weights through an exact-length iterator containing both `usize::MAX`
  and an overflowing entry. [Integration tests](../../../../tests/tests/core_basis_expansion.rs)
  compare borrowing and consuming iterators on nested ordinary and graded
  spaces in a nonorthogonal basis.
- [Matrix tests](../../../../crates/syntaqs-export/tests/exports.rs)
  compare asymmetric complex matrices across Vec, direct ndarray,
  Vec-to-ndarray and CSC. They check the metadata after extracting CSC data.

## Verification

Rust 1.85.0 and 1.99.1 passed the all-feature workspace build, the
all-target check without defaults and the workspace tests (570 default,
597 all features, 569 without defaults on each toolchain).

Stable also passed both formatting checks, Clippy and rustdoc with warnings
denied. The focused export tests passed with no optional backend (15),
ndarray alone (16), sprs alone (17) and both backends (18).
