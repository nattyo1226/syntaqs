# Model construction on chains

Updated: 2026-12-12

## 1. Scope and responsibilities

Model helpers turn a Chain and caller-owned site spaces into shared core
operator expressions. Geometry selects the edges or placements; the concrete
algebra's models module assigns operators, coefficients, and physical couplings.
The resulting Hamiltonian uses the same evaluator as a manually constructed one.

Callers issue indices. Construction validates length, duplicates, and model-specific site shape while delaying local evaluation and matrices. See [geometry](geometry.md) for connections and [local algebras](local-structure.md) for primitive normalization.

## 2. SpinHalf model construction

Public entry points are associated functions on `syntaqs_spin_half::models::SpinHalfModels<SpinHalf<C>>`. Below, `type Models = SpinHalfModels<Spin>`. Errors are exposed as `models::ModelError`.

| Call | Successful result |
| --- | --- |
| `Models::xyz(&chain, &factors, jx, jy, jz)` | `OperatorOf<Spin, I>` |
| `Models::heisenberg(&chain, &factors, coupling)` | `OperatorOf<Spin, I>` |

All return `Result` and validate sequence length and leaf uniqueness even
without edges. Length mismatches are
`ModelError::Mapping(MappingError::SiteCountMismatch { expected, actual })`.
Duplicate indices are `ModelError::Space(SpaceError::DuplicateIndex)`.
Placement and binding errors use `ModelError::Expression`. The original errors
remain available as sources. Indices require `Ord`.

With `L_i` denoting the leaf set of site `i`, XYZ constructs:

```math
H_{\mathrm{XYZ}}
=-\sum_{\langle i,j\rangle}\sum_{a\in L_i,\,b\in L_j}
\left(J_x S_a^x S_b^x + J_y S_a^y S_b^y + J_z S_a^z S_b^z\right),
```

using the validated mapper's `nearest_neighbor_leaf_pairs()` for all pairs between adjacent sites, with no within-site terms and no implicit positional zip. Heisenberg sets `J_x = J_y = J_z = J`; positive `J` is ferromagnetic.

XYZ and Heisenberg bind to the tensor of input site handles in sequence order, sharing local grouping and retaining sites absent from interactions. They do not preserve an independently existing ambient root, upper grouping, or different factor order.

Zero sites return a zero Hamiltonian bound to the unit space. All-empty sites behave similarly, retaining empty-site grouping in the Hamiltonian's space.

Bounds belong to each function: `xyz` requires `C: Clone + From<R> + Neg<Output = C>`, and `heisenberg` additionally requires `R: Clone`. Model-specific methods are not added to `QuantumSystem`.

### 2.1. Verification

Verification covers all cross-site leaf pairs, per-site orientation, empty-site
parity and gaps, empty/zero sites, duplicates and count mismatches, non-`Clone`
indices, deep grouping, and minimal coefficients. Tests live in
[systems.rs](../../crates/syntaqs-spin-half/tests/systems.rs) and
[chain.rs](../../examples/tests/chain.rs).

For real coupling `J`, an open Neel chain of length `L >= 1` has Heisenberg
expectation `J(L - 1)/4` (zero for zero sites). Tests compare independent
half-Pauli matrices, algebraic evaluation, and dense/sparse output at both
precisions.

## 3. Fermionic Hubbard models

Standard and symmetric Hubbard models differ in their interactions, with APIs and placement inputs following the spin-1/2 pattern.

### 3.1. Hamiltonian conventions

Use uniform real t/U, nearest-neighbor chain edges, and spin-conserving hopping. Neither model includes a chemical-potential term.

```math
K(t)=-t\sum_{\langle i,j\rangle,\sigma}
  \left(f_{i\sigma}^\dagger f_{j\sigma}
       +f_{j\sigma}^\dagger f_{i\sigma}\right),\qquad
N=\sum_{i,\sigma}n_{i\sigma},
```

```math
H_{\mathrm{Hubbard}}(t,U)
 =K(t)+U\sum_i n_{i\uparrow}n_{i\downarrow},
```

```math
H_{\mathrm{symmetric}}(t,U)
 =K(t)+U\sum_i\left(n_{i\uparrow}-\frac I2\right)
                  \left(n_{i\downarrow}-\frac I2\right).
```

The standard form follows [ALPS Hubbard conventions](https://alps.comp-phys.org/documentation/models/hubbard/); the symmetric form follows the hopping/interaction signs in [TRIQS/TPRF](https://triqs.github.io/tprf/3.1.x/user_guide/Linearized%20Eliashberg%20equation%20on%20the%20attractive%20Hubbard%20model.html). There is no chemical-potential argument.

The symmetric form preserves hopping and retains the interaction's constant shift. For L sites:

```math
H_{\mathrm{symmetric}}(t,U)
 =H_{\mathrm{Hubbard}}(t,U)
   -\frac U2 N+\frac{UL}{4}I.
```

Since `n - I/2 = -Mz/2`, the symmetric local interaction is also `(U/4) Mz↑ Mz↓`.

### 3.2. Public construction and placement

Call the associated functions on `models::FermionModels<Fermion<C>>`:

```rust,ignore
FermionModels::<Fermion<C>>::hubbard(&chain, &sites, t, u)
FermionModels::<Fermion<C>>::symmetric_hubbard(&chain, &sites, t, u)
// Both return Result<OperatorOf<Fermion<C>, I>, ModelError>.
```

- Each `sites: &[HilbertSpace<I>]` entry is one physical site with exactly two graded leaves in `(up, down)` order. Callers issue indices; constructors do not reissue them.
- Construction builds the full graded space in site order and up/down order, sharing input site handles, and binds the result to it.
- Hopping connects only equal spins on adjacent sites, unlike spin-1/2's all-leaf Cartesian pairs. Each direction is added once per edge; core's grading supplies signs.
- Boundary rules follow `Chain`: no edges for zero or one site and one edge for two periodic sites, without duplicate hopping.
- Construction validates site count, two-leaf graded shape, and all mode duplicates even for zero couplings. Invalid sites produce `ModelError::InvalidSite { site }`; `Mapping`, `Space`, and `Expression` retain underlying errors.
- Zero sites give zero bound to the graded unit; one site retains interaction without hopping.
- Standard Hubbard requires `C: Clone + From<R> + Neg<Output = C>`; symmetric Hubbard additionally requires `One`, `Add`, and `Div`. Both `t` and `U` use one real type `R`. Symmetric construction forms `1/4` in `C` for `(U/4) Mz↑ Mz↓` without `ImaginaryUnit`, local `Product`/`Act`, or `Float`. Parameters must represent real values and fractions under mathematical division.

See [fermion rules](local-structure.md#8-fermion-local-algebra) for operators, Majorana normalization, bases, and spinful phase. [models.rs](../../crates/syntaqs-fermion/src/models.rs) constructs the quarter-scaled `Mz` product.

### 3.3. Verification

[Model tests](../../crates/syntaqs-fermion/tests/models.rs) use independent Fock-space references and cover:

- Two-mode CAR, annihilation signs from double occupation, and global mode order.
- One-site diagonals in display order `[empty, up, down, double]`: standard `[0, 0, 0, U]` and symmetric `[U/4, -U/4, -U/4, U/4]`, with explicit enumeration-order mapping.
- Two-site (four-mode, 16-state) matrices against independent Fock-space signs, Hermiticity for real parameters, total and per-spin number conservation, `t = 0`/`U = 0` limits, hopping multiplicity, and the shift `-(U/2)N + (UL/4)I` including the quarter-scaled `Mz` form.
- Zero-, one-, two-, and larger open/periodic chains, wrong site/mode counts, ordinary sites, duplicate indices, and non-`Clone` indices.
- `Complex<f32>`/`Complex<f64>`, `Vec`/`ndarray`/`sprs` in the same basis order, and minimal construction bounds without evaluation capabilities.

## 4. SpinOne model construction

`syntaqs_spin_one::models::SpinOneModels<SpinOne<C>>` provides XYZ, Heisenberg, and BLBQ associated functions. [Local spin-1 conventions](local-structure.md#9-spin-one-local-algebra) define primitives and bases; implementation is in [models.rs](../../crates/syntaqs-spin-one/src/models.rs).

### 4.1. Hamiltonian conventions

With `ℏ = 1` and one spin per site (generalized to all cross-site leaf pairs in [section 4.2](#42-public-construction-and-spaces)), each nearest-neighbor edge is counted once and each `S` is a physical spin operator:

```math
H_{\mathrm{XYZ}}=-\sum_{\langle ij\rangle}
\left(J_xS_i^xS_j^x+J_yS_i^yS_j^y+J_zS_i^zS_j^z\right),
```

```math
H_{\mathrm{Heisenberg}}=-J\sum_{\langle ij\rangle}\mathbf S_i\cdot\mathbf S_j,
```

```math
H_{\mathrm{BLBQ}}=-\sum_{\langle ij\rangle}
\left[J\,\mathbf S_i\cdot\mathbf S_j
+K\,(\mathbf S_i\cdot\mathbf S_j)^2\right].
```

Signs follow SpinHalf: positive bilinear J is ferromagnetic and negative J antiferromagnetic. heisenberg(j) equals xyz(j,j,j); blbq(j,0) equals heisenberg(j). There is no single-ion anisotropy, magnetic field, or additional constant shift; retain the stated energy origin.

BLBQ accepts independent bilinear J and biquadratic K. The angular convention `H=sum[cos(theta) A_ij+sin(theta) A_ij²]` with `A_ij=S_i·S_j` corresponds to `blbq(-cos(theta),-sin(theta))`. There is no angle-specific entry point. Callers supply real-valued couplings for Hermitian Hamiltonians, without a type-level or runtime reality check.

### 4.2. Public construction and spaces

| Entry point | Successful result |
| --- | --- |
| `SpinOneModels::<SpinOne<C>>::xyz(&chain, &sites, jx, jy, jz)` | `OperatorOf<SpinOne<C>,I>` |
| `SpinOneModels::<SpinOne<C>>::heisenberg(&chain, &sites, j)` | `OperatorOf<SpinOne<C>,I>` |
| `SpinOneModels::<SpinOne<C>>::blbq(&chain, &sites, j, k)` | `OperatorOf<SpinOne<C>,I>` |

All take &Chain and site spaces and return `Result<_,syntaqs_spin_one::models::ModelError>`. Site, pairing, and binding contracts follow SpinHalf XYZ/Heisenberg:

- One input space is one site; couple every leaf pair across adjacent sites. BLBQ squares each pair's `A_ab=S_a·S_b` separately, without within-site terms or cross terms between different leaf pairs.
- Check count and global index uniqueness independently of edges/couplings, using `I: Ord`.
- Bind to site handles tensored in input order, retaining local grouping, leaves, and spectators; do not reconstruct another ambient space's upper grouping/order.
- Empty sites retain positions without reconnecting neighbors. Zero sites give zero on the unit; one/all-empty sites give zero bound to input space structure.
- Follow [Chain boundaries](geometry.md): no edges for zero/one site, one for two sites with either boundary.

Errors are Mapping(MappingError), Space(SpaceError), and Expression(ExpressionError), preserving sources. Count mismatch uses SiteCountMismatch and duplicate indices DuplicateIndex. Errors are exposed as `models::ModelError`.

### 4.3. Delayed construction and coefficient capabilities

XYZ composes placed Cartesian products/sums; Heisenberg is its isotropic case. BLBQ builds `A_ab=Sx_a Sx_b+Sy_a Sy_b+Sz_a Sz_b` once per pair and shares it in `(&A_ab * &A_ab)`. The coefficients of `A_ab` and `A_ab²` are `−J` and `−K`.

For Cartesian coordinates, let `Y_ab` sum `Q_a Q_b` over the five
[Cartesian quadrupoles](local-structure.md#92-bases-and-expansion).
Then `A_ab² = 4I/3 − A_ab/2 + Y_ab/2`, so the pair contributes
`−4K I/3 + (K/2 − J) A_ab − K Y_ab/2`. The identity term comes from
expanding the square and must be retained to reproduce the model energies.

| Function | Construction bounds |
| --- | --- |
| `xyz<I: Ord,R>` | `C: Clone + From<R> + Neg<Output=C>` |
| `heisenberg<I: Ord,R: Clone>` | `C: Clone + From<R> + Neg<Output=C>` |
| `blbq<I: Ord,R>` | `C: Clone + From<R> + Neg<Output=C>` |

Construction converts, negates, and clones coefficients without evaluating local products. Evaluation/trace/export retain their own core/primitive bounds. QuantumSystem gets no model-specific methods.

### 4.4. Verification and tests

[models.rs](../../crates/syntaqs-spin-one/tests/models.rs) builds references from directly written 3×3 spin matrices without using model construction or `Chain` enumeration, covering:

- Entrywise matrix agreement, Hermiticity, and trace at both precisions for zero to three sites and both boundaries, including anisotropy, positive/negative `J`/`K`, zero couplings, pure biquadratic terms, and isotropic/bilinear limits.
- Total spin 0, 1, and 2 bilinear eigenvalues `-2`, `-1`, `1` and BLBQ energies `2J - 4K`, `J - K`, and `-J - K` via independent states and action residuals.
- All cross-site leaf pairs and pairwise squares at multi-leaf sites, empty/zero/one sites, unique two-site periodic edges, nonconsecutive index order, shared grouping, and spectators.
- Rejection of count mismatches and duplicates even without edges or nonzero couplings, error sources, minimal coefficient capabilities, non-`Clone` couplings for XYZ and BLBQ, and non-`Clone` indices.

## 5. End-to-end examples

See [heisenberg.rs](../../examples/src/bin/heisenberg.rs),
[hubbard.rs](../../examples/src/bin/hubbard.rs), and
[spin_one.rs](../../examples/src/bin/spin_one.rs) for runnable workflows.
For spin-1, the state `|+, ->` has expectation `1` for isotropic XYZ/Heisenberg
at `J = 1` and `0.5` for BLBQ at `J = 1`, `K = 0.25`. See
[verification](verification.md) for shared test commands and limits.
