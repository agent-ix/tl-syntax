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
The graph SHALL also carry the host's prepared formula identity and explicit
subformula equivalence labels. The new view is an execution input, not a
replacement wire edition, parser, evaluator, or source-authority record.

## Inputs

- A borrowed graph edition tag and profile identifier, validated by the graph
  constructor.
- A closed extent or an open extent with an explicit lower origin.
- A root node, topologically ordered node rows, atom-slot rows, and interval
  endpoints, including an optional upper interval endpoint.
- A caller-owned prepared formula identity and one opaque subformula identity
  per node row. These identify immutable prepared structure across bindings;
  they are distinct from occurrence rows, atom slots, and FSL owner identities.
- A caller-owned scratch slice and node/work ceiling where validation needs
  them.

## Outputs

- A borrowed validated graph view that retains the supplied profile, occurrence
  order, prepared formula identity, subformula identities, atom-slot mapping,
  root, and checked bounds.
- A typed refusal identifying an unknown edition/profile, invalid or stale
  index, non-topological ordering, unrepresentable extent, overflow, or
  exhausted caller limit.

## Behavior

The v1 view SHALL define one unambiguous node vocabulary for Boolean and
bounded discrete temporal operators and SHALL retain `u64` interval endpoints,
closed/open extent, explicit root, and atom slots. An absent upper interval
endpoint means the interval is open above; it is distinct from a closed
`u64::MAX` endpoint. The internal mixed-finite profile admits both temporal
directions without claiming correspondence to an existing wire edition or FSL
owner profile. The v1 validator SHALL validate every child, root, atom slot,
and interval before returning a view. The validator SHALL use an explicit
stack or an equivalent bounded iterative walk and SHALL not allocate when
invoked through the borrowed default-feature API. Counted-position bits belong
to arriving observation edges in the prepared execution plan (FR-043), not to
formula AST child edges.

The graph SHALL treat atom slots as opaque caller identities. Structural equality,
equal propositions, equal text, or equal graph fragments SHALL NOT mint an
FSL claim, occurrence, binding, capture, or source span. Repeated uses SHALL
remain distinct node occurrences even when the host maps them to one atom slot.
The prepared formula and subformula identities SHALL likewise remain
opaque host identities: equal identity labels permit reuse of the corresponding
immutable prepared structure only within the caller's identity scope. They do
not merge occurrence rows, authorize an FSL read, or establish semantic
equivalence by themselves. The graph validator checks identity-table shape and
references but does not repeatedly rescan formula structure to discover
equivalence. The public borrowed view SHALL name the opaque tokens
`PreparedFormulaIdentity` and `PreparedSubformulaIdentity`. The `tl-syntax`
borrowed view SHALL expose the occurrence index and subformula identity as
separate fields on every node row.
FSL's prepared-identity registry is responsible for assigning the same formula
identity only to the same canonical owner graph and profile; TL preserves and
uses those tokens without treating them as proof of owner authority. Diagnostic
source spans remain outside the wide graph and are omitted by edition projection.

Existing formula-v1 and formula-v2 documents remain unchanged. An export to
either edition SHALL return a typed representability refusal when the graph
contains a value that edition cannot represent; it SHALL never truncate,
wrap, or silently select another profile. The `alloc`-gated projection SHALL
also semantically round-trip representable formula-v1, formula-v2, and
unbounded-v1 documents through the wide view. Import requires explicit caller-supplied
prepared formula, per-row subformula, atom-slot, and extent metadata; TL SHALL
not infer those identities from structural equality. Export uses retained
source proposition identities where supplied, otherwise dense slot ordinals,
and explicitly omits source spans, host identity, and extent metadata from
legacy documents.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-292-AC-1 | A well-formed graph in each admitted profile validates from borrowed input and preserves its exact root, topological node order, atom slots, interval endpoints, and extent. | Test |
| FR-292-AC-2 | Missing, reordered, stale, out-of-range, cyclic, or non-topological references and unknown edition/profile identities return a typed refusal before a validated view is exposed. | Test |
| FR-292-AC-3 | Closed and open extents and intervals, `u32::MAX`, `u32::MAX + 1`, `u64::MAX`, and checked overflow cases are distinguished exactly; no u64 value is truncated into formula-v1 or formula-v2. | Test |
| FR-292-AC-4 | Graphs with 63, 64, and 65 atom slots and deeply nested valid nodes validate or refuse only at their supplied limits, without recursive stack growth or hidden allocation in the default borrowed API. | Test |
| FR-292-AC-5 | Distinct occurrence rows remain distinct while caller-supplied equal subformula identities and atom-slot mappings are preserved exactly for preparation-time sharing; changing either mapping changes only that opaque mapping, and no TL shape or structural equality asserts an FSL claim or source binding. | Test |
| FR-292-AC-6 | Prepared formula and subformula identities survive validation unchanged; out-of-order occurrence rows, malformed child references, and unknown profile identities are refused. Source/package identity equality is verified at the shared construction boundary in IT-020. | Test |
| FR-292-AC-7 | The default feature remains no_std, allocation-free, dependency-free, and unsafe-free for this view; owned and serde encodings remain behind their existing feature boundaries. | Test |

## Dependencies

This view extends the validated downstream graph boundary in
[FR-010](./FR-010-keep-derived-future-semantics-canonical-downstream.md) and
does not change the existing formula-v1 or formula-v2 editions.
