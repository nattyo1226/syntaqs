# syntaqs workspace tests

`syntaqs-tests` supplies shared test algebras, independent numerical references,
and public-API integration tests. Test an individual library for its own
contracts, or this package for workflows that cross library boundaries. The
package is unpublished; production crates do not depend on it.

For a released version, use the tests and documentation from the
[same tag](../docs/installation.md).

## Run the shared tests

This package has no default features. Run from the repository root:

```sh
cargo test -p syntaqs-tests
cargo test -p syntaqs-tests --no-default-features --features ndarray
cargo test -p syntaqs-tests --no-default-features --features sprs
cargo test -p syntaqs-tests --all-features
```

The default command covers `syntaqs-core`, `syntaqs-normalize`, and `Vec`
export. Testing `ndarray` and `sprs` separately avoids workspace feature
unification.

The optional `lie` feature adds `syntaqs-lie` and the internal
[blas-provider](../support/blas-provider/README.md) package; default and
backend-only configurations do not select that provider. With system OpenBLAS
(including LAPACK) and `pkg-config` installed, run the shared Lie targets
independently:

```sh
cargo test -p syntaqs-tests --no-default-features --features lie --test lie_analysis
cargo test -p syntaqs-tests --no-default-features --features lie --test lie_decomposition
```

For full workspace commands, toolchain selection, and CI coverage, see
[verification](../docs/design/verification.md#2-common-checks).

## Fixtures and coverage

- `src/three_level.rs` defines a three-state algebra and non-orthonormal bases.
- `src/graded.rs` defines a two-state algebra with parity for independent sign checks.
- Tests under `tests/` exercise these fixtures across `syntaqs-core`,
  `syntaqs-normalize`, `syntaqs-export`, and `syntaqs-lie`. Filename prefixes
  identify the primary component under test.

Reference calculations use independent matrices and Fock-space rules rather
than production evaluation or export. Lie workflows cover `f32`/`f64`,
operator-only adapters, large spectators, and `su(3)`/mixed decomposition;
their detailed targets are maintained in the
[Lie design](../docs/design/lie.md#8-verification).

Crate-specific fixtures and internal tests stay in their library crate. Shared
fixtures belong here so integration tests can import them through an ordinary
library without reaching into another crate's `tests/` directory.
