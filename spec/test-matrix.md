---
id: TM-001
title: tl-syntax v0.1 test matrix
type: TestMatrix
relationships:
  - target: ix://agent-ix/tl-syntax/MRS-001
    type: covers
---

# tl-syntax v0.1 Test Matrix

## Functional Requirement Coverage

| Functional Req | Acceptance Criteria | Test Cases | Status |
|---|---|---|---|
| FR-001 | FR-001-AC-1, FR-001-AC-2 | TC-001, TC-002 | ✅ covered |
| FR-002 | FR-002-AC-1, FR-002-AC-2, FR-002-AC-3 | TC-003, TC-004, TC-005 | ✅ covered |
| FR-003 | FR-003-AC-1, FR-003-AC-2, FR-003-AC-3, FR-003-AC-4 | TC-006, TC-007, TC-008, TC-037 | ✅ covered |
| FR-004 | FR-004-AC-1, FR-004-AC-2, FR-004-AC-3, FR-004-AC-4, FR-004-AC-5 | TC-009, TC-010, TC-011, TC-017, TC-020, TC-036 | ✅ covered |
| FR-005 | FR-005-AC-1, FR-005-AC-2, FR-005-AC-3 | TC-012, TC-013, TC-014 | ✅ covered |
| FR-007 | FR-007-AC-1, FR-007-AC-2, FR-007-AC-3, FR-007-AC-4, FR-007-AC-5 | TC-027, TC-028, TC-029, TC-030, TC-031, TC-032 | ✅ covered |
| FR-014 | FR-014-AC-1 through FR-014-AC-5 | TC-075 | ✅ covered |
| FR-292 | FR-292-AC-1 through FR-292-AC-7 | TC-076, TC-077, TC-078, TC-079, TC-080 | 🟡 partial |

## Stakeholder Requirement Coverage

| Stakeholder Req | Trace to US/FR | Test/Validation | Status |
|---|---|---|---|
| StR-001 | StR-001-VC-1, StR-001-VC-2 | TC-015, TC-019 | ✅ covered |
| StR-002 | StR-002-VC-1, StR-002-VC-2 | TC-008, TC-014 | ✅ covered |
| StR-003 | StR-003-VC-1, StR-003-VC-2 | TC-028, TC-030, TC-031 | ✅ covered |

## Non-Functional Requirement Coverage

| Non-Functional Req | Verification Method | Evidence/Test Cases | Status |
|---|---|---|---|
| NFR-001 | NFR-001-AC-1, NFR-001-AC-2 | TC-015, TC-019, TC-033 | ✅ covered |
| NFR-002 | NFR-002-AC-1, NFR-002-AC-2, NFR-002-AC-5 | TC-005, TC-014, TC-027, TC-031 | ✅ covered |

## Test Case Summary

| Test ID | Title | Type | Priority | Traces To | Status |
|---|---|---|---|---|---|
| TC-001 | Accept valid inclusive intervals | Unit | P0 | FR-001-AC-1 | ✅ implemented |
| TC-002 | Reject inverted intervals | Unit | P0 | FR-001-AC-2 | ✅ implemented |
| TC-003 | Validate complete node vocabulary | Unit | P0 | FR-002-AC-1 | ✅ implemented |
| TC-004 | Reject invalid graph references | Unit | P0 | FR-002-AC-2 | ✅ implemented |
| TC-005 | Preserve deterministic ordering | Unit | P1 | FR-002-AC-3, NFR-002-AC-1 | ✅ implemented |
| TC-006 | Validate and order identities and spans | Unit | P1 | FR-003-AC-1 | ✅ implemented |
| TC-007 | Preserve stable profile wire names | Unit | P0 | FR-003-AC-2 | ✅ implemented |
| TC-008 | Require formula profile field | Integration | P0 | FR-003-AC-3, StR-002-VC-1 | ✅ implemented |
| TC-009 | Round-trip owned documents | Integration | P0 | FR-004-AC-1 | ✅ implemented |
| TC-010 | Reject unknown wire versions | Integration | P0 | FR-004-AC-2 | ✅ implemented |
| TC-011 | Reject malformed owned documents | Integration | P0 | FR-004-AC-3 | ✅ implemented |
| TC-012 | Cover required corpus classes | Integration | P0 | FR-005-AC-1 | ✅ implemented |
| TC-013 | Enforce declared fixture validity | Integration | P0 | FR-005-AC-2 | ✅ implemented |
| TC-014 | Verify checked-in corpus determinism | Integration | P1 | FR-005-AC-3, NFR-002-AC-2, StR-002-VC-2 | ✅ implemented |
| TC-015 | Compile the allocation-free API | Compile | P0 | NFR-001-AC-1, NFR-001-AC-2, StR-001-VC-1, StR-001-VC-2 | ✅ implemented |
| TC-017 | Round-trip every supported node wire variant and tag | Integration | P0 | FR-004-AC-1 | ✅ implemented |
| TC-019 | Execute the no-std feature matrix and empty-default-dependency gate | Integration | P0 | NFR-001-AC-1, NFR-001-AC-2, StR-001-VC-1 | ✅ implemented |
| TC-020 | Bound formula node allocation during wire decoding and owned construction | Integration | P0 | FR-004-AC-1, FR-004-AC-4 | ✅ implemented |
| TC-027 | Validate and deterministically order every supported bounded signal domain | Property | P0 | FR-007-AC-1, NFR-002-AC-5 | ✅ implemented |
| TC-028 | Round-trip borrowed and owned signal catalogs with distinct signal/proposition identities | Integration | P0 | FR-007-AC-1, StR-003-VC-1 | ✅ implemented |
| TC-029 | Reject every malformed catalog, bound, direct binding, and resource-limit boundary | Property | P0 | FR-007-AC-2 | ✅ implemented |
| TC-030 | Bind every formula proposition occurrence in node order through already-validated Boolean signals and reject the first missing occurrence | Integration | P0 | FR-007-AC-3, StR-003-VC-1 | ✅ implemented |
| TC-031 | Preserve complete requirement context, explicit consumer absence, and reject partial or malformed present wire forms | Integration | P0 | FR-007-AC-4, StR-003-VC-2, NFR-002-AC-5 | ✅ implemented |
| TC-032 | Preserve the exact closed formula-v1 and proposition-map-v1 wire contracts; discharged by the existing compatibility snapshot tests | Snapshot | P0 | FR-007-AC-5 | ✅ implemented |
| TC-033 | Compile borrowed signal and source-context APIs across the no-default/alloc/serde matrix | Compile | P0 | NFR-001-AC-1, NFR-001-AC-2 | ✅ implemented |
| TC-036 | Decode arbitrary supplied bytes through both public versioned document boundaries without unwinding | Fuzz | P1 | FR-004-AC-5 | ✅ implemented |
| TC-037 | Exclude diagnostic source spans from semantic identity and serialization | Integration | P0 | FR-003-AC-4 | ✅ implemented |
| TC-075 | Strict-read and compatibility-check every syntax owner artifact | Integration | P0 | FR-014-AC-1, FR-014-AC-2, FR-014-AC-3, FR-014-AC-4, FR-014-AC-5 | ✅ implemented in `tests/strict_syntax_artifacts.rs` |
| TC-076 | Preserve wide graph roots, node order, extents, intervals and prepared identities | Integration | P0 | FR-292-AC-1, FR-292-AC-3, FR-292-AC-5, FR-292-AC-6 | ✅ implemented in `tests/discrete_graph.rs` |
| TC-077 | Refuse unsupported edition/profile identities, stale references and exhausted limits | Integration | P0 | FR-292-AC-2, FR-292-AC-6 | ✅ implemented in `tests/discrete_graph.rs` |
| TC-078 | Validate 63/64/65 slots and deep graphs without recursive traversal | Integration | P0 | FR-292-AC-4, FR-292-AC-7 | ✅ implemented in `tests/discrete_graph.rs` |
| TC-079 | Preserve mixed finite and open-upper bounds and refuse unrepresentable legacy exports | Integration | P0 | FR-292-AC-1, FR-292-AC-3, FR-292-AC-7 | ✅ implemented in `tests/discrete_graph.rs` (default and alloc runs) |
| TC-080 | Lift and re-export v1, v2 and unbounded formula editions with explicit host metadata | Integration | P0 | FR-292-AC-3, FR-292-AC-5, FR-292-AC-6 | ✅ implemented in `tests/discrete_graph.rs` (alloc run) |
