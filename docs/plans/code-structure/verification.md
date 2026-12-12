# Review evidence

Reviewed 2026-12-12 at `4f0fb100bc5ba1046153a7b6521cc4e658ccad7d`.
These checks describe the original revision. The [review](README.md) links
to the later implementation and verification results for each finding.

## Coverage

| Area | Evidence examined |
| --- | --- |
| Core | Primitive capabilities, coefficient arithmetic, expression construction and formatting, sharing and destruction, space indexing, action and contraction, graded exchanges, term collection, basis expansion and enumeration. |
| Basic and geometry | Index identity, ordering, site and factor ownership, boundary rules, borrowing, lazy validation, nested sites and leaf combinations. |
| Normalize and export | Error conversion, evaluation reuse, coordinates, vector and action-matrix paths, metadata, dense and sparse storage checks. |
| Lie | Local and placed adapters, family contexts, projection and validation, transformations, adjoint representations, commutants, center, decomposition, numerical kernels and native linkage. |
| Spin-half, spin-one and fermion | Local rules, basis order, physical normalization, model construction and independent matrix tests. |
| Integration | Workspace manifests, examples, shared fixtures, downstream linkage, [CI](../../../.github/workflows/ci.yml), feature combinations and existing [performance decisions](../../decisions/core-evaluation-performance.md). |

This was a repository review with targeted dynamic checks. It did not
prove every algebraic law for every custom type or rederive every entry in
the spin-one multiplication table. The [spin-one contract tests](../../../crates/syntaqs-spin-one/tests/contracts.rs#L65-L106)
compare the ordered primitive products with independent matrices.

## Workspace checks

The [common checks](../../design/verification.md#2-common-checks) ran on
a 64-bit host with system OpenBLAS 0.3.33. Builds and tests used the
locally resolved dependencies with `--locked --offline`. Counts include
doctests and compile-fail examples. Feature configurations overlap.

| Check | Rust 1.85.0 | Rust 1.99.1 |
| --- | ---: | ---: |
| Build workspace with all features | Passed | Passed |
| Check all targets without default features | Passed | Passed |
| Workspace tests with default features | 517 passed | 517 passed |
| Workspace tests with all features | 540 passed | 540 passed |
| Workspace tests without default features | 516 passed | 516 passed |
| Lie example without export backends | Passed | Passed |
| Shared Lie analysis without export backends | 16 passed | 16 passed |
| Downstream f32/f64 BLAS/LAPACK executable | Passed | Passed |

Additional checks on Rust 1.99.1 covered individual features and diagnostics.

- Workspace and downstream formatting, all-target all-feature Clippy with
  warnings denied, and all-feature rustdoc without dependencies with
  warnings denied.
- Separate `syntaqs-export` runs passed 20 tests for Vec, 21 for ndarray
  and 22 for sprs. `syntaqs-tests` passed 48 in each separate run.
- The all-feature Lie example and the downstream dependency-tree checks
  passed. The neutral dependency tree selected no native provider. The
  application selected system OpenBLAS through `blas-src`.
- A separate `cargo rustc -p syntaqs-lie --lib -- --force-warn dead-code`
  diagnostic exposed the unused solver recorded in ARCH-10.

The review did not run hosted CI, a dedicated `no_std` target, other native
providers or the archived benchmark suites. Host dependency inspection for
core, geometry, spin-half and fermion showed no target-side `std` feature
on their numerical dependencies in isolation.

## Independent checks

Temporary Rust binaries outside the workspace used path dependencies on
this checkout. All four [correctness cases](correctness.md) reproduced on
both Rust versions with the same native provider. The performance probes
used Rust 1.99.1. Each finding specifies the inputs, measured quantities
and controls. The evidence uses call counts or storage dimensions unless
explicitly identified as release timings.

A separate deterministic check generated 4,000 pairs of three-mode fermion
expressions for each tensor kind. The factor IDs were `[7, 2, 5]`. A binary
tree combined 2–13 leaves with sums, products, adjoints and exactly
representable complex scales. The reference populated 8×8 matrices directly
from occupation bits and used preceding occupied modes for graded signs.

- All 8,000 pairs matched for trace of the left operator, HS cross overlap
  and left self-overlap. For each left operator one chosen column matched
  before collection, after collection and after Majorana basis expansion.
- The optimized commutator returned a result for 1,113 ordinary and 1,251
  graded pairs. All eight columns matched direct matrix commutators in those
  cases. This sample used `Complex<f64>` and did not exhaust all expressions.

## Pauli string projection

This example reproduces NUM-01 and compares the two coefficient placements.
Run it as a Rust 2024 binary with the [example package](../../../examples/Cargo.toml)
dependencies and the `lie` feature, or use a temporary binary with direct
dependencies on `syntaqs-core`, `syntaqs-lie`, `syntaqs-spin-half`,
`num-complex` and the [development provider](../../../support/blas-provider/README.md).
The final column reports whether the string belongs to the real span of
identity. Both inputs should give `1 1 false` for self-overlap, residual
and membership.

```rust
extern crate blas_provider as _;

use num_complex::Complex32;
use syntaqs_core::{expression::composite::Operator, space::HilbertSpace};
use syntaqs_lie::{family::OperatorFamily, numerical::options::NumericalOptions};
use syntaqs_spin_half::{SpinHalf, operator::SpinHalfOperator as Op};

type Spin = SpinHalf<Complex32>;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = NumericalOptions::<f32>::default();
    for n in [74, 75] {
        let space = HilbertSpace::tensor_all((0..n).map(HilbertSpace::factor))?;
        let outer =
            Spin::operator_product_from(space.leaves().map(|f| (Op::Sx, f)))?.scaled(2_f32.powi(n));
        let local = Spin::try_operator_product(
            space
                .leaves()
                .map(|f| Spin::operator(Op::Sx).scaled(2_f32).at(f)),
        )?;
        let identity = Operator::<_, Op, Complex32>::identity();
        let family = OperatorFamily::new_in([identity], &space)?;
        for target in [outer, local] {
            let norm_sq = target.hs_inner_product_in(&target, &space)?.re;
            let p = family.project(&target, &options)?;
            println!("{n} {norm_sq} {} {}", p.residual_norm(), p.in_span());
        }
    }
    Ok(())
}
```

For each size, the first row uses one outer scale and the second uses
local scales. The example produced the following output on both toolchains.

```text
74 1 1 false
74 1 1 false
75 0 0 true
75 1 1 false
```

After the [NUM-01 change](num-01/README.md) all four rows have squared
norm 1, residual 1 and membership `false`.
