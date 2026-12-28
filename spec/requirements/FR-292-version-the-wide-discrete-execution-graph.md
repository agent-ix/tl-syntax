---
id: FR-292
title: "Admit the versioned wide discrete execution graph"
type: FR
relationships:
  - target: ix://agent-ix/tl-syntax/MRS-001
    type: implements
  - target: ix://agent-ix/tl-syntax/FR-010
    type: depends_on
---

# FR-292: Admit the versioned wide discrete execution graph

## Description

When a caller supplies execution input beyond an existing formula edition,
`tl-syntax` SHALL validate a borrowed `tl-syntax.discrete-graph/v1` graph whose
indices, profile, extent, count semantics, and operator data are represented
without narrowing a checked `u64` value into the existing `u32` wire graph.
The new view is an execution input, not a replacement wire edition, parser,
evaluator, or source-authority record.

## Inputs

- A borrowed graph edition tag and validated discrete profile identity.
- A closed extent or an open extent with an explicit lower origin.
- A root node, topologically ordered node rows, atom-slot rows, interval
  endpoints, and explicit counted-edge rules.
- A caller-owned scratch slice and node/work ceiling where validation needs
  them.

## Outputs

- A borrowed validated graph view that retains the supplied profile and node
  order and exposes the root, node/atom identities, and checked bounds.
- A typed refusal identifying an unknown edition/profile, invalid or stale
  index, non-topological ordering, unrepresentable extent, overflow, or
  exhausted caller limit.

## Behavior

The v1 view SHALL define one unambiguous node vocabulary for Boolean and
bounded discrete temporal operators and SHALL retain `u64` interval endpoints,
closed/open extent, explicit root, atom slots, and counted-edge metadata. The
v1 validator SHALL validate every child, root, atom slot, and interval
before returning a view. The validator SHALL use an explicit stack or an equivalent bounded
iterative walk and SHALL not allocate when invoked through the borrowed
default-feature API.

The graph SHALL treat atom slots as opaque caller identities. Structural equality,
equal propositions, equal text, or equal graph fragments SHALL NOT mint an
FSL claim, occurrence, binding, capture, or source span. Repeated uses remain
separate node occurrences unless the caller explicitly maps them to one atom
slot.

Existing formula-v1 and formula-v2 documents remain unchanged. An export to
either edition SHALL return a typed representability refusal when the graph
contains a value that edition cannot represent; it SHALL never truncate,
wrap, or silently select another profile.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-292-AC-1 | A well-formed graph in each admitted profile validates from borrowed input and preserves its exact root, topological node order, atom slots, interval endpoints, extent, and counted-edge data. | Test |
| FR-292-AC-2 | Missing, reordered, stale, out-of-range, cyclic, or non-topological references and unknown edition/profile identities return a typed refusal before a validated view is exposed. | Test |
| FR-292-AC-3 | Closed and open extents, `u32::MAX`, `u32::MAX + 1`, `u64::MAX`, and checked overflow cases are distinguished exactly; no u64 value is truncated into formula-v1 or formula-v2. | Test |
| FR-292-AC-4 | Graphs with 63, 64, and 65 atom slots and deeply nested valid nodes validate or refuse only at their supplied limits, without recursive stack growth or hidden allocation in the default borrowed API. | Test |
| FR-292-AC-5 | Distinct occurrences of a reused node remain distinct; changing atom-slot mapping changes only the stated slot identities, and no TL shape or structural equality asserts an FSL claim or source binding. | Test |
| FR-292-AC-6 | The default feature remains no_std, allocation-free, dependency-free, and unsafe-free for this view; owned and serde encodings remain behind their existing feature boundaries. | Test |

## Dependencies

This view extends the validated downstream graph boundary in
[FR-010](./FR-010-keep-derived-future-semantics-canonical-downstream.md) and
does not change the existing formula-v1 or formula-v2 editions.
