# Norms, state normalization, and normalized expectations

Updated: 2026-12-12

`syntaqs-normalize` scales a state to unit norm or divides its expectation by
its self-inner-product. An ordinary expectation is `⟨ψ, Aψ⟩` (with no
denominator inserted for unnormalized states), a normalized expectation is
`⟨ψ, Aψ⟩ / ⟨ψ, ψ⟩`, and state normalization is `ψ / √Re⟨ψ, ψ⟩` (preserving
phase). Normalization requires a square root, whereas a normalized expectation
requires only division. Both use the shared [local](primitive-expression.md) or
[composite](composite-expression.md) evaluator and the
[coefficient contracts](numerics.md).

## 1. APIs and contracts

Let `C` be the whole coefficient and `R` the real type associated with
`C: RealPart`. Inner products, expectations, squared norms, and scalar division
belong to `syntaqs-core`. The following extension traits and
`NormalizationError` belong to the `std`-based `syntaqs-normalize` crate.

| Operation | Provider | Local-state result | Composite-state result |
| --- | --- | --- | --- |
| `norm_squared()` | Core state expressions | `R` | `Result<R, ExpressionError>` |
| `norm()` | `Norm` | `R` | `Result<R, ExpressionError>` |
| `normalized()` | `Normalize` | `Result<Self, NormalizationError>` | Same |
| `normalized_expectation(&operator)` | `NormalizedExpectation` | `Result<C, NormalizationError>` | Same |
| `normalized_expectation_in(&operator, &ambient)` | `NormalizedExpectationIn` | Unavailable | `Result<C, NormalizationError>` |

The squared norm is the real part of the self-inner-product; the norm is its
square root. Only `norm()` and `normalized()` require `R: num_traits::Float`;
normalization additionally requires `From<R>` to embed the real scale in `C`.

Normalization scales a shared expression by its real inverse norm, preserving
phase and leaving the input unchanged. Both operations use ordinary action and
inner-product evaluation without basis expansion or numerical matrices, and
composite operations preserve the selected space.

All state operations inherit
[state-evaluation capabilities](composite-expression.md#42-shared-apis-and-minimal-capabilities),
including primitive `PartialEq`, coefficient `One`, and coefficient `PartialEq`
for composite states; local states do not require coefficient equality.

Normalization and normalized expectations reject an exactly zero full
self-inner-product, tested via `Zero::is_zero()`, with
`NormalizationError::ZeroNorm`. This includes explicit zero and cancellation
between dependent primitives or terms; mathematical cancellation in a general
expression need not yield `ZeroNorm` if floating-point residuals remain nonzero.
`zero.norm()` returns zero. Negative values are not corrected, no approximate
zero test is applied, and `NaN`/infinity follow the numeric type.

Composite space and evaluation errors become
`NormalizationError::Expression(ExpressionError)`, retaining the original error
as source.

Normalized expectations divide the expectation by the full self-inner-product
and require `Divide`, but not square roots, real-part extraction, or real
embedding. Complex division follows [numerics](numerics.md). An explicit ambient
space overrides an operator's existing binding.

Each normalized expectation evaluates the input state once. Core prepares the
local self-inner-product first and defers the operator action until normalize
accepts the denominator. For composite states, constructing the action with
`act` or `act_in` validates the space first; core then computes the numerator
and reuses the evaluated left state and its sum identities for the denominator.
An invalid placement therefore takes precedence over a zero norm. The
normalization extension owns the zero check and division, and evaluated state
data is not cached beyond the call.

Import extension traits from `syntaqs_normalize::norm` and
`syntaqs_normalize::expectation`, or from the prelude. `NormalizationError` is
defined at the crate root. `syntaqs-core` requires no square-root backend
(`std` or `libm`); its algebra APIs, squared norms, and scalar division work
independently of `syntaqs-normalize`.

## 2. Verification

Tests live in [contracts.rs](../../crates/syntaqs-normalize/tests/contracts.rs),
[expectation.rs](../../crates/syntaqs-normalize/tests/expectation.rs),
[three-level integration tests](../../tests/tests/normalize_three_level.rs), and
[graded integration tests](../../tests/tests/normalize_tensor_products.rs).
They cover phase preservation, exact-zero rejection, minimal custom-coefficient
bounds, basis-independent computation, and independent matrix references at both
precisions. See [verification](verification.md) for commands and limits.
