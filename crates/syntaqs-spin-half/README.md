# syntaqs-spin-half

Construct spin-1/2 states, physical spin operators, and XYZ or Heisenberg chain models
using the shared expressions and evaluator in [syntaqs-core](../syntaqs-core/README.md).
`SpinHalf<C>` selects the coefficient type once for the system.

Install `syntaqs-core` and `syntaqs-spin-half` with the [same version tag](../../docs/installation.md)
and use that tag's documentation. The API paths below describe the current
checkout. This crate uses `no_std + alloc`; local numeric capabilities are
requested per operation, and primitives carry no fixed coefficient precision.

## Applying a local operator

The physical spin component `Sx` maps spin up to half of spin down. The local
expression evaluates this action directly.

```rust
use num_complex::Complex;
use syntaqs_spin_half::{SpinHalf, operator::SpinHalfOperator as Op, state::SpinHalfState as Ket};

type Spin = SpinHalf<Complex<f64>>;

fn main() {
    let up = Spin::state(Ket::Up);
    let down = up.act(&Spin::operator(Op::Sx)).evaluate();
    assert_eq!(
        down.inner_product(&Spin::state(Ket::Down)),
        Complex::new(0.5, 0.0)
    );
}
```

For multiple factors, follow the [two-spin Quick start](../../README.md#quick-start).
The [Heisenberg example](../../examples/src/bin/heisenberg.rs) adds chain geometry,
normalization, and numerical export.

## Physical conventions and available APIs

With `hbar = 1`, `Sx`, `Sy`, and `Sz` are half the Pauli matrices and satisfy
`Sx² + Sy² + Sz² = 3I/4`. The ladder operators are `Sp = Sx + i Sy` and
`Sm = Sx - i Sy`. The Heisenberg model is `H = -J Σ S_i · S_j`, with positive
`J` ferromagnetic.

| Module | Provides |
| --- | --- |
| `state` | `SpinHalfState::{Up, Down}` |
| `operator` | `SpinHalfOperator::{I, Sx, Sy, Sz, Sp, Sm}` and local rules |
| `basis` | State `SzBasis` in `Up`/`Down` order; operator `CartesianBasis` and `LadderBasis` |
| `models` | `SpinHalfModels` for XYZ/Heisenberg and model errors |

The Cartesian operator basis is orthogonal under `Tr(A†B)/2`, with squared
norm `1` for identity and `1/4` for each spin component. All primitives are
even, with parity operator `I`.

## Integration and references

The caller supplies site spaces and indices. Model helpers use
[syntaqs-geometry](../syntaqs-geometry/README.md), and product states use
[syntaqs-core](../syntaqs-core/README.md) expression building blocks.

See the [API overview](src/lib.rs), [local conventions](../../docs/design/local-structure.md#6-spin-12-conventions),
and [chain-model contracts](../../docs/design/models.md#2-spinhalf-model-construction).
