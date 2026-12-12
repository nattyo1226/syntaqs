# Proposed map representation matrices and coefficients

Updated: 2026-12-12

This proposal would retain a map's basis coefficients for reuse with later
coordinate inputs, where input/output bases, argument order, and per-input
conjugation determine their meaning. The feature is unimplemented; timing,
APIs, and internal design are undecided. Current
[coordinates](../design/basis.md) and [action-matrix export](../design/export.md)
exist independently of this general mechanism.

## 1. Scope and responsibilities

Generation and interpretation would belong to `syntaqs-core`, with numerical
storage in `syntaqs-export`. The mechanism would combine existing basis
enumeration, ordinary operations, expansion, and coordinates without requiring
a dedicated trait per local algebra.

Each system is assumed to use one pair of state/operator primitive types
(`S`, `O`), with one local basis per input or output applied to all its
factors. Different inputs and outputs could choose different bases; maps
connecting heterogeneous local structures would require separate consideration.

## 2. Representation matrices of linear maps

For a complex-linear map `T: V → W` between finite-dimensional state or
operator spaces, let `{B_μ}` be the input basis and `{F_ρ}` the output basis.
Its matrix `M` satisfies:

```math
T(B_\mu)=\sum_\rho M_{\rho\mu}F_\rho,
\qquad
X=\sum_\mu x_\mu B_\mu
\Longrightarrow
[T(X)]_F=Mx.
```

Column `μ` contains the output coordinates of `T(B_μ)`. Input and output bases
may differ, provided each spans its full target space. Composite bases are
tensor products of local bases on basic factors.

For example, fixing an ordinary operator `A` gives the state-space map
`T(ψ) = Aψ` and operator-space maps `T(X) = AX`, `XA`, and `AX - XA`. Fixed
means `A` is not a variable input to this representation; it introduces no
special operator kind. A fixed state's `T(A) = Aψ` uses the same framework.

## 3. Conjugate-linear and multiple-input maps

Maps that are linear or conjugate-linear in each input would be treated
separately, with input order and conjugation specified explicitly as a
mathematical contract of the supplied operation rather than inferred from its
action on basis elements. General nonlinear maps are outside this framework.

For a `k`-input map `T`, coefficients are defined by:

```math
T(B^{(1)}_{\mu_1},\ldots,B^{(k)}_{\mu_k})
=\sum_\rho C_{\rho,\mu_1,\ldots,\mu_k}F_\rho.
```

For input coordinate vector `x^(j)`, let `q^(j) = x^(j)` for a linear input and
`q^(j) = conj(x^(j))` for a conjugate-linear input. Combining input indices
into one column gives:

```math
M_{\rho,\operatorname{index}(\mu_1,\ldots,\mu_k)}
=C_{\rho,\mu_1,\ldots,\mu_k},
\qquad
z=M\left(q^{(1)}\otimes\cdots\otimes q^{(k)}\right).
```

Columns would use mixed-radix order in the specified argument order, with the
last input's basis index varying fastest. Each input retains its ordinary basis
order. Tensor products here combine numerical coordinates; signs from graded
physical operations are already part of evaluating the operation and must not
be reapplied during coefficient contraction.

| Kind | Action on coefficients |
| --- | --- |
| One linear input | `z = M x` |
| One conjugate-linear input | `z = K conj(x)` |
| Two bilinear inputs | `z = M (x ⊗ y)`; unflattened coefficients are `C_{ρμν}`. |
| First input conjugate-linear, second linear | `z = M (conj(x) ⊗ y)` |

Scalar output uses the one-dimensional complex space `ℂ` with basis `{1}`.
Bilinear scalar maps may be written `x^T C y` with coefficient matrix `C`, and
sesquilinear ones `x† G y`.

Transpose `x^T` and adjoint `x†` have different meanings: turning a column into
a row does not conjugate it. Although `z = K conj(x)` can also be written
`z^T = x† K^T`, row/column orientation alone does not specify conjugation.

## 4. Construction from existing capabilities

The proposed common operation would proceed as follows:

1. Enumerate input basis elements, or tuples of them, in the specified order.
2. Apply the ordinary operation to each input.
3. Expand the result in the output basis and obtain its coordinates, or use its scalar value.
4. Associate coefficients with output rows and input columns.

Custom local structures, primitives, and rules would use this mechanism through
existing operation and basis contracts without another mathematical capability.
Basis elements would be evaluated with coefficient `1` even for conjugated
inputs, applying the specified conjugation to general input coefficients later.

The design would allow computing only needed columns or components rather than
requiring complete large matrices, operator multiplication tables, or input
tensor-product coordinates to be materialized together. Reusing an explicitly
computed matrix would not require adding automatic evaluation-result caching in
`syntaqs-core`.

## 5. Coordinate, space, and numerical contracts

- Reconstructed coefficient actions would need to match direct operations mathematically, without projection or component pruning.
- Even in non-orthonormal bases, matrix entries are output expansion coordinates, not raw inner products with basis elements.
- Inner-product coefficients are `G_{μν} = ⟨B_μ, B_ν⟩`, generally not identity; the corresponding contraction is `x† G y`.
- Retained metadata would identify input/output spaces, bases and orders, argument order, conjugation, and precision; concrete storage and transfer remain undecided.
- Existing [numeric conventions](../design/numerics.md) (precision, special values, approximate comparison) and space-selection contracts would be preserved; bitwise floating-point equality is not required.

Currently, ordinary expression trees do not retain basis metadata. Under this
proposal, numerical coefficient vectors and matrices would identify their basis
at the export boundary without adding basis labels to expanded expression trees.

## 6. Verification targets and open questions

Verification upon implementation would compare representation-based and direct
state action, left/right operator multiplication, and commutators; check
conjugate-linearity of adjoints, bilinearity of two-variable operators, and
sesquilinearity of inner products with complex input coefficients (including
distinguishing transpose from conjugation); and cover non-orthonormal output
coordinates and Gram matrices, different input/output bases, composite order,
multi-input column numbering, graded signs, and ordinary expression reuse
without basis metadata, using explicit tolerances under
[numeric conventions](../design/numerics.md).

Signatures, map/input/conjugation descriptors, component enumeration/export,
and optimization paths remain undecided, subject to preserving construction
from existing capabilities.
