# Documentation guide

Updated: 2026-12-12

Use this guide to locate current specifications or choose a home for new
documentation. Read [requirements](requirements.md) for accepted scope and
[architecture](architecture.md) for component responsibilities, then follow the
feature links below for APIs and mathematical contracts.

These documents describe the current checkout. For an installed release, use
[the selected version tag's documentation](installation.md).

## 1. Document responsibilities

| Document | Contents |
| --- | --- |
| [installation](installation.md) | Version-tagged dependencies, release documentation, and optional crates/features. |
| [requirements](requirements.md) | Accepted purpose, scope, and functional and non-functional requirements. |
| [architecture](architecture.md) | System overview, crate responsibilities, dependency direction, and module layout. |
| [future-work](future-work.md) | Deferred investigations and unadopted proposals. Substantial proposals live in `future-work/`. |
| `design/` | Current feature APIs, mathematical contracts, constraints, and shared verification procedures (`design/verification.md`). |
| `decisions/` | Consequential design decisions, rationale, and reference baselines. |
| `plans/` | Temporary plans and progress records for active multi-stage development tasks. |

Keep detailed current specifications in `design/` and link to them from
requirements and architecture rather than duplicating them. Unimplemented
proposals belong in `future-work.md` and `future-work/`.

Create a plan in `plans/<task>/` when work benefits from multiple stages,
especially investigation or design before implementation; straightforward
changes need no plan. A plan's README states its objective, scope, stages,
progress, and completion criteria. Once the work is complete and merged, move
durable specifications into permanent documents, update incoming references,
and remove the completed plan. Create `plans/` only when needed.

## 2. Feature details

| Feature | Document |
| --- | --- |
| Local algebras, primitives, and grading capabilities | [local-structure](design/local-structure.md) |
| Coefficient types, numeric capabilities, zero, and approximate comparison | [numerics](design/numerics.md) |
| Factor identity and standard indices | [index](design/index.md) |
| Spaces, factor order, grouping, and compatibility | [hilbert-space](design/hilbert-space.md) |
| Type selection, expression construction, and fallible collection | [expression-construction](design/expression-construction.md) |
| Local expressions and evaluation | [primitive-expression](design/primitive-expression.md) |
| Composite expressions, placement, binding, and ordinary/graded evaluation | [composite-expression](design/composite-expression.md) |
| Norms, normalization, and normalized expectations | [normalization](design/normalization.md) |
| Basis expansion, coordinates, and enumeration | [basis](design/basis.md) |
| Expression formatting | [expression-formatting](design/expression-formatting.md) |
| Geometry, relations, and site connections | [geometry](design/geometry.md) |
| Spin and Hubbard model construction | [models](design/models.md) |
| Export to numerical containers | [export](design/export.md) |
| Operator families, HS projection, Lie representations, and center/simple-ideal decomposition | [lie](design/lie.md) |
| Verification structure and commands | [verification](design/verification.md) |

## 3. Language and maintenance

Write all documents under `docs/` in English, including requirements, architecture, future work, designs, and temporary plans. This applies to headings, tables, and explanatory comments in code examples as well as prose. Keep mathematical notation and API names consistent with the implementation.

Organize explanations around the reader's task: introduce responsibilities
before internals and define notation and conditions before using them. Use prose
for reasoning, tables for comparisons, and examples to explain subtle contracts.
Link to a canonical definition rather than repeating its full specification.

When moving documents or changing headings, update incoming repository links,
including heading anchors. Check local links and code fences, and keep examples
consistent with current public APIs. Feature-specific verification targets stay
with their designs; common commands, test placement, and CI coverage belong in
[verification](design/verification.md). Dated execution logs and implementation
progress belong only in active plans.

## 4. Presentation order

Present project crates from shared foundations to concrete local algebras, following the [architecture crate table](architecture.md#2-crates-and-responsibilities): `syntaqs-core`, `syntaqs-basic`, `syntaqs-geometry`, `syntaqs-normalize`, `syntaqs-export`, `syntaqs-lie`, `syntaqs-spin-half`, `syntaqs-spin-one`, and `syntaqs-fermion`.

Use this relative order in the root README crate list and dependency examples, workspace members, and every Cargo.toml dependency section. Workspace members list `examples` and `tests` after the library crates. The dependency convention applies to `[workspace.dependencies]`, `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]`, and target-specific dependency sections in all packages, including examples and tests.

Within each dependency section, list project crates first, then external dependencies by role:

| Role | Current dependency |
| --- | --- |
| Identifiers | `uuid` |
| Error handling | `thiserror` |
| Numeric traits | `num-traits` |
| Complex coefficients | `num-complex` |
| Dense numerical containers | `ndarray` |
| Sparse numerical containers | `sprs` |

Place additional dependencies according to their responsibilities rather than alphabetically. Separate responsibility groups with blank lines and label the external groups in the workspace dependency table. Ordering changes preserve dependency sections, versions, features, optional flags, and paths.
