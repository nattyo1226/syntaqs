# Correctness findings

## [P1] NUM-01 A unit-norm Pauli string can pass a false span check

**Resolved for the reported cases.** The observations below are from the
original review. See the [implementation and checks](num-01/README.md).

On N distinct spin-half factors, compare
`A = 2^N × ∏ Sx_j` with `B = ∏ (2 Sx_j)`. Both are the same traceless Pauli
string. Since `Sx² = I/4`, the normalized Hilbert–Schmidt (HS) Gram matrix of `[A, B]` should
have four ones. Projection onto `[I]` should give coefficient zero and
residual one for both inputs.

| Precision | N | Measured ⟨A,A⟩ | Measured ⟨B,B⟩ |
| --- | ---: | ---: | ---: |
| f32 | 74 | 1 | 1 |
| f32 | 75 | 0 | 1 |
| f64 | 537 | 1 | 1 |
| f64 | 538 | 0 | 1 |

At 75 sites in f32, `gram` returned `[[0,1],[1,1]]`. With default options,
`project` onto `[I]` reported `in_span() == true`, scale 0 and residual 0 for
A. It correctly reported false, scale 1 and residual 1 for B.
The [reproduction](verification.md#pauli-string-projection) needs no physical
matrix or integer Hilbert-space dimension.

[Block contraction](../../../crates/syntaqs-core/src/evaluate/operator/contraction.rs#L245-L273)
previously multiplied N overlaps of 1/4 and stopped when the product rounded to
zero. The outer coefficients entered only after this loop. At N = 75,
2⁻¹⁵⁰ rounds to zero in f32 although both 2⁷⁵ and the final answer fit.
[Projection](../../../crates/syntaqs-lie/src/family/projection.rs#L246-L285)
then treated the computed zero as an exact span match. This differs from
[overflow during additive collection](../../future-work/evaluation-improvements.md#9-extreme-coefficients-in-composite-hilbertschmidt-products).
There is no cancellation in this example.

A related [full trace path](../../../crates/syntaqs-core/src/evaluate/operator/contraction.rs#L202-L208)
multiplies all spectator dimensions before applying the scalar. On 1,024
spin-half factors, `Operator::scalar(Complex::new(f64::MIN_POSITIVE / 4., 0.))`
returned `inf + NaN i` from `trace_in`. The expected trace is 1.

[Numeric conventions](../../design/numerics.md#1-coefficient-types-and-capabilities)
leave rounding and special values to the coefficient type. The priority
reflects a silent change in a scientific conclusion for finite inputs.
The [HS contract](../../design/primitive-expression.md#41-dimension-normalized-hilbertschmidt-inner-products) allows floating-point range limitations.

- [x] Retain the exponent through composite HS and trace contractions,
  including the outer coefficients. Keep exact-zero short circuits and
  preserve ordinary trace without division.
- [x] Verify both precision boundaries, cross overlaps, the Gram matrix,
  projection onto identity, the scaled identity trace, prepared complex
  overlaps and combined blocks in the [regression suite](../../../tests/tests/scaled_contractions.rs).

## [P2] BUG-01 Successful basis changes can fail their own orthonormality check

**Resolved in [Phase 1](phase-1/README.md).** At the reviewed revision
only decomposition checked the reconstructed orthonormal family. The
[transform](../../../crates/syntaqs-lie/src/family/transform.rs#L137-L184)
and [center split](../../../crates/syntaqs-lie/src/invariant.rs#L302-L341)
now validate their outputs too.

For local spin-half with `Complex<f64>` and default settings, use `Z = 2 Sz`
and `[Z, Z + 10^−4 I]`. These commuting generators are Hermitian. The
measured smaller Gram eigenvalue was about 5 × 10^−9, above the cutoff of
about 2 × 10^−12. `validate` passed. Both `orthonormalize` and `center`
succeeded. Calling `orthonormality` on either returned family measured
3.58 × 10^−9 against a bound of 2.41 × 10^−12. `decompose` rejected the
same reconstructed center with `ConstraintResidual`. Replacing 10^−4 by
10^−2 made all three succeed in this run.

- [x] Reject failed output checks explicitly without automatic refinement.
  Check cross overlaps between center and complement.
- [x] Exercise ill-conditioned inputs at both precisions in the
  [basis-change regressions](../../../crates/syntaqs-lie/tests/representations.rs#L290-L310).

## [P2] BUG-02 Reconstruction failure bypasses the remaining spectral attempts

**Resolved in [Phase 1](phase-1/README.md).** The original loop accepted
the internal axes before reconstructing the sampled operators. The
[sampling loop](../../../crates/syntaqs-lie/src/decomposition/spectral.rs#L178-L220)
now records failures through reconstruction.

To reproduce the failure, use the [two commuting spin triples](../../../crates/syntaqs-lie/src/decomposition/tests.rs#L15-L27)
in f64 with single-threaded OpenBLAS, `residual.absolute = 0`, `residual.relative = 3.5e-16`, and
other defaults. At seed 17, budgets of 1 and 8 returned the same
`ConstraintResidual` for reconstructed component 1. Its defect was
6.77 × 10^−16 against 6.06 × 10^−16. The very next sample succeeded with
two simple ideals. The [sampler](../../../crates/syntaqs-lie/src/decomposition/spectral.rs#L24-L50)
consumes two draws here, so the next starting state was
`17 + 2 × 0x9e3779b97f4a7c15` modulo 2^64, or `4354685564936845371`.
This tight tolerance makes the specific seed sensitive to the numerical
environment.

- [x] Check the fixed center before sampling. Accept only fully reconstructed
  and validated ideal families.
- [x] [Controlled tests](../../../crates/syntaqs-lie/src/decomposition/spectral/tests.rs)
  cover recovery, exhaustion and immediate nonfinite errors in both precisions.

## [P3] BUG-03 Normalization drops the expression error from the source chain

[Normalization](../../design/normalization.md#1-norm-and-normalization-apis-and-features)
requires the expression error as a source. Computing `normalized_expectation`
for a spin-up state on `a` with an unbound `Sz` placed on `b` produced
`NormalizationError::Expression(ExpressionError::MissingIndex)`. The
variant retained the value, but `std::error::Error::source(&err)` returned
`None`. Generic error reporters therefore lose the cause.

The [transparent variant](../../../crates/syntaqs-normalize/src/lib.rs#L32-L41)
forwards to the inner error's source. [MissingIndex](../../../crates/syntaqs-core/src/expression/error.rs#L13-L16)
has none.

- [ ] Use the same explicit display and source treatment as
  [ExportError::Expression](../../../crates/syntaqs-export/src/lib.rs#L79-L81).
- [ ] Assert the outer variant, unchanged display and a source
  downcast to `ExpressionError` for a missing index and incompatible space.
  Keep `ZeroNorm` source-free. The [export tests](../../../crates/syntaqs-export/tests/contracts.rs#L364-L375)
  already check this distinction.
