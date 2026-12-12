# External connections: automatic differentiation, ML, and tensor networks

Updated: 2026-12-12

External connections would let syntaqs generate reusable algebraic coefficients
(see [map representation coefficients](representation-matrix.md)) while other
libraries handle numeric representations, differentiation, or numerical
containers. Automatic differentiation, ML modules, and tensor-network
connections are unimplemented; current [coordinates](../design/basis.md) and
[dense/sparse export](../design/export.md) work independently of them.

`syntaqs-core` would retain responsibility for spaces, bases, expression
structure, embedding, algebraic computation, and coefficient generation. Any
adopted connection would need to preserve domain/codomain, factor order, basis,
precision, and parameter dependencies.

Tensor-network export would need to reconcile backend contraction conventions
and leg mappings (see [storage and restoration](identity-and-storage.md)) with
the inner products, norms, ordinary traces, and actions specified by
[current composite evaluation](../design/composite-expression.md).

Symbolic tractability and differentiability are separate requirements.
Parameter-independent algebra would remain constructible without an automatic
differentiation engine in core. A differentiable connection would need to
preserve the external computation graph through conversions and retain
parameter-dependent terms even when their current value is zero.
