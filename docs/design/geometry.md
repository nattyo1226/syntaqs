# Geometry, site relations, and borrowing connections

Updated: 2026-12-12

## 1. Scope and responsibilities

Geometry describes sites; a relation selects groups of those sites; mapping
borrows the caller's data at the selected positions. These three responsibilities
let one geometry support multiple interactions and let the same relation work
with multiple geometries.

Public types live under `geometry`, `relation`, and `mapping`, with common items
in the prelude. Geometry depends on core for HilbertSpace connections and uses
`no_std + alloc`; core is independent of geometry.

| Type / trait | Responsibility |
| --- | --- |
| `Geometry` | Minimal common `num_sites()` contract. |
| `Chain` | Immutable site count and boundary. |
| `Relation<G>` | Enumerate groups of site numbers from adjacency, directions, boundaries, or other rules on G. |
| `SiteGroup<CAP>` | Fixed-capacity array with a used length; AsRef exposes only used entries. |
| `SiteMapper<G,T>` | Borrow geometry and site-ordered `&[T]`, validating their connection. |
| `MappedGroup<T,Group>` | Retain the original group and external sequence, enumerating `&T` in group order. |

`Chain::new(num_sites, boundary)` returns Self without validation errors, including zero sites. num_sites() and boundary() expose its data. It neither retains nor issues indices, Hilbert spaces, local algebras, or coefficients. Sites are positions in `0..num_sites()` without SiteId or ownership tokens.

Multiple relations may apply to one geometry, and a rule may support multiple geometries. The only common group bound is `AsRef<[usize]>`, allowing arrays, variable-length groups, stored slices, and custom center/direction metadata. Each relation defines order/repetition semantics; SiteGroup does not sort or deduplicate.

For `SiteGroup<CAP>`, `CAP` is storage capacity and the used length is the actual site count. `SiteGroup::new` rejects overflow as `SiteGroupError::CapacityExceeded { capacity, len }` without exposing unused slots. Groups need no heap allocation, but storage and move cost scale with capacity.

Standard implementations provide the common traits/connections and chain nearest-neighbor/consecutive selections. A square lattice exists only in [geometry_relations.rs](../../examples/src/bin/geometry_relations.rs); arbitrary support-set combinations are not standard relations. See [models](models.md) for model construction.

## 2. Relation enumeration and borrowing

`Relation<G>::groups(&geometry)` validates settings and returns either its
associated Error or a lazy group iterator. The error type needs no universal
Debug, Display, or Error bound. Generic associated types allow groups to borrow
stored data from the relation or geometry; an ordinary iterator cannot lend a
reusable mutable generation buffer.

| Chain relation | Enumeration |
| --- | --- |
| `NearestNeighbors` | Unique undirected `[i,j]` with i<j, lexicographically ordered. No edges for zero/one site; one edge for two sites with either boundary. |
| `Consecutive<K>` | Ordered K-site placements preserving roles; open starts `0..=N-K`, periodic starts `0..N` and wraps. |

`Consecutive<0>` returns `ConsecutiveError::ZeroLength`; `K > N` yields no placements, and `K = 1` yields every site once. `Consecutive<K>` neither sorts placements nor merges rotations sharing a support. With two periodic sites, `Consecutive<2>` returns `[0, 1]` and `[1, 0]`, unlike the single nearest-neighbor edge. `NearestNeighbors` uses `Infallible` on `Chain`.

`N = 0` with `K >= 1` yields nothing, and `K > N` never repeats sites to fill a placement; index wrapping avoids arithmetic overflow and modulo zero. For `N = 5`, `K = 3`:

```text
open:     [0,1,2], [1,2,3], [2,3,4]
periodic: [0,1,2], [1,2,3], [2,3,4], [3,4,0], [4,0,1]
```

Positions correspond to local-operator roles. Equal rotated supports are not merged, since `X_i Z_j X_k` has a distinct middle role and graded products may change signs. Models decide deduplication based on interaction symmetries.

The following sketch assumes caller-owned `site_spaces`, with one space per
site. It applies two relations to the same mapping:

```rust,ignore
use syntaqs_geometry::{geometry::Boundary, geometry::chain::Chain, relation::consecutive::Consecutive, relation::nearest_neighbor::NearestNeighbors, mapping::SiteMapper};
let chain = Chain::new(4, Boundary::Open);
let mapper = SiteMapper::new(&chain, &site_spaces)?;
for group in mapper.groups(&Consecutive::<3>)? {
    let group = group?;
    for leaves in group.leaves_cartesian() {
        // Select one leaf per Site and use existing core placement and products.
    }
}
for group in mapper.groups(&NearestNeighbors)? {
    let group = group?;
    // Apply another Relation to the same geometry and external sequence.
}
```

`SiteMapper::new` checks exact sequence length before applying relations, even for empty enumeration. Mismatch is `MappingError::SiteCountMismatch { expected, actual }`. The outer `groups()` `Result` has `R::Error`, while each mapped group is `Result<MappedGroup<...>, MappingError>`. Site ranges are validated lazily when each group is consumed, returning `SiteOutOfRange { site, num_sites }` without eagerly collecting all groups or rolling back earlier results.

Geometry site counts and meanings must remain stable while borrowed. Equal lengths cannot verify that caller-intended coordinates match sequence order.

`MappedGroup::iter()` borrows in group order, `get(position)` uses group position, and `source()` retains the typed source group, including center/direction information accessible through custom extensions. Connection needs no element or index `Clone` or `Eq`; spaces and models validate duplicate indices.

## 3. Spaces and local factors

Each element of `&[HilbertSpace<I>]` (see [Hilbert spaces](hilbert-space.md)) is one site, whether a leaf, multiple leaves, nesting, singleton tensor, or empty space. Callers can share existing handles without index cloning or reissuance.

`SiteMapper::from_space(&geometry, &space)` reads the stored top-level partition: a leaf is one site, an empty tensor zero sites, `Tensor([unit])` one empty site, and a singleton tensor one site. Site count does not come from total leaves; local grouping remains intact.

For a chain of site spaces, `mapper.nearest_neighbor_leaf_pairs()` yields
borrowed pairs in `NearestNeighbors` order. Within each edge it visits the
Cartesian product in tensor order, right leaf fastest. Empty sites keep
their positions and contribute no pairs. This operation uses the mapper's
validated site count and needs no equality or cloning on indices.

`MappedGroup` for `HilbertSpace` provides:

| Method | Result for `[A⊗B, C⊗D]` |
| --- | --- |
| `leaves_cartesian()` | `[A, C], [A, D], [B, C], [B, D]` |
| `leaves_zip()` | `[A, C], [B, D]` |
| `combine_leaves(FnOnce)` | Custom combination of each site's `Vec<Leaves>` into an iterator. |

The same API handles arbitrary group arity without per-arity tuple traits; the standard methods are built on `combine_leaves`. Cartesian order varies the first site slowest and caches read leaf references for replay without eagerly generating results or cloning `Leaves` or indices. Zip stops at the shortest stream; both preserve within-site tensor order.

`combine_leaves` passes `Vec<syntaqs_core::space::Leaves<'s, I>>` once to `FnOnce` and returns its iterator unchanged. Item types are unrestricted, without a selection trait. Fully consuming a Cartesian product caches references proportional to the sum of input leaf counts.

An empty site produces no rows without closing gaps. A zero-site group yields one empty row for both methods. One site yields its leaves individually. Custom combiners own their ordering and mapping contract.

Site order and an independently existing ambient factor order are distinct. Connections neither reorder spaces, states, or matrices nor construct tensors. Callers select ambient spaces, axes, and normalization; core handles placement, multiplication, and binding. Selecting one leaf per site differs from enumerating all Pauli assignments across leaves.

[`ExpressionFactory::operator_product_from`](expression-construction.md#1-type-selection-placement-and-collection)
accepts any number of `(primitive, &factor)` assignments, and
`try_operator_product` accepts any number of fallible operands. Relations need
no per-arity constructor or geometry-specific evaluator, and enumeration and
mapping require no evaluation capabilities.

Exhaustive support enumeration (such as all Pauli strings up to `K` sites) is
outside the standard `Relation` API and is handled by caller-side iterators or
custom combiners; see [pauli_strings.rs](../../examples/src/bin/pauli_strings.rs)
for a single-spin-per-site example.

## 4. Verification

Verification covers zero-, one-, two-, and larger open and periodic chains,
length mismatches, non-`Clone`/non-`Eq` elements, borrowing identity,
nested/empty/variable-length spaces, Cartesian and zip order, top-level
partitions and `new`/`from_space` agreement, three- and four-site placements,
custom errors and role metadata, and lazy range checks.

Numerical model conventions and verification belong in [models](models.md).

### 4.1. Tests and examples

| Coverage | Test / example |
| --- | --- |
| Neighbor/many-site enumeration, capacities, borrowed stored groups, custom errors, lazy ranges | [geometry.rs](../../crates/syntaqs-geometry/tests/geometry.rs) |
| Wrapping arithmetic at maximum site count | [consecutive.rs unit tests](../../crates/syntaqs-geometry/src/relation/consecutive.rs) |
| Nested/multiple leaves, variable groups, empty/exhausted streams, borrowing, FnOnce, top-level interpretation | [space.rs](../../crates/syntaqs-geometry/tests/space.rs) |
| Three-/four-site Pauli placements, 37 strings, periodic fermion products versus manual/independent matrices | [geometry_relations.rs](../../examples/tests/geometry_relations.rs) |
| Multiple relations/geometries, directional groups, center metadata, variable neighborhoods, minimal bounds | [geometry_relations example](../../examples/src/bin/geometry_relations.rs) |
| Support iterators, Pauli normalization, independent matrices | [pauli_strings example](../../examples/src/bin/pauli_strings.rs) |

Examples are workspace binaries; see their [README](../../examples/README.md) for commands and features.
