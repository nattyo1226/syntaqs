# Partial trace proposal

Updated: 2026-12-12

Partial trace would contract selected factors of an operator and return an
operator on the remaining ordered space. The feature is unimplemented; timing
and APIs are undecided. The proposed mathematical contract below extends the
ordinary, unnormalized Hilbert-space full trace (see
[full trace and embedding](../design/composite-expression.md#9-full-trace-and-embedding))
to both ordinary and graded inputs. Current full trace, bases, and export work
independently of this proposal.

## 1. Proposed inputs, remaining space, and evaluation

Partial trace would resolve two spaces:

- `ambient`: the full Hilbert space, taking an explicit argument before the operator's binding.
- `trace_out`: the space whose basic factors identify the contracted degrees of freedom.

`trace_out` would need to be a subsystem of `ambient` under the
[space contract](../design/hilbert-space.md#6-subsystem-checks), and every
operator reference would need to exist in `ambient`. Callers could select
retained internal-factor spaces; a whole site consists of all its factors.

An explicit `ambient` space would permit unbound inputs without a preliminary
bind. A missing binding and explicit space would be rejected rather than
inferring `ambient` from `trace_out`. Even a bound operator would require an
explicit `trace_out` selection.

The operation would return an operator `B: R → R` bound to the remaining space
`R`, preserving remaining indices, local structures, and order even for zero or
scalar identity, without requiring rebinding by the caller. A delayed node
could retain the selected pre-contraction `ambient` and contracted factors so
later rebinding of the result would not alter that original scope.

When the operator acts as identity on contracted factors, partial trace would
multiply by their dimensions:

```math
\operatorname{Tr}_{\mathcal H_1}
\left(A_0;\mathcal H_0\otimes\mathcal H_1\right)
= \dim(\mathcal H_1)A_0.
```

Tracing out nothing would return an equivalent expression. Tracing out all
factors would return a scalar operator expression on the zero-site Hilbert
space, matching the mathematical value of full trace.

Consistent with current full trace, partial trace would be the ordinary,
unnormalized Hilbert-space trace for all systems including fermions, defined in
the embedded factor order and ordinary tensor representation: for remaining
indices `r, r'` and a complete orthonormal contracted basis `t`,

```math
B_{r,r'} = \sum_t A_{r,t;r',t},
```

with composite indices arranged in the original factor order and without
requiring full matrix generation.

For fermions, partial trace would respect ordering, grading, and the actual
action including parity strings rather than merely removing traced-out labels
and re-embedding the original syntax. Supertrace is outside this proposal;
graded contraction would not alter ordinary trace semantics.

Syntactic references differ from nontrivial factors in the ordinary
representation (see
[ordinary representation of fermions](../design/composite-expression.md#112-ordinary-representation-of-fermions)).
For two modes, with local parity operator `P_0` and local annihilation operator
`a_1`, `c_1 = P_0 ⊗ a_1` gives:

```math
\operatorname{Tr}_0(c_1)=\operatorname{Tr}(P_0)a_1=0.
```

Treating mode 0 as an identity spectator and returning `2 a_1` would be
incorrect; the result is the zero operator on `H_1 → H_1`, as required by
ordinary partial trace. For spinful fermions, tracing out only the up mode
would use its internal factor, whereas tracing out a whole site would use both
factors.

Partial trace would preserve linearity and adjoints. Full trace on the
remaining space would equal the original full trace, and successive traces over
disjoint sets would agree with tracing their union.

## 2. Unimplemented scope and verification targets

Public APIs, delayed nodes, remaining-space construction, and evaluator
connections are unimplemented.

Verification upon implementation would cover empty, proper, and complete
contracted sets; linearity, adjoints, full-trace and embedding consistency,
disjoint successive contraction, spectator dimensions, and space retention for
zero and scalar results; internal-mode and whole-site spinful selections;
graded expressions against independent ordinary matrices; and invalid
references or subsystems.
