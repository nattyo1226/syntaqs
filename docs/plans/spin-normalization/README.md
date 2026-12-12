# Physical spin normalization

The spin-1/2 and spin-1 primitives `Sx`, `Sy`, and `Sz` will represent angular
momentum in units of ℏ. Their Casimir will be `s(s + 1) I`, giving `3I/4` and
`2I`, respectively. Adopt this meaning in the existing primitive types and
bases so local products, state actions, and model constructors use the same
operators. Model arguments will continue to denote physical couplings. Code
that uses primitives or operator coordinates directly will need to account for
the new normalization.

## Local operators and bases

At `66999f5`, the Cartesian Casimir is `3I` in both crates. Spin-half uses
Pauli matrices and spin-one scales physical dipoles by `sqrt(3/2)`. With the
proposed normalization, both spins satisfy the cyclic commutators
`[Sx, Sy] = i Sz` and use `S± = Sx ± i Sy`. The ladder form of the same Casimir
is `Sz² + (Sp Sm + Sm Sp)/2`. The state basis consists of `Sz` eigenstates with
eigenvalues `±1/2` for spin-half and `1, 0, −1` for spin-one.
[Current local conventions](../../design/local-structure.md).

The Casimir fixes the dipole scale. For the spin-one quadrupoles, this plan
proposes the convention in which all eight traceless Cartesian elements have
ordinary squared Hilbert–Schmidt norm 2. Define the quadrupoles from the new
spin components as follows.

| Primitive | Proposed definition |
| --- | --- |
| `Dxy`, `Q0` | `Sx² − Sy²`, `(3 Sz² − 2I)/sqrt(3)` |
| `Qxy`, `Qyz`, `Qzx` | `{Sx,Sy}`, `{Sy,Sz}`, `{Sz,Sx}`, with `{A,B} = AB + BA` |
| `Q1p`, `Q1m` | `Qzx ± i Qyz = {Sz,S±}` |
| `Q2p`, `Q2m` | `Dxy ± i Qxy = S±²` |

Let `r` be the multiplier taking a current primitive matrix to its proposed
matrix, `B_new = r B_old`. Each target basis is orthogonal in the
dimension-normalized Hilbert–Schmidt inner product.

| Primitive group | `r` | Squared norm `Tr(B†B)/d`, current → proposed |
| --- | --- | --- |
| Identity in either crate | `1` | `1 → 1` |
| Spin-half `Sx`, `Sy`, `Sz` | `1/2` | `1 → 1/4` |
| Spin-half `Sp`, `Sm` | `1` | `1/2 → 1/2` |
| Spin-one `Sx`, `Sy`, `Sz`, and Cartesian quadrupoles | `sqrt(2/3)` | `1 → 2/3` |
| Spin-one `Sp`, `Sm`, `Q1p`, `Q1m`, `Q2p`, `Q2m` | `sqrt(2/3)` | `2 → 4/3` |

### Local implementation

- **Product and action.** Update the direct rules using `r(input)` for an
  action and `r(left) r(right) / r(output)` for each product coefficient. Fold
  these factors into the rule coefficients. Preserve basis-member outputs,
  output order, and the empty representation of analytical zeros. Check
  grouped match arms in spin-half, where dipoles and ladder operators have
  different scales. Representative target products are `Sx² = I/4` and
  `Sp Sm = I/2 + Sz` for spin-half, and `Sz² = 2I/3 + Q0/sqrt(3)` and
  `Sp² = Q2p` for spin-one. The spin-one raising amplitude between adjacent
  states becomes `sqrt(2)`. [Spin-half rules](../../../crates/syntaqs-spin-half/src/operator.rs)
  and [actions](../../../crates/syntaqs-spin-half/src/state.rs),
  [spin-one rules](../../../crates/syntaqs-spin-one/src/operator.rs)
  and [actions](../../../crates/syntaqs-spin-one/src/state.rs).
- **Basis expansion.** Preserve enumeration and indices. Move the factors
  of `1/2` in spin-half to the `LadderBasis` expansion of `Sx` and `Sy`.
  The expansion of `Sp` and `Sm` in `CartesianBasis` uses `Sx ± i Sy`.
  Spin-one's conversion coefficients carry over because each Cartesian
  pair and its ladder combinations use the same multiplier.
  [Spin-half basis](../../../crates/syntaqs-spin-half/src/basis.rs),
  [spin-one basis](../../../crates/syntaqs-spin-one/src/basis.rs).
- **Scalar capabilities.** Spin-half `Act` and the `LadderBasis` expansion
  need exact halves, so their current `One + Neg + ImaginaryUnit` bound gains
  `Add` and `Div` when using the existing `half` helper. This affects all
  actions selected through that impl, including calls on identity and ladder
  variants. The Cartesian expansion can drop `Add` and `Div`. Keep the
  spin-half rules usable with exact rationals and document that division
  must preserve fractions. Keep spin-one evaluation on `Complex<R>` with
  `R: Float`. Use the existing minimal-scalar fixtures to check
  operation-specific bounds.
  [Spin-half tests](../../../crates/syntaqs-spin-half/tests/minimal_scalar.rs),
  [spin-one tests](../../../crates/syntaqs-spin-one/tests/minimal_scalar.rs).

## Chain model coefficients

For each interacting factor pair `a,b`, write `X = S_a · S_b` using the
primitives of the corresponding version. Remove the conversion factors from
both model constructors when the primitives become physical spins.

| Constructor | Current term coefficient | Proposed term coefficient |
| --- | --- | --- |
| Spin-half `xyz`, or `heisenberg` with `Jα = J` | `−Jα/4` on `Sα_a Sα_b` | `−Jα` |
| Spin-one `xyz`, or `heisenberg` with `Jα = J` | `−2 Jα/3` on `Sα_a Sα_b` | `−Jα` |
| Spin-one `blbq` | `−2J/3` on `X`, `−4K/9` on `X²` | `−J` on `X`, `−K` on `X²` |

Preserve the physical matrices, the sign convention, and the energy origin.
Keep the delayed square per factor pair and the existing nearest-neighbor
enumeration, space binding, and error validation. Simplify the constructor
bounds after removing coefficient multiplication and division, and verify
construction with scalar fixtures that implement conversion, cloning, and
negation. Evaluation uses the local algebra's capabilities separately.
[Spin-half models](../../../crates/syntaqs-spin-half/src/models.rs),
[spin-one models](../../../crates/syntaqs-spin-one/src/models.rs),
[placement contract](../../design/models.md).

For a coefficient-level check of BLBQ, let `Y` be the sum of the five matching
Cartesian quadrupole products on the pair, in the proposed trace-2 convention.
Then `X² = 4I/3 − X/2 + Y/2`. The Cartesian expansion of the pair term is
`−4K I/3 + (K/2 − J) X − K Y/2`. Check the identity coordinate as well as the
bilinear and quadrupolar coordinates.

## Consumer impact and migration

For the same operator, a coefficient `a_old` of a local basis element becomes
`a_old / r`. A coefficient of a product becomes `a_old / product(r)` using
the multiplier for each factor in the term. Apply this rule to stored
operator coordinates as well as handwritten expressions. For example, a
spin-half Pauli word with support size `k` uses `2^k` times the corresponding
product of new spin components, including multiplier 1 for the empty word.
Physical model callers pass their original arguments. A raw primitive keeps
its name but changes its numerical value wherever `r ≠ 1`, so this migration
is observable even in source that still compiles.

- **Core coordinates and geometry.** Use the generic expansion and placement
  paths. Check round trips in both operator bases and preservation of
  indices, parity, identity spectators, and site grouping. A Hilbert–Schmidt
  projection onto an orthogonal element gives the operator coordinate after
  division by that element's squared norm. Check the new diagonal Gram
  weights directly. [Basis API](../../design/basis.md).
- **State normalization and export.** Preserve the state inner product and
  the `Tr(A†B)/D` metric. Raw primitive actions and their exported matrices
  pick up `r`. An expression migrated to describe the same operator gives
  the same action matrix. Update the independent raw-spin export fixtures
  and check dense and sparse backends. Check normalized expectations against
  the same physical model. [State norms](../../../crates/syntaqs-normalize/src/norm.rs),
  [matrix export](../../../crates/syntaqs-export/src/matrix/export.rs),
  [export fixtures](../../../crates/syntaqs-export/tests/common/mod.rs).
- **Lie analysis.** Gram matrices and retained coordinates refer to the
  supplied family. For the raw spin-half triple, `G` changes from `I₃` to
  `I₃/4`, cyclic structure constants for `−i[A,B]` change from 2 to 1, and
  the Killing matrix changes from `−8I₃` to `−2I₃`. Use explicit `2S` inputs
  in Pauli reference fixtures and cover the raw-spin values separately.
  Mixed families such as `[I,Sx,Sy,Sz]` use their actual Gram weights.
  Different element scalings can change conditioning and the reported
  numerical rank near the cutoff. [Representation tests](../../../crates/syntaqs-lie/tests/representations.rs),
  [Lie workflows](../../../tests/tests/lie_analysis.rs),
  [Lie example](../../../examples/src/bin/lie_algebra.rs).
- **Fermion regression.** The fermion algebra uses `Mx² = My² = I` and
  the parity operator `Mz = I − 2n` for graded products. Verify the CAR,
  graded signs, and the symmetric Hubbard coefficient `U/4` as part of the
  workspace regression. [Fermion primitives](../../../crates/syntaqs-fermion/src/operator.rs),
  [Hubbard tests](../../../crates/syntaqs-fermion/tests/models.rs).
- **Pauli products and repeated actions.** Scale each occupied factor in
  the Pauli string and geometry fixtures. Keep the 37-string independent
  reference and the identity word. In the repeated-rotation test use
  `cos(t) I − 2i sin(t) Sy` for the same angle convention, and remove the
  old `1/4` factor from its handwritten physical Heisenberg operator.
  [Pauli strings](../../../examples/src/bin/pauli_strings.rs),
  [geometry tests](../../../examples/tests/geometry_relations.rs),
  [repeated actions](../../../tests/tests/core_state_collection.rs).
- **Handwritten examples.** In `two_spins` remove the `1/4` exchange
  conversion and retain the singlet and triplet energies. With the proposed
  quadrupoles, `spin_one` uses `0.4`, `0.2`, and `0.3` directly for `Sz²`,
  `Dxy`, and `Sx`, and the `Sp²` coordinate at `Q2p` becomes 1. In
  `expression_formatting` migrate the former `−0.2` Pauli-X field to
  `−0.4 Sx` to preserve the example Hamiltonian. The root README's raw
  two-spin `Sz Sz` expectation becomes `−1/4`.
  [Two spins](../../../examples/src/bin/two_spins.rs),
  [spin-one example](../../../examples/src/bin/spin_one.rs),
  [formatting example](../../../examples/src/bin/expression_formatting.rs),
  [root README](../../../README.md).

During implementation, update crate rustdoc and READMEs along with the
permanent sections that specify the affected behavior. The local algebra owns
the primitive normalization, the model design owns coupling conventions, and
the basis, geometry, and Lie documents contain examples that depend on those
conventions. Record the coefficient migration for downstream consumers.
[Requirements](../../requirements.md), [local algebra](../../design/local-structure.md),
[model design](../../design/models.md), [basis design](../../design/basis.md),
[primitive expressions](../../design/primitive-expression.md),
[geometry design](../../design/geometry.md), [Lie verification](../../design/lie.md#8-verification).

## Stages and completion criteria

- [x] Trace the current normalization through local rules, model helpers,
  shared consumers, examples, and numeric reference fixtures.
- [x] Establish the pre-refactor baseline.
  `cargo test --locked --offline --quiet --workspace --all-features` passed
  on `66999f5`.
- [x] Check the proposed Casimirs, commutators, ladder identities, Gram
  matrices, and BLBQ expansion by direct matrix calculation.
- [x] Implement each spin crate's normalization and model change together.
  Both crate suites, doctests, and Clippy checks passed. The tests check
  cyclic commutators, ladder relations, and Casimir in both bases, along with
  local products, actions, Gram matrices, and round-trip expansions against
  independent physical matrices at `f32` and `f64`. The capability tests
  cover exact fractional spin-half actions and construction with conversion,
  negation, and cloning of coefficients. The BLBQ coordinate test checks the
  constant term and both exchange coefficients.
- [x] Migrate consumers and compare models against the existing independent
  physical matrices. Exercise open and periodic boundaries, multi-factor
  sites, empty spaces, and zero couplings. Confirm `heisenberg(J)` equals
  `xyz(J,J,J)` and `blbq(J,0)` equals `heisenberg(J)`. Check the open
  spin-half Néel expectation `J(L−1)/4` for `L ≥ 1` and the two-spin BLBQ
  energies `2J−4K`, `J−K`, and `−J−K` for total spin 0, 1, and 2.
  The all-feature workspace tests and doctests passed, including the 12
  targets that failed after changing the spin primitives. Pauli-string and
  geometry tests passed with example default features disabled. The
  `pauli_strings`, `two_spins`, `spin_one`, `lie_algebra`, and
  `expression_formatting` binaries ran successfully with all features.
  [Spin-half model references](../../../examples/tests/chain.rs),
  [spin-one model references](../../../crates/syntaqs-spin-one/tests/models.rs).
- [ ] Update the permanent documentation and migration examples. Run the
  workspace checks in the verification guide, with independent Lie and
  export feature coverage. Run the `two_spins`, `spin_one`, and `lie_algebra`
  binaries to exercise their runtime assertions and outputs.
  [Verification commands](../../design/verification.md#2-common-checks).
