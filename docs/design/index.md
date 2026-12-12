# Index identity, issuance, and sharing

Updated: 2026-12-12

## 1. Scope and contract

An index identifies a Hilbert-space factor across spaces and placed expressions.
The caller supplies it before constructing the factor. Geometric sites are
positions, and basis-coordinate indices are numerical coordinates; neither is a
factor identity.

`syntaqs-core` accepts a generic index type `I` and validates identity,
placement, and space consistency. `syntaqs-basic` supplies UUID `Id128` and
string `Tag` types. `syntaqs-geometry` borrows caller-owned spaces; `Chain` has
neither an index type nor issuance helpers.

`syntaqs-core` uses stable index equality for factor identity. Tensor-space
constructors, binding, composite state evaluation, and operator queries that
resolve factor positions require `I: Ord`. Index ordering serves lookup and
duplicate detection; tensor order follows the space's children. Space and
expression handles share indices without requiring `Clone` on `I`.

## 2. Indices, local algebras, factors, and spaces

Spaces determine factor order and grouping; state/operator primitive types `S`
and `O` determine local algebra and dimensions; each operation selects its
basis. An index contributes only identity. `Id128` displays its UUID and `Tag`
displays its caller-supplied string.

| Object | Stored information and role |
| --- | --- |
| Index | Factor identity. |
| Placed local state/operator | Primitive types `S`/`O` and an index identifying its factor. |
| Basic factor (`Factor`) | An indexed Hilbert-space leaf, without a separate degree-of-freedom type. |
| Hilbert space | Basic indices, factor order, and ordinary/graded tensor structure. |

A degree of freedom is constructed as an indexed `HilbertSpace` leaf. Tensor
nodes combine existing spaces without changing or issuing indices, and
duplicate checks cover all leaves. Callers retain spaces for later subsystem
checks; subsystem extraction is not provided. See [Hilbert spaces](hilbert-space.md).

Different indices identify independent factors. Indices do not define local
algebra; `S`/`O` and capability implementations do. Space comparisons inspect
indices and order, while Rust's type system prevents mixing expressions with
different primitive or coefficient types (`S`, `O`, `C`). See
[primitive type contracts](local-structure.md#4-conditions-for-matching-local-structures).

One system uses the same `S`/`O` types at all factors. Separate systems may
choose different local algebras; [section 6](#6-local-algebra-correspondence-and-consistency)
defines that boundary.

## 3. Issuance, construction, and placement

Indices are issued independently without specifying local structure, then
supplied to factor construction.

```text
Issue an Index
    → Construct a HilbertSpace leaf with that Index
    → Use the leaf to compose spaces or place states and operators
```

Factor construction retains the supplied index. No constructor implicitly issues
one from local structure alone.

Explicit placement assigns an existing index to a local state or operator. The
expression retains `S`/`O` instead of obtaining them from `I`. An unplaced
expression on one factor receives a single index throughout; multi-factor
expressions place local pieces before composition.

Placement is distinct from binding to an ambient Hilbert space that may include
unacted-upon (spectator) factors. Placement does not determine that ambient
space, and binding alone does not infer each local expression's factor. Neither
factor construction nor placement implicitly issues indices.

Callers issue indices; `Chain` neither issues nor stores them. `Id128::default()`
issues a fresh index, whereas `Clone`/`Copy` duplicates the same identity.

Callers pass site-ordered spaces by borrow to geometry and model construction.
Space sharing and leaf enumeration need no index `Clone`. Model and tensor
constructors check all leaf duplicates using `Ord`; see [geometry](geometry.md).

## 4. Uniqueness assumptions

Index providers must assign distinct identities to independent factors within
and across runtimes. `Id128` uses seed-free UUID v4 generation, providing
practical uniqueness without central registration rather than a mathematical
collision guarantee (see [RFC 9562 §6.8](https://www.rfc-editor.org/rfc/rfc9562.html#section-6.8)).

`Tag` uses the whole string as identity, so independently constructed equal
names identify the same factor. Callers manage distinct names, including across
runtimes. `syntaqs-core` compares identities, not generation methods or naming
policies. Keeping UUID generation in `syntaqs-basic` avoids randomness
dependencies in `syntaqs-core`.

## 5. Reuse and shared references

Reusing a factor retains its index. Cloning handles, reusing constructed
factors, and placing expressions do not issue fresh identities. `HilbertSpace`
and expression handles provide immutable sharing.

| Operation | Index handling |
| --- | --- |
| Create an independent factor | Issue an index, then construct the factor. |
| Clone an existing factor handle | Retain identity. |
| Reuse an existing factor | Retain identity. |
| Place an expression on a factor | Use that factor's index. |

Intentional reuse differs from accidental issuance collisions. Adding
equal-index factors independently to one tensor product is a duplicate and is
rejected. Referencing the same factor multiple times across expressions or in
operator products on that factor is allowed.

## 6. Local algebra correspondence and consistency

No global registry fixes index-to-algebra associations. Construction is not
rejected by consulting whether an index was previously used with another
structure.

Expressions determine local rules through `S`/`O` and their capabilities. Spaces
retain indices, order, and tensor structure. This separation lets the same space
structure be used independently by different primitive-typed systems.

Composition, placement, and binding check:

- Space compatibility and subsystems through indices, order, unit/singleton identifications, and associativity of the same product kind.
- Duplicate basic indices in space and state tensor products.
- Existence of referenced factors, while `S`/`O`/`C` and evaluation capability bounds ensure compatible state/operator combinations.
- Operator products on the same factor remain allowed.

Spin-1/2 and custom-algebra expressions may independently use the same factor
structure; they cannot thereby combine their different primitive types into one
expression.

Validation occurs as early as available information permits. Checks that depend
on an ambient space or evaluation context occur when that context is supplied,
without global correspondence management.

## 7. Standard types and public APIs

`syntaqs-core` provides generic identity comparison via `Eq`, factor
construction via `HilbertSpace::factor(index)`, and placement via `at(&factor)`.
Shared leaf and expression handles avoid unnecessary copies of `I`.

`syntaqs_basic::index::Id128` is an opaque UUID v4 wrapper; `Id128::new()` and
`Default` delegate to `uuid::Uuid::new_v4` without seeds, including its behavior
when randomness is unavailable. `Clone` and `Copy` preserve identity; `Display`,
`Debug`, `Eq`, `Ord`, and `Hash` are provided. Use `HilbertSpace<Id128>` for a
UUID-indexed space.

`syntaqs_basic::index::Tag` is a named index backed by private string storage,
providing `new(impl Into<String>)`, `as_str()`, `From<String>`, and
`From<&str>`. `Clone`, `Debug`, `Eq`, `Hash`, and `Ord` follow the underlying
string. `Tag` provides no `Copy`, hidden UUID, or rename API. Use
`HilbertSpace<Tag>` for a name-indexed space.

Standalone `Id128` `Display`/`Debug` retains the complete UUID, and `Tag`
`Display` writes the name unchanged. Expression `Display` limits any index to
its first eight Unicode scalar values (`char`s), while `Debug` retains full
indices. Display collisions are allowed and never affect identity. Names are
not inferred from tensor ordering and require no position lookup. See
[expression formatting](expression-formatting.md).
