# NUM-01 composite contraction arithmetic

Keep finite intermediate products and sums in an extended binary exponent
range until the result of a composite operator trace or normalized HS
contraction is returned. Preserve coefficient precision and explicit zero
stopping. Leave expression storage, primitive rules and state evaluation
unchanged.

- [x] Reproduce the eight failures at `9f3b9fd`.
- [x] Separate coefficient-specific binary scaling from accumulator selection.
- [x] Carry the selected representation through local overlaps, terms, groups,
  spectators and outer weights, including prepared Lie contractions.
- [x] Verify both precisions, custom coefficients, exact zeros, extreme scales
  and the existing workspace contracts.

## Result

The [original probe](../verification.md#pauli-string-projection) now returns
squared norm 1, residual 1 and `in_span() == false` in all four rows,
including 75 spin-half factors in f32. No tolerance settings changed.
The [contraction regressions](../../../../tests/tests/scaled_contractions.rs)
also cover the f64 boundary, identity trace, complex phases in prepared
overlaps and weights of joined blocks.

[BinaryScale](../../../../crates/syntaqs-core/src/coefficient/binary_scale.rs)
defines the real scaling behavior inherited by `Complex<R>`.
[Accumulate](../../../../crates/syntaqs-core/src/coefficient/accumulate.rs)
selects the representation used by the [contraction code](../../../../crates/syntaqs-core/src/evaluate/operator/contraction.rs).
See the [numeric contract](../../../design/numerics.md#4-composite-contraction-arithmetic)
for migration and limits. Intermediate evaluation and collection before
contraction still use the original coefficient type. The
[additive overflow case](../../../future-work/evaluation-improvements.md#9-extreme-coefficients-in-composite-hilbertschmidt-products)
remains separate.

## Verification

The [coefficient tests](../../../../crates/syntaqs-core/tests/scaled_coefficients.rs)
sample every finite exponent field, signed zero, subnormal rounding,
nonfinite values, cancellation, multiplication and division. A non-Copy
real wrapper exercises automatic complex scaling and explicit opt-out.
A separate [test coefficient](../../../../crates/syntaqs-core/tests/coefficient_contracts.rs)
uses its own representation directly.

An isolated release probe compared 25,000 finite inputs at each precision
with Python `math.ldexp`, rounded to the destination format. It used
`Random(1234)` with uniformly sampled bit patterns, discarding nonfinite
inputs, and integer shifts from −300 to 300 for f32 and −2200 to 2200
for f64. All 50,000 shifted bit patterns matched. Every real input also
survived a round trip through `Scaled` bit for bit.

| Workspace checks | Rust 1.85.0 | Rust 1.99.1 |
| --- | ---: | ---: |
| All features | 573 passed | 573 passed |
| Default features | Not run | 545 passed |
| No default features | All targets checked | 545 passed |

Rust 1.99.1 also passed formatting, all-target all-feature Clippy and
all-feature rustdoc with warnings denied. Rust 1.85.0 passed the isolated
Lie and scaled contraction suites (28 tests) without export features.
The isolated core, geometry, spin-half and fermion libraries compiled without
default features on the host. A dedicated no_std target was not tested.
