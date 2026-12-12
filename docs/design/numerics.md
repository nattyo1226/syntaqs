# Coefficient types and numeric conventions

Updated: 2026-12-12

The coefficient type C determines precision, arithmetic, and special-value
behavior. Each operation requests the capabilities it uses. Exact zero controls
term removal; approximate tolerances belong to numerical checks and never
silently prune an ordinary expression. Implementations are in
[coefficient.rs](../../crates/syntaqs-core/src/coefficient.rs).

## 1. Coefficient types and capabilities

Expressions store the whole coefficient C. Standard examples are `Complex<f32>` and `Complex<f64>`; custom coefficients connect by implementing the capabilities an operation needs. Primitives themselves do not fix numerical precision.

| Capability | Source and role |
| --- | --- |
| `Zero`, `One`, arithmetic traits | num-traits and standard traits, requested only where used. |
| `Conjugate` | Conjugation from a shared reference, used by inner products and adjoints. |
| `RealPart` | Extracting the real part of a self-inner-product for squared norms. |
| `ImaginaryUnit` | The imaginary unit required by particular local rules. |
| `Divide` | Mathematical coefficient division for normalized expectations and Hilbert–Schmidt (HS) inner products. |
| [`Accumulate`](../../crates/syntaqs-core/src/coefficient/accumulate.rs) | Select the internal scalar for composite operator traces and normalized HS contractions. |
| [`BinaryScale`](../../crates/syntaqs-core/src/coefficient/binary_scale.rs) | Supply binary exponent and shift operations for the default accumulator. |
| `From<R>` / `Into<C>` | Real embedding and input conversion to the selected coefficient type. |

Storage, sharing, and delayed construction without coefficient arithmetic require neither numeric operations nor Clone on coefficients or primitives. Coefficients are commutative scalars whose capabilities obey the unit, distributive, conjugation, and real-embedding laws. There is no mandatory trait combining all capabilities or numeric provider.

Operations do not mix coefficient precisions or implicitly promote/narrow them. Left and right scaling have the same mathematical meaning; `scaled` works for arbitrary C. Standard complex coefficients have concrete left-scaling implementations. See [construction](expression-construction.md) for real inputs and inference.

Arithmetic, exact comparison, rounding, NaN, and infinity follow the numeric type without additional rejection, correction, or substitution. Local rules and expansion follow mathematical structure, so they do not guarantee identical rounding or nonfinite-value propagation to the original sequence of arithmetic operations.

## 2. Divide and complex division

`Divide` is independent of standard Div and permits representation-specific division. A nonzero divisor is the caller's contract: normalized expectations check exact zero self-inner-products, while HS inner products require a nonzero local dimension `Tr(I)`. Even with truncating arithmetic such as integers, operations using fractions in rules, bases, or models require mathematical fractions to be representable.

The standard `Complex<T>` implementation requires `T: PartialOrd`. Purely real
divisors use direct component division. For a nonreal divisor, truncating
arithmetic uses the direct complex formula; arithmetic that represents fractions
uses the following scaled path to avoid unnecessary squared-denominator
overflow/underflow, including for tiny imaginary rounding residuals:

1. Scale the divisor by its largest component magnitude before squaring.
2. Scale the dividend by the same magnitude. If this overflows, halve the
   dividend first and restore that factor after recombination.
3. When both normalized dividend components have magnitude at most 1, sum before
   dividing by the normalized squared divisor norm; otherwise divide first.

The implementation requires no
Float, Copy, One, or math backend, and imposes no ordering bound on custom C
implementations or expression methods.

## 3. Approximate equivalence and verification

This section specifies comparison in tests and reference calculations; there is no general public equivalence-checking API.

Numerical approximate equivalence means corresponding values agree within explicit tolerances. Equivalence as an action means the same linear action on the same Hilbert space.

For complex `a` and `b`, use absolute tolerance `atol` and relative tolerance `rtol`:

```math
|a-b| \leq \mathrm{atol}
       + \mathrm{rtol}\max(|a|,|b|)
```

Approximate equivalence is not transitive and must be checked separately from exact equality. A value containing NaN is never approximately equal, including to itself. Small-system numerical representations may serve as references for action equivalence.

Tests state their `atol` and `rtol`. Comparison and rank tolerances depend on precision and problem size, using independently defined vectors and matrices. Test tolerances must not remove terms in ordinary evaluation.

Evaluation, expansion, and coordinates remove zero coefficients only via exact `Zero::is_zero()`, retaining small nonzero coefficients. Local coefficient generation follows [local primitive contracts](local-structure.md#3-consistency-of-mathematical-capabilities).

Mathematical cancellation in general expressions, basis round trips, and
associativity need not yield exact floating-point zero. Matrices, actions, and
coordinates are compared with tolerances rather than requiring identical sparse
term counts. A nonzero cancellation residual need not produce `ZeroNorm` during
normalization and may be amplified. Verification covers product chains, basis
round trips, cancellation between large and small coefficients, preservation of
tiny nonzero values, and exact emptiness for analytically zero local rules.

## 4. Composite contraction arithmetic

Composite operator traces and normalized HS inner products use `C::Accumulator`
internally and return `C`. This includes prepared overlaps used by Lie analysis.
For `f32`, `f64`, and their complex counterparts,
[`Scaled<C>`](../../crates/syntaqs-core/src/coefficient/scaled.rs) represents
a value as `m × 2^e` with mantissa type `C` and a separate signed 64-bit
exponent. A finite nonzero real mantissa has absolute value in `[1/2, 1)`. A
complex mantissa uses the larger absolute component for this condition, with one
exponent shared by both components. Zero and nonfinite inputs retain exponent
zero. A zero component does not affect the other component's exponent.

Multiplication and division combine exponents and renormalize the result.
Addition aligns the smaller operand to the larger exponent. Conjugation
preserves the exponent. The floating-point implementation uses binary
fields and power-of-two shifts, including a final rounding step for subnormal
outputs. It requires no additional math backend.

For example, the normalized squared HS norm of `2^75 × ∏ Sx_j` on 75
spin-1/2 factors is one. A native `f32` product of the 75 local overlaps
would round to zero before the two outer weights enter the calculation.
The accumulator keeps that product nonzero until both weights are applied.

### 4.1. Custom coefficient types

The public traits live in `syntaqs_core::coefficient::accumulate` and
`syntaqs_core::coefficient::binary_scale`. Choose one of these routes.

- For an existing real type `R`, implement `BinaryScale::binary_exponent` and
  `scale_pow2`. Return `BinaryExponent::Zero`, `Finite(e)`, or `Unscaled`
  for zero, a finite nonzero value, or a special value respectively.
  `scale_pow2(k)` scales by `2^k` and must support negative shifts.
  `Complex<R>` receives both operations automatically. The usual arithmetic
  capabilities of `R` and the coefficient still apply.
- For a real type that already manages its range, an empty
  `impl BinaryScale for MyReal {}` explicitly disables rescaling for both
  real and complex values. The wrapper then carries exponent zero.
  Signed integer components already use this mode.
- For a local coefficient type with its own accumulator, implement
  `Accumulate` directly with conversions in both directions. Its associated
  type can be `Self`. The blanket implementation for `BinaryScale` types
  precludes a second implementation on the same type.

The accumulator supports cloning, zero, one, negation, and conjugation.
Normalized HS also needs `PartialEq` and `Divide` on the accumulator.
Ordinary trace needs no division. See the [custom real examples](../../crates/syntaqs-core/tests/scaled_coefficients.rs)
and [direct accumulator example](../../crates/syntaqs-core/tests/coefficient_contracts.rs).

### 4.2. Limits

Scaling extends the intermediate exponent range while retaining the original
mantissa precision. The exponent saturates at the limits of `i64`.
Widely separated addends or complex components may lose
small contributions. Final conversion may still underflow or overflow.
Earlier expression evaluation, coefficient collection, primitive rules,
local-only queries, and state contractions retain their own arithmetic.
Scaling cannot recover information already lost in those operations.
See [scalar contractions](composite-expression.md#115-incremental-scalar-contractions)
and [regression cases](../../tests/tests/scaled_contractions.rs).
