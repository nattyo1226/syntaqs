# Verification structure and commands

Updated: 2026-12-12

## 1. Verification responsibilities

Use the commands below to check workspace behavior, optional backends, and
application-owned native linkage. The coverage inventory below describes test
intent and placement rather than a specific test run. Feature designs own
their mathematical contracts and boundary cases.

Production-library tests live in each crate's `tests/` and unit tests. [syntaqs-tests](../../tests/README.md) holds shared three-level and graded two-state algebras, non-orthonormal bases, independent references, and core/normalize/export/Lie integration tests. [Examples](../../examples/README.md) include end-to-end model and Lie workflows. Production crates do not depend on test packages.

Place unit tests under the module they exercise. Shared integration-test helpers use `tests/common/mod.rs`, so `mod common` can import them without Cargo discovering an additional test target. Core unit tests may also reference the coefficient fixture there with `#[path = "../tests/common/mod.rs"]`.

## 2. Common checks

Run from the repository root with Cargo and the selected Rust toolchain available
on PATH. Linked workspace tests and examples use the internal
[BLAS provider](../../support/blas-provider/README.md) and require system OpenBLAS,
including LAPACK, and pkg-config. Downstream applications choose their own
provider as described in [native linkage](../../crates/syntaqs-lie/README.md#native-linkage).

```sh
cargo build --workspace --all-features
cargo test --workspace
cargo test --workspace --all-features
cargo test --workspace --no-default-features
cargo check --workspace --all-targets --no-default-features
cargo fmt --all -- --check
cargo fmt --manifest-path tests/fixtures/lie-blas/Cargo.toml -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
```

Match the configured CI toolchains when selecting checks:

| Checks | Toolchains |
| --- | --- |
| Workspace default/all/no-default-feature tests | Rust 1.85.0 and stable |
| All-feature build and all-target no-default-feature check | Rust 1.85.0 and stable |
| Formatting, Clippy, and rustdoc | Stable |

Run the Lie example and shared integration tests independently of export backends,
and verify the downstream application-owned native link:

```sh
cargo run -p examples --no-default-features --features lie --bin lie_algebra
cargo run -p examples --all-features --bin lie_algebra
cargo test -p syntaqs-tests --no-default-features --features lie --test lie_analysis
cargo run --manifest-path tests/fixtures/lie-blas/Cargo.toml
```

For independent optional-backend checks, use `cargo test -p syntaqs-export --no-default-features` and `cargo test -p syntaqs-tests --no-default-features` with no backend, `--features ndarray`, and `--features sprs`. Workspace all-features covers both together. Keep separate package checks because workspace runs may unify features from other packages.

Compare algebraic evaluation, expansion, and dense/sparse output at both precisions against independent small matrices, Fock-space sign rules, and Gram matrices. Do not construct reference values using the evaluator/export under test. Follow [numerics](numerics.md) for approximate comparison, exact zero, and cancellation residuals. Capability tests and compile_fail doctests also check bounds and incompatible type combinations.

### 2.1. Regression coverage

The shared integration suites below complement the feature-specific verification
targets in each design document:

| Area | Coverage and references |
| --- | --- |
| Ordinary and graded composition | [core_tensor_products.rs](../../tests/tests/core_tensor_products.rs) compares two- and three-factor calculations against independent ordinary Kronecker matrices for `f32` and `f64`, covering kinds, identifications, mixed-kind rejection, subsystems, fallible input precedence, CAR, `Act` scope, local-embedding homomorphisms, three odd components, adjoints, inner products, and ordinary trace. |
| Basis and numerical integration | [core_basis_expansion.rs](../../tests/tests/core_basis_expansion.rs), [export_tensor_products.rs](../../tests/tests/export_tensor_products.rs), and [normalize_tensor_products.rs](../../tests/tests/normalize_tensor_products.rs) cover intrinsic coordinates, re-expansion, non-orthonormal bases, empty bases, metadata, all output backends, normalization, and expectations at both precisions. |
| Dimension-normalized HS inner products | [core_hs_inner_product.rs](../../tests/tests/core_hs_inner_product.rs) compares against explicit `Tr(A†B)/D`, including empty spaces, spectators, explicit-space binding overrides, extreme coefficient scales, and `⟨I, I⟩ = 1` on 2048 factors whose total dimension overflows, without requiring a state type, `Dimension`, or integer conversion. |
| Exact primitive collection | [core_collect_terms.rs](../../tests/tests/core_collect_terms.rs) checks exact primitive collection and ordinary/graded signs at `f32`/`f64` without primitive `Clone` or `Dimension`. |
| Lie analysis | The shared package's `lie` feature enables [lie_analysis.rs](../../tests/tests/lie_analysis.rs) and [lie_decomposition.rs](../../tests/tests/lie_decomposition.rs). Detailed targets are maintained in [Lie verification](lie.md#8-verification). |
| Sharing, capabilities, and large spaces | Capability tests cover borrowed and non-`Clone` primitives, operation-specific numeric bounds, and action without primitive `Product`. [core_tensor_products.rs](../../tests/tests/core_tensor_products.rs) includes separated states and local traces on 80 factors without dense intermediates, and evaluation/destruction through 20,000 graded wrappers on a 128 KiB stack. |
| Formatting | [formatting.rs](../../crates/syntaqs-core/tests/formatting.rs) covers all expression node kinds, parentheses, multiline output, complete `Debug` identifiers, output errors, shared-subexpression classification, and display/destruction at depth 20,000 on a 128 KiB stack. |
| Local algebras and physical models | Follow [local algebra](local-structure.md), [geometry](geometry.md), and [model](models.md) verification targets. |

Reference values for graded tests come from the [test-only two-state algebra](../../tests/src/graded.rs) and independently assembled ordinary matrices. They do not depend on production fermion rules or the evaluator under test. Resource and depth regression sizes are specific test cases, not general performance bounds.

### 2.2. Evaluation and resource regressions

Evaluation regressions prefer call counters and mathematical invariants over
timing thresholds, distinguishing skippable work from work required to preserve
results:

| Boundary | What is verified |
| --- | --- |
| [Binding](../../crates/syntaqs-core/src/expression/composite/tests.rs) | Shared-DAG index comparison counts (16 doublings match two leaves) and missing-index detection at zero scale. |
| [Local products](../../tests/tests/local_operator_collection.rs) | Even powers of spin-1/2 `Sx + Sz` through 32 (`<= 3N - 2` primitive products) and per-adjoint-orientation shared-operand tracking. |
| [Composite contraction range](../../tests/tests/scaled_contractions.rs) | Outer vs. per-site scales at 74/75 factors (`f32`) and 537/538 (`f64`), plus unit Gram/residual checks with `lie`. |
| [State collection and sums](../../crates/syntaqs-core/src/evaluate/tests/stopping.rs) | Per-action collection, memoization, nonreflexive `PartialEq`, coefficient comparison counts, and [core_state_collection.rs](../../tests/tests/core_state_collection.rs) (128 rotations, 6-site Heisenberg). |
| [Zero stopping and common blocks](../../crates/syntaqs-core/src/evaluate/tests/stopping.rs) | Exact-zero stopping in actions and contractions, skipped coefficient operations, 20,000-level iterative contraction, and [core_collect_terms.rs](../../tests/tests/core_collect_terms.rs) graded common-block signs. |
| Structural local grouping | `syntaqs-core` `expression::group::tests` (minimal bounds, sharing, idempotence, deep iterative grouping) and local-grouping matrix checks in [core_tensor_products.rs](../../tests/tests/core_tensor_products.rs). |
| Operator basis generation | `syntaqs-core` `basis::expansion::operator::tests` (once-per-query identity expansion, working-key reuse, payload sharing without cloning, 20,000-axis iterative traversal). |
| Space lookup and flattening | `syntaqs-core` `space::tests` (interleaved-index lookup, `flatten()` / `tensor_flatten()` order, kind, and error-precedence preservation). |
| [Normalized expectations](../../crates/syntaqs-normalize/tests/expectation.rs) | `N + 1` primitive calls for `N` delayed identity actions plus one queried action, local zero-norm shortcut, and composite error precedence. |
| [Empty subtrees](../../crates/syntaqs-core/tests/basis_capabilities.rs) | Depth-64 shared units preserving the unit basis without primitive dimension queries. |
| [Export](../../crates/syntaqs-export/tests/contracts.rs) | Axis/byte-size preflight rejection before basis expansion and [storage metadata](../../crates/syntaqs-export/tests/exports.rs) after CSC extraction. |
| [End-to-end evaluation pipeline](../../tests/tests/core_evaluation_pipeline.rs) | Combined local grouping, hopping actions, HS contractions, and operator coordinates/expansion against independent 3-site ordinary/graded matrices at `f32`/`f64`, complementing the component-specific tests above. |

## 3. CI and verification limits

The [CI workflow](../../.github/workflows/ci.yml) runs on pushes to `main`, pull requests, and manual dispatch on 64-bit Linux. Rust 1.85.0 and stable each test the workspace with default, all, and no default features, including doctests and `compile_fail` cases. For each toolchain, the default-configuration job also runs the Lie-only example, shared Lie integration tests, downstream linkage fixture (`tests/fixtures/lie-blas`), and `cargo tree` provider-selection checks (verifying that `blas-src` provider features are selected by the application rather than `syntaqs-lie` or `ndarray-linalg`). Stable additionally runs backend-specific export/shared tests, `cargo fmt`, `cargo clippy`, and `cargo doc` with warnings denied.

Family analysis inherits the expression-contraction cancellation limits documented
in [Lie contracts](lie.md#3-projection-and-numerical-scales). Some cyclic
non-orthonormal inputs need explicit residual overrides; no validation stage
silently relaxes them.

Host test success does not establish:

- Dedicated-target `no_std` builds for `syntaqs-core`, `syntaqs-geometry`,
  `syntaqs-spin-half`, and `syntaqs-fermion` (shared `Arc` also requires
  pointer-width atomic operations on the target).
- Cross-platform bitwise seed reproducibility or equivalence with the
  [pinned Julia reference](../decisions/lie-analysis.md#context).
- A passing run on GitHub-hosted runners from the workflow file alone.
- General speed or memory bounds across arbitrary workloads, toolchains, or
  targets.

Further verification and optimization topics are tracked in
[future work](../future-work.md#3-outstanding-verification-and-performance) and
[residual accuracy](../future-work/evaluation-improvements.md#1-lie-residual-accuracy).
The [core evaluation performance decision](../decisions/core-evaluation-performance.md)
preserves reference workloads, measurement methodology, comparative results,
and Git provenance for accepted evaluation optimizations; those dated
observations are not CI thresholds.
