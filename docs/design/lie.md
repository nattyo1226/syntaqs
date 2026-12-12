# Operator families, Lie representations, and real HS projection

Updated: 2026-12-12

## 1. Scope and contexts

An ordered operator family supplies coordinates for expression-based Lie
analysis. Construction stores candidates; explicit Hermiticity, independence,
and closure checks establish which subsequent computations are valid.

The crate provides real HS projection and reconstruction, retained Lie
representations, real family transformations, the full real adjoint commutant,
and complete center/simple-ideal decomposition. Results retain their source
family and numerical settings so coordinates and diagnostics remain interpretable. The
[design decision](../decisions/lie-analysis.md) records the reference baseline,
intentional compatibility differences, and dependency choices.

Public analysis types are defined under `family`, `representation`, `invariant`,
`decomposition`, and `numerical`. The crate-root prelude provides `OperatorFamily`,
`NumericalOptions`, and `lie_bracket`; `FamilyExpression`, `LieError`, and
`lie_bracket` are defined at the crate root.

`OperatorFamily<E>` uses the sealed `FamilyExpression` adapter for core's
`LocalOperator<O, Complex<R>>` and `Operator<I, O, Complex<R>>`, with `R` = `f32` or `f64`.
Primitives supply `Product`, `Adjoint`, `Trace`, `Identity`, and `PartialEq`; placed inputs
also require `HomogeneousParity` and `I: Ord`. They need no `ParityOperator`.
No `Clone` on primitives or indices, `Dimension`, state type, state basis, or
physical matrix export is required. The metric is the fixed
[dimension-normalized Hilbert–Schmidt (HS) inner product](primitive-expression.md#41-dimension-normalized-hilbertschmidt-inner-products),
`Tr(A†B)/D`. Placed operators use
[scaled core contractions](numerics.md#4-composite-contraction-arithmetic)
with `R: BinaryScale` for both supported precisions.

`OperatorFamily::new(inputs)` rejects empty input and preserves order and original expression
handles. Local context is `()`. For placed operators it selects the first
available binding, requires all existing bindings to agree, and validates every
referenced factor. Entirely unbound placed inputs require `new_in(inputs, &space)`.
The explicit family context also rejects conflicting old bindings. Rebind in
core before construction if replacement is intended. Zero and zero coefficients
do not bypass context checks. Targets obey the same checks.

## 2. Validation and retained results

Construction does not require mathematical validity. `gram(&options)` evaluates
the full complex `G[i,j]=<B_i,B_j>` and retains the family, options, and norms.
Gram construction prepares the ordered family once on the left, then prepares
each right operand once for its column. Both triangles are evaluated and
checked for finite entries independently. Prepared data lives only for this
query.

`GramMatrix::validate()` and `OperatorFamily::validate(&options)` return
`FamilyValidation`: ordered checks of `||B_i-B_i†||` at scale `||B_i||`, and an
`IndependenceReport`. No closure or Lie-algebra validity is claimed.

Real independence uses the eigenvalues of `Re(G)`, the real Hilbert-space Gram
matrix even for non-Hermitian candidates. The report records eigenvalues,
dimension, rank, relative cutoff, and absolute eigenvalue threshold. Dependent
and non-Hermitian candidates produce failed reports; invalid settings, nonfinite
data, or a materially indefinite Gram matrix produce errors.

`GramMatrix::factorize()` additionally requires Hermiticity, checks imaginary
Gram entries against norm-product scales, rejects singularity under the Gram
cutoff, and retains an LU factorization. It does not apply the separate SVD rank
cutoff to Gram eigenvalues. There is no pseudoinverse, input removal, custom
metric, validated-family flag, or automatic caching.

[Gram analysis](../../crates/syntaqs-lie/src/family/gram.rs) computes the
eigenvectors, eigenvalues and rank of the real Gram matrix together.
Diagnostics can report a dependent family. Coordinate solves and basis
changes require Hermiticity, real Gram entries within tolerance and full
rank, checked in that order. A basis change uses the input eigenvectors
directly and requires no LU. The output has its own Gram matrix and
independent validation. No spectrum is cached across operations.

Gram matrices, factorizations, coordinates, projections, and validation reports
borrow the originating immutable family. Coordinates follow its input order;
their `reconstruct()` uses that exact family and context. Explicit reconstruction
from a finite real vector also works on dependent/non-Hermitian candidates.

## 3. Projection and numerical scales

The family and target must be Hermitian for projection. Coordinates solve
`G c=b`, `b_i=<B_i,A>`; allowed imaginary roundoff is checked at scale
`||B_i||*||A||`. An out-of-span target still returns projection coordinates.
`project` retains the target, coordinates, reconstructed projection, residual
expression `A-project(A)`, and the effective span check. `residual` returns its
normalized HS norm. `in_span` uses `residual <= atol + rtol*||A||`.

Hermiticity uses norm units; imaginary norm-squared checks and negative-norm
roundoff use squared units. Residual squared-norm roundoff uses
`(||A||+||project(A)||)^2`; Hermiticity squared-norm roundoff uses `(2||B||)^2`.
Self-contractions also use their scalar magnitude as a minimum squared scale.
Invalid or overflowing bounds error. Small positive values and reconstruction
coefficients are not pruned.

Before checking closure or decomposing a family, scale the input basis
coefficients to keep intermediate bracket products at a moderate magnitude.
Aim for HS norms near one. Multiplying each basis operator by a nonzero real
scalar preserves the exact real span. When large product contributions cancel,
roundoff can exceed the absolute tolerance for a near-zero bracket and cause
its Hermiticity or span check to fail.

Lie collects matching natural terms before local HS contraction. Composite
HS contraction receives the expression and its context directly. The core
evaluator collects matching terms within blocks and keeps independent blocks
factored. Collection combines coefficients using primitive equality and removes
exact zeros. Distinct natural primitives may still have linear relations; see
[residual accuracy proposals](../future-work/evaluation-improvements.md#1-lie-residual-accuracy).

### 3.1. Numerical settings and defaults

`NumericalOptions` keeps residual, Hermiticity, imaginary-part, negative-norm
roundoff, SVD rank, Gram-eigenvalue, and eigenvalue-gap decisions independent.
The defaults use the actual real coefficient precision:

| Decision | f32 | f64 |
| --- | --- | --- |
| Residual, Hermiticity, imaginary part | `atol=rtol=2e-5` | `atol=rtol=1e-12` |
| Negative squared-norm roundoff | `atol=0, rtol=64*epsilon` | `atol=0, rtol=64*epsilon` |
| Relative SVD rank/nullspace cutoff | `max(2e-5,d*epsilon)` | `max(1e-12,d*epsilon)` |
| Relative Gram-eigenvalue cutoff | `max(2e-5,n*epsilon)` | `max(1e-12,n*epsilon)` |
| Relative symmetric eigenvalue gap | `max(2e-5,n*epsilon)` | `max(1e-12,n*epsilon)` |

Here d is `max(rows,columns)` of the constraint/solve matrix and n is the relevant
Gram/eigenproblem dimension. A spectral `None` selects the default formula;
`Some(r)` overrides it exactly, including zero. Rank treats
`sigma <= cutoff*sigma_max` as null. Gram rank applies its separate threshold to
Gram eigenvalues directly, not to their square roots. Eigenvalue grouping uses
the maximum absolute eigenvalue as its reference magnitude.

All fields are validated even when a particular call does not use every field.
Settings, numerical data, measurements, scales, and effective bounds must be
finite, with nonnegative allowances. Overflowing bounds error. Dense symmetric
eigensolves check the Frobenius symmetry defect at the matrix Frobenius scale
before averaging triangles. Complex values required to be real use the separately
configured imaginary check and operation-specific scale. Negative squared norms
are clamped only within the explicit roundoff bound; small positive values remain.
These are configurable numerical decisions and representative tested defaults,
not general accuracy guarantees for arbitrary expression contractions.

`Tolerance::check` retains the measurement, reference scale, settings, and
effective bound in a `ToleranceCheck`. Dense kernels provide real solves,
symmetric eigensystems, and full SVD right nullspaces, including wide and empty
constraint matrices. Kernel norms use scaled accumulation to avoid overflowing
intermediate squares. The kernels operate on selected family coordinates, not
physical Hilbert-space matrices.

## 4. Brackets, closure, and retained representations

The scalar field is real and the operators are Hermitian. `lie_bracket(A,B)`
constructs `-i(AB-BA)` without numerical validation. `family.bracket(i,j)` also
places the result in the family's common context. This is the ordinary Lie
bracket even on graded spaces; core evaluates physical grading signs.

`bracket_coefficients` returns real projection coordinates, including for
out-of-span brackets. `bracket_projection` additionally retains the residual
and span check. Both are available on families and reusable Gram factorizations.
`closure` requires Hermiticity and independence, reuses one factorization for
all ordered pairs including diagonals, and returns `ClosureReport`. Each
`BracketClosureCheck` records input indices and the residual check, using the
bracket's normalized HS norm as scale. Nonclosed candidates return failed checks;
dependent and non-Hermitian candidates must first be diagnosed with `validate`.
No inputs are removed and no pseudoinverse is used.

Lie checks family bindings before invoking core and applies the factor `-i`.
Core's `commutator_in` validates both operands against the explicit space,
which replaces earlier bindings, and returns the ordinary commutator bound to
that space. Core chooses between sparse collection and symbolic evaluation.
For placed closure targets with two overlapping sparse sums, core can collect
the bracket once using an index of term support. It skips disjoint commuting
pairs and keeps disjoint odd–odd pairs in a graded space. Other targets
follow the symbolic evaluation path.

The internal cross-crate operations also include `collect_terms_compact` for
local reconstruction and `prepare_hs_against_in` for placed contractions.
The latter uses the explicit space and returns one overlap per left operand
in input order, including duplicates. Preparation lasts for one query.

Closure prepares the basis once for the Gram right-hand sides. For each
ordered bracket it prepares the target once and contracts it against every
prepared basis operand in family order. Local preparation collects matching
terms. For placed operators, core retains the evaluated basis blocks within
the family context and shares their primitive numbering with one target at
a time. Lie checks the resulting coordinates and evaluates the full residual
expression against the reconstructed projection.

Only a passing closure report can become `StructureConstants`; otherwise
`NonClosedPair` records the first failed pair and its effective check. Values
obey `-i[B_i,B_j]=sum_k f[k,i,j] B_k`, with output index first. The constants
retain the full closure report. `adjoint()` returns `AdjointRepresentation`
with matrices `ad_i[k,j]=f[k,i,j]`, whose columns act on real family coordinates.
`killing_form()` on the adjoint representation returns `KillingForm`, with
`K[i,j]=Tr(ad_i ad_j)` and no conjugation, sign change, or normalization.
All retained results borrow the exact originating family and retain numerical
settings. Its context, element order, and real precision define the metadata.
All claims of closure are relative to the recorded numerical tolerances.

## 5. Family transformations and orthogonalization

`transform(U)` constructs candidates with `B'_j=sum_i B_i U[i,j]`. The finite
real matrix has one row per original input and at least one column; rectangular
and singular transforms are allowed. `select(indices)` constructs the equivalent
selection matrix, preserving requested order and allowing repeated indices.
It copies only the selected handles and retains the family context. An unbound
input stays unbound inside the selected family.
Neither operation demands Hermiticity, independence, or closure.
`FamilyTransform` owns the new family, borrows its source, and retains `U`.
It preserves the common context and supports reconstruction through its columns.

`orthogonalize(options)` requires independent Hermitian inputs and uses Gram
eigenvectors as columns of `U`. `orthonormalize(options)` additionally divides
each column by the square root of its Gram eigenvalue. Both retain settings,
reject Gram singularity, and preserve the span without pruning. Eigenvector
signs and ordering within degenerate eigenspaces are not prescribed.
`orthonormality(options)` reports Hermiticity, independence, and the Frobenius
norm of complex `G-I`, checked with the residual tolerance at scale `sqrt(n)`.
Its `passed()` requires all these checks to pass. Closure is not required.

Both basis changes validate the reconstructed operators for Hermiticity
and independence. For orthonormalization the returned family must pass
`orthonormality` with the original settings. For orthogonalization,
`orthogonalize` forms the off-diagonal entries of the output Gram matrix
divided by the product of the two corresponding norms. The Frobenius norm of
these entries must pass the residual check at scale `sqrt(n)`. This checks
angles independently of column length. A failed residual returns
`LieError::ConstraintResidual` with its measured value and bound. Neither
operation retries with altered tolerances or automatically reorthogonalizes
the output.

## 6. Adjoint commutant and center

`AdjointRepresentation::commutant()` solves the real homogeneous equations
`C ad_i-ad_i C=0` for every generator. Unknowns are row-major matrix entries;
constraint rows enumerate `(generator,output_row,output_column)`. Full SVD right
nullspaces yield `AdjointCommutant::matrices()`, a Frobenius-orthonormal basis of
the full real endomorphism space in original family coordinates. Under a real
invertible basis transformation `U`, its matrix subspace transforms by
`C_new=U^-1 C_old U`. Individual SVD basis matrices are not prescribed.
This is distinct from a physical-operator centralizer and from the smaller
symmetric commuting subspace. In particular an n-dimensional abelian algebra
has a full n²-dimensional real commutant. When all adjoint entries are
exactly zero, the solver emits row-major matrix units directly. Diagnostics
still use the original n³ by n² shape, cutoff, zero singular values and one
zero residual per unit. Nonzero inputs follow the general path even when
the numerical rank is zero.

Center extraction constructs internal normalized-HS orthonormal coordinates
from one input Gram evaluation. With that matrix `G`, the retained forward
transform `U` obeys `U^T G U=I`, and its inverse is `V=U^T G`. Generators
and action coordinates both transform:
`ad'_j=V (sum_i U[i,j] ad_i) U`. The common-kernel SVD stacks these transformed
adjoint matrices. Its nullspace columns `Z` span the full center; the remaining
right singular vectors `S` span the Euclidean orthogonal complement. Both come
from the same rank classification, without applying another cutoff to obtain
the complement.

`AdjointRepresentation::center()` returns `CenterSplit` with original coordinate
columns `U Z` and `U S`, reconstructed as HS-orthonormal operator families in the
original common context. `center()` and `complement()` accessors return `Option`:
centerless input has no center family, and purely abelian input has no complement
family. Absent coordinate matrices retain n rows and zero columns. No empty
`OperatorFamily` is constructed. The split retains forward/inverse orthonormal
transforms and centrality checks in original coordinates. In the accepted
Hermitian compact domain, this complement is the semisimple part; `decompose`
performs its simple-ideal splitting separately.

Before returning a split, `center()` validates each nonempty reconstructed
family at its own dimension. When both exist, it combines their squared
Gram defects with the two cross blocks of HS overlaps to check the joint
Gram defect at scale `sqrt(n)`. A component residual uses index 0 for the
center and 1 for the complement. A joint residual uses index 0 and a
distinct operation name.

Family convenience methods `commutant(options)` and `center(options)` require
Hermiticity, independence, and closure before obtaining the adjoint representation.
Methods on a retained adjoint reuse its coefficients and settings. All results
borrow the originating family. A legitimate constraint nullspace, including the
whole ambient space for zero constraints, is not a singular operator basis.

`ConstraintDiagnostics` records constraint shape, descending singular values,
rank, effective relative cutoff, absolute threshold, and each nullspace vector's
residual check. Rank uses `options.rank_cutoff(rows,columns)`. For a real constraint
map `L` and candidate vector `v`, the check measures `||L v||_2` at scale
`||L||_F ||v||_2`, using the residual tolerance. Matrix unknowns use row-major
vectorization, so their vector norm is Frobenius. Candidates exceeding this bound
return `ConstraintResidual`, even if the rank cutoff classified them as null.
When rank analysis verifies an exact-zero constraint matrix, it derives the
per-column residual diagnostics directly with zero norms and scales.
Center diagnostics refer to internal orthonormal coordinates; `centrality()`
additionally checks the mapped columns against the original stacked adjoints.
All dimensions and validity claims are relative to the recorded tolerances.

The internal `SymmetricCommutant` solves constraints restricted to real symmetric
matrices in HS-orthonormal coordinates, with Frobenius-orthonormal parameter basis
`E_aa` and `(E_ab+E_ba)/sqrt(2)`. It constructs those columns directly with
one row for each entry of each adjoint commutator. It serves spectral ideal
splitting and uses the same rank and residual diagnostics as the public full
commutant. A three-dimensional abelian algebra has symmetric and full
commutants of dimensions six and nine, respectively.

## 7. Complete center and simple-ideal decomposition

`OperatorFamily::decompose(numerical,sampling)` verifies Hermiticity,
independence, and closure before using the retained adjoint representation.
`AdjointRepresentation::decompose(sampling)` reuses its coefficients and numerical
settings. `DecompositionOptions` contains a caller-supplied u64 seed and a finite,
positive `max_attempts` budget; defaults are seed zero and 32 attempts. A zero
budget errors even for purely abelian input.

The center-first algorithm shares the coordinate analysis used by
`center()`. It reconstructs and checks the fixed center once before sampling
and uses the complementary axes directly. Let `A_k` be the adjoints of an
internal HS-orthonormal
family, and let `Q` contain orthonormal columns for a subspace. Its own generator
adjoints in component coordinates are
`Q^T (sum_k Q[k,j] A_k) Q`. Apply this formula first to the semisimple complement,
and compute its real symmetric commutant. That commutant's dimension is the
required number of nonabelian simple ideals in this compact centerless domain.

For each attempt, form a real linear combination of the Frobenius-orthonormal
symmetric commutant basis with pseudorandom coefficients in `[-1,1]`
(precision-rounded 53-bit samples). An internal SplitMix64 stream supplies
deterministic samples without a new
production dependency. Diagonalize the sampled real symmetric matrix. With
ascending eigenvalues, join adjacent gaps less than or equal to
`eigenvalue_cutoff(d) * max(abs(eigenvalues))`, where d is the semisimple dimension.
Retain eigenvalues, the effective relative and absolute gap, and group ranges.
Group counts disagreeing with the symmetric commutant dimension are rejected.

Map candidate eigenspace columns back to the full internal orthonormal family.
`DecompositionValidation` checks all of the following using the residual tolerance:

- The combined center/ideal coordinate Gram matrix and projector agree with
  identity, both at Frobenius scale `sqrt(n)`. This checks direct-sum span and
  overlap independently.
- Stacked ambient adjoints annihilate the full center. The scale is the combined
  adjoint Frobenius norm times the center-column Frobenius norm. The center is
  retained in full from the initial common-kernel rank decision.
- Every ideal is invariant under every ambient adjoint: residuals are
  `A_k Q-Q Q^T A_k Q`, aggregated over generators, at the combined adjoint norm
  times `||Q||_F`.
- Different ideals commute: for each left basis vector x, evaluate `ad_x Q_right`.
  Aggregate residuals and the scales `||ad_x||_F ||Q_right||_F` over left vectors.
- Each block has demonstrably nonzero own bracket action, using its combined
  restricted-adjoint norm checked against zero at the full ambient-adjoint norm
  scale. A passing zero check identifies an abelian candidate and rejects it.
- Each block's own adjoints have zero-dimensional common kernel, and their
  symmetric commutant has exactly one dimension, the scalar identity. A larger
  symmetric commutant indicates an incomplete split, even if all other checks
  pass. Both restrictions retain SVD rank/cutoff diagnostics.

A sample succeeds only after coordinate validation and reconstruction
of all its simple ideals. Failed invariants, restricted constraint residuals,
and finite candidate failures of Hermiticity, independence or orthonormality
reject the sample. The next attempt draws fresh coefficients. The accepted
components are the actual checked expressions.

`DecompositionAttempt::validation` records internal coordinate checks. A
passing coordinate report can coexist with a reconstruction failure. Inspect
`failure` for the final decision. A failed reconstructed rank uses
`DecompositionFailure::Validation`. Hermiticity and orthonormality residuals
retain the check, operation and zero-based ideal index in
`DecompositionFailure::ConstraintResidual`. Invalid inputs, nonfinite data,
backend errors and fixed center failures propagate immediately.
Exhausting the finite budget returns `DecompositionExhausted` with the seed
and every failed `DecompositionAttempt`. Purely abelian input bypasses sampling and
returns the full center with zero simple ideals, after centrality and full-span
validation. No empty operator family is constructed.

`LieDecomposition` borrows the exact source family, retains numerical and sampling
settings, and exposes the full center as `Option<LieComponent>` separately from
its simple-ideal slice. Components own reconstructed families and retain their
columns in the original source coordinates. They initially form HS-orthonormal
families. Reconstruction collects exact natural terms into expressions that
omit multiplicative identity factors and scales whose coefficient equals one.
Scalar addends and other nonzero coefficients retain their computed values,
including coefficients close to one. Disjoint product blocks stay factored.
The collected expressions are checked for Hermiticity, independence, and
orthonormality. `Display` renders their stored syntax (see
[expression formatting](expression-formatting.md#1-scope-and-type-bounds)).
Component `orthogonalize`/`orthonormalize` methods compose the new transformation
with the retained source coordinates and validate the final collected expressions.

Numerical settings govern validity. In particular, family decomposition inherits
the projection/closure residual evaluator described above: cancellation in some
non-orthonormal expressions can exceed strict default tolerances, and any override
must be explicit. Internal decomposition never relaxes them. Seeds reproduce the
sampling path within the same numerical environment; no bitwise guarantee across
LAPACK implementations or platforms is asserted. Different valid runs may change
component order or eigenvectors; compare component spans, projectors, and invariants.

## 8. Verification

Numerical [kernel tests](../../crates/syntaqs-lie/src/numerical/kernels/tests.rs)
cover solves, complete right nullspaces including wide/empty matrices, symmetric
spectra, tolerance overrides, and invalid numerical data at both precisions.
[Gram tests](../../crates/syntaqs-lie/src/family/gram/tests.rs) check independent
rank cutoffs, equality at the threshold, the angular defect, and the numbers
of input and output spectral analyses and LU factorizations.

[Public family tests](../../crates/syntaqs-lie/tests/operator_family.rs) compare
against independent small matrices at both precisions, covering non-orthonormal
projection, real basis changes, in/out-of-span targets, complex expression
coefficients, context errors, singularity, overrides, and tiny residuals.
An ordinary 32-factor product of local sums checks that contraction and projection
do not enumerate all primitive strings.
[Collection tests](../../tests/tests/core_collect_terms.rs) independently check
ordinary/graded signs and primitives without `Clone` or `Dimension`.

[Representation tests](../../crates/syntaqs-lie/tests/representations.rs) check
two spin-1/2 conventions. For `[Sx, Sy, Sz, I]` they verify
`G = diag(1/4, 1/4, 1/4, 1)`, cyclic structure constants `+1` and reversed
constants `-1`, and `K = diag(-2, -2, -2, 0)`. The Pauli family `[2 Sx, 2 Sy, 2 Sz]`
has constants `±2` and `K = -8I`. The tests also cover abelian zero Killing forms, antisymmetry,
Jacobi, direct and coefficient adjoint actions, non-orthonormal transforms,
`K_new = U^T K_old U`, closure failures, orthogonalization, and numerical/context
errors at both precisions. A two-mode odd-Majorana example compares the ordinary
graded bracket against independent Jordan–Wigner matrices. Capability coverage
also exercises representations and orthonormalization without primitive/index
`Clone`, `Dimension`, or state traits.

[Invariant tests](../../crates/syntaqs-lie/tests/invariants.rs) compare full
commutant spans and center projectors against independent `su(2)` block matrices,
including a single factor, two simple factors, one- and multidimensional centers,
purely abelian families, real non-orthonormal basis changes, and a graded example.
They check original-coordinate residuals, reconstruction, complete orthogonal
center/complement spans, absence cases, rank/residual overrides, and invalid
preconditions at `f32`/`f64`. Internal tests distinguish symmetric/full dimensions
and verify orthonormal generator/action transforms and symmetric constraints.
Capability tests also cover these APIs without primitive/index `Clone`, `Dimension`,
state, or state-basis traits.

[Decomposition tests](../../crates/syntaqs-lie/tests/decomposition.rs) compare
center and ideal projectors with independent `su(2)` blocks at `f32`/`f64`, including
one to three simple factors, purely abelian input, one- and multidimensional
centers, real non-orthonormal changes, graded generators, coordinate reconstruction,
component orthogonalization, seed reproducibility, invalid settings, and exhausted
spectral grouping. Local and placed identity centers and simple-ideal generators
exercise unit scale omission. Default-tolerance shears and cyclic changes with explicit
residual overrides are both covered. Internal tests inject an accidental spectral
collision, verify retry/exhaustion behavior, and reject invariant unsplit direct
sums and nonideal partitions. [Controlled reconstruction tests](../../crates/syntaqs-lie/src/decomposition/spectral/tests.rs)
exercise recovery, exhaustion, and immediate rejection of nonfinite data
without relying on a provider-specific eigensystem. Capability tests also exercise decomposition
without primitive/index `Clone`, `Dimension`, or state traits.

[Higher-dimensional decomposition tests](../../tests/tests/lie_decomposition.rs)
check that `su(3)` remains one eight-dimensional simple ideal and that a mixed
`su(3) + su(2)` family recovers separate eight- and three-dimensional ideals.
Both precisions use default tolerances and compare component projectors after
undoing the input mixing and applying independently specified HS norms.

The runnable [lie_algebra example](../../examples/src/bin/lie_algebra.rs) exercises
the public workflow on `su(2) + su(2) + u(1)`, including explicit residual and seed
settings and application-owned native linkage. Shared
[Lie integration tests](../../tests/tests/lie_analysis.rs) compare complete
workflows for spin, fermion, three-level, and graded algebras against independent
matrices at both precisions. Operator-only adapters lack `Clone`, `Dimension`, `Basis`,
state, and action capabilities; an 80-factor spectator case exercises projection,
representations, center, and decomposition without a physical action matrix.
For workspace commands, native linkage checks, and CI coverage, see
[verification](verification.md).
