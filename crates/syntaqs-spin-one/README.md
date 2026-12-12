# syntaqs-spin-one

Construct spin-1 states, dipole and quadrupole operators, and XYZ, Heisenberg,
or bilinear-biquadratic (BLBQ) chain models. `SpinOne<C>` selects primitives and
coefficients for the shared core expression machinery.

Use the [tagged installation guide](../../docs/installation.md) and the chosen
tag's documentation; the example below describes the current checkout. Shared
expressions and evaluation use [syntaqs-core](../syntaqs-core/README.md), while
model helpers use [syntaqs-geometry](../syntaqs-geometry/README.md).

## Working with the zero-magnetic-quantum-number state

`SpinOneState::Zero` is a normalized physical state. Applying the raising
operator gives a state with squared norm 2.

```rust
use num_complex::Complex;
use syntaqs_spin_one::{SpinOne, operator::SpinOneOperator as Op, state::SpinOneState as Ket};

type Spin = SpinOne<Complex<f64>>;

fn main() {
    let zero = Spin::state(Ket::Zero);
    assert_eq!(zero.norm_squared(), 1.0);
    let raised = zero.act(&Spin::operator(Op::Sp)).evaluate();
    assert!((raised.norm_squared() - 2.0).abs() < 1e-12);
}
```

The zero vector is an empty expression sum, distinct from this state. The
[spin-one example](../../examples/src/bin/spin_one.rs) covers quadrupoles,
basis changes, two-site models, and export.

## Normalization and models

In state order `Plus`/`Zero`/`Minus`, `Sz` has eigenvalues `1, 0, -1` with
`hbar = 1`. The Cartesian spins satisfy `Sx² + Sy² + Sz² = 2I`. The spin and
quadrupole components have squared norm `2/3` under `Tr(A†B)/3`. Fifteen
operator primitives span the nine-dimensional operator space.

| Module | Provides |
| --- | --- |
| `state` | `SpinOneState::{Plus, Zero, Minus}` |
| `operator` | Dipole, ladder, and quadrupole primitives and local rules |
| `basis` | State `SzBasis`; operator `CartesianBasis` and `LadderBasis` |
| `models` | `SpinOneModels` for XYZ, Heisenberg, and BLBQ chains |

The prelude provides the system alias, primitives, and model helper. BLBQ sums
`-J (S_a · S_b) - K (S_a · S_b)²` over coupled leaf pairs. Positive bilinear
coupling `J` is ferromagnetic, and the biquadratic term retains its constant
shift.

## Integration and references

`syntaqs-spin-one` uses `std`. Local products and actions require `Complex<R>`
with `R: num_traits::Float`; other capabilities have their own bounds. Model
construction is delayed and does not require local evaluation.

See the [API overview](src/lib.rs), [local algebra](../../docs/design/local-structure.md#9-spin-one-local-algebra),
and [model contracts](../../docs/design/models.md#4-spinone-model-construction).
