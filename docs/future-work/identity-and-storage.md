# Storage, restoration, and index reassignment

Updated: 2026-12-12

Restoring an object and creating an independent copy require opposite identity
choices: restoration preserves factor indices, while an independent copy
reassigns them consistently. The operations below are unimplemented proposals;
[current index rules](../design/index.md) already define issuance and sharing.

| Proposed operation | Proposed index handling |
| --- | --- |
| Restore a stored object | Retain original indices and references, restoring a description of the same factors. |
| Create an independent system from stored data | Issue fresh indices and consistently reassign space, state, and operator references. |
| Combine objects from multiple runtimes | Match factors by index and validate local structures and spaces. |

## 1. Restoring the same factors

Under this proposal, restoration would not issue new indices: repeated
restoration of the same data would produce the same indices. Separate memory
objects would describe the same factors without requiring shared ownership or
restoration to the same memory object.

Adding two restored copies as independent factors in one space or state tensor
product would fail for duplicate basic indices, while multiple references to
the same factor would remain allowed.

## 2. Creating an independent system

An independent copy would map old indices to fresh ones: every reference to one
old index would receive the same new index, and different old indices would
receive different new indices. That map would be applied to spaces, states, and
operators together, preserving local structure, factor order, and tensor
structure.

## 3. Combining runtimes

Equal indices denote the same factor even across runtimes. Index equality alone
does not imply space compatibility; composition would apply the existing
[index and expression consistency checks](../design/index.md#6-local-algebra-correspondence-and-consistency),
with primitive and coefficient types (`S`, `O`, `C`) and operation bounds
rejecting incompatible expression types without introducing a global
index-to-structure registry.

Different indices would not be matched automatically merely because dimensions
or physical meanings agree, nor silently changed to avoid duplicates during
composition; explicit reassignment would be used when independence is intended.

For tensor-network backends, processing internal computational bonds would not
implicitly modify syntaqs indices; a separate mapping between physical factors
and computational legs would be needed (see
[external connections](external-connections.md)).

Storage formats, public APIs, and index reassignment are unimplemented and
would be designed independently of
[parallel evaluation](evaluation-improvements.md#4-expression-management-and-reuse).
