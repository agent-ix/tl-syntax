use tl_syntax::{
    AtomSlotIdentity, DiscreteAtomSlot, DiscreteExtent, DiscreteGraphError, DiscreteGraphInput,
    DiscreteGraphLimits, DiscreteGraphView, DiscreteInterval, DiscreteNode, DiscreteNodeKind,
    DiscreteProfile, PreparedFormulaIdentity, PreparedSubformulaIdentity, DISCRETE_GRAPH_V1,
};

fn limits() -> DiscreteGraphLimits {
    DiscreteGraphLimits {
        max_nodes: 32,
        max_atom_slots: 65,
        max_work: 128,
    }
}

fn row(occurrence_index: u64, subformula: u64, kind: DiscreteNodeKind) -> DiscreteNode {
    DiscreteNode {
        occurrence_index,
        subformula: PreparedSubformulaIdentity::new(subformula),
        kind,
    }
}

fn atom_slot(value: u64) -> DiscreteAtomSlot {
    DiscreteAtomSlot::new(AtomSlotIdentity::new(value))
}

#[test]
// Trace: FR-292-AC-1, FR-292-AC-3, FR-292-AC-5, FR-292-AC-6
fn borrowed_graph_preserves_wide_bounds_and_host_identities() {
    let nodes = [
        row(0, 9, DiscreteNodeKind::Atom { slot: 0 }),
        row(
            1,
            9,
            DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: u32::MAX as u64 + 1,
                    end: Some(u64::MAX),
                },
                operand: 0,
            },
        ),
    ];
    let atom_slots = [atom_slot(u64::MAX)];
    let view = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Closed { last: u64::MAX },
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(u64::MAX),
            nodes: &nodes,
            atom_slots: &atom_slots,
        },
        limits(),
    )
    .expect("well-formed graph validates");

    assert_eq!(view.root(), 1);
    assert_eq!(view.extent(), DiscreteExtent::Closed { last: u64::MAX });
    assert_eq!(view.prepared_formula().value(), u64::MAX);
    assert_eq!(view.atom_slots(), &atom_slots);
    assert_eq!(view.nodes(), &nodes);
    assert_eq!(view.nodes()[0].subformula, view.nodes()[1].subformula);
    assert_eq!(
        view.nodes()[1].kind,
        DiscreteNodeKind::Future {
            interval: DiscreteInterval {
                start: u32::MAX as u64 + 1,
                end: Some(u64::MAX),
            },
            operand: 0,
        }
    );
}

#[test]
// Trace: FR-292-AC-5, FR-292-AC-6
fn repeated_atoms_keep_distinct_occurrences_when_the_slot_is_shared_or_remapped() {
    let slots = [atom_slot(10), atom_slot(20)];
    let shared_nodes = [
        row(0, 7, DiscreteNodeKind::Atom { slot: 0 }),
        row(1, 7, DiscreteNodeKind::Atom { slot: 0 }),
        row(2, 8, DiscreteNodeKind::And { left: 0, right: 1 }),
    ];
    let shared = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Closed { last: 0 },
            root: 2,
            prepared_formula: PreparedFormulaIdentity::new(9),
            nodes: &shared_nodes,
            atom_slots: &slots,
        },
        limits(),
    )
    .expect("shared slot graph validates");
    assert_eq!(shared.nodes()[0].occurrence_index, 0);
    assert_eq!(shared.nodes()[1].occurrence_index, 1);
    assert_eq!(shared.nodes()[0].subformula, shared.nodes()[1].subformula);

    let remapped_nodes = [
        shared_nodes[0],
        row(1, 22, DiscreteNodeKind::Atom { slot: 1 }),
        shared_nodes[2],
    ];
    let remapped = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Closed { last: 0 },
            root: 2,
            prepared_formula: PreparedFormulaIdentity::new(9),
            nodes: &remapped_nodes,
            atom_slots: &slots,
        },
        limits(),
    )
    .expect("remapped slot graph validates");
    assert_eq!(remapped.nodes()[0].occurrence_index, 0);
    assert_eq!(remapped.nodes()[1].occurrence_index, 1);
    assert_ne!(
        remapped.nodes()[0].subformula,
        remapped.nodes()[1].subformula
    );
    assert_eq!(remapped.nodes()[1].kind, DiscreteNodeKind::Atom { slot: 1 });
}

#[test]
// Trace: FR-292-AC-2, FR-292-AC-5, FR-292-AC-6
fn graph_rejects_stale_order_and_non_topological_references() {
    let wrong_order = [row(1, 7, DiscreteNodeKind::True)];
    let input = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        profile: DiscreteProfile::ClosedTraceV1.as_str(),
        extent: DiscreteExtent::Open { origin: 0 },
        root: 0,
        prepared_formula: PreparedFormulaIdentity::new(4),
        nodes: &wrong_order,
        atom_slots: &[],
    };
    assert_eq!(
        DiscreteGraphView::new(input, limits()),
        Err(DiscreteGraphError::OccurrenceOrder {
            row: 0,
            occurrence: 1,
        })
    );

    let forward_reference = [row(0, 3, DiscreteNodeKind::Not { operand: 0 })];
    let input = DiscreteGraphInput {
        nodes: &forward_reference,
        ..input
    };
    assert_eq!(
        DiscreteGraphView::new(input, limits()),
        Err(DiscreteGraphError::OperandNotPreceding {
            node: 0,
            operand: 0,
        })
    );
}

#[test]
// Trace: FR-292-AC-2, FR-292-AC-3, FR-292-AC-4
fn graph_checks_edition_intervals_slots_and_caller_limits() {
    let valid = [row(0, 0, DiscreteNodeKind::True)];
    let base = DiscreteGraphInput {
        edition: "tl-syntax.discrete-graph/v2",
        profile: DiscreteProfile::ClosedTraceV1.as_str(),
        extent: DiscreteExtent::Closed { last: u64::MAX },
        root: 0,
        prepared_formula: PreparedFormulaIdentity::new(1),
        nodes: &valid,
        atom_slots: &[],
    };
    assert_eq!(
        DiscreteGraphView::new(base, limits()),
        Err(DiscreteGraphError::UnknownEdition)
    );

    let unknown_profile = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        profile: "mltl.unrecognized/v1",
        ..base
    };
    assert_eq!(
        DiscreteGraphView::new(unknown_profile, limits()),
        Err(DiscreteGraphError::UnknownProfile)
    );

    let invalid_interval = [row(
        0,
        0,
        DiscreteNodeKind::Future {
            interval: DiscreteInterval {
                start: u64::MAX,
                end: Some(0),
            },
            operand: 0,
        },
    )];
    let input = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        nodes: &invalid_interval,
        ..base
    };
    assert!(matches!(
        DiscreteGraphView::new(input, limits()),
        Err(DiscreteGraphError::InvertedInterval { .. })
    ));

    let input = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        ..base
    };
    let constrained = DiscreteGraphLimits {
        max_nodes: 0,
        ..limits()
    };
    assert_eq!(
        DiscreteGraphView::new(input, constrained),
        Err(DiscreteGraphError::NodeLimitExceeded { count: 1, limit: 0 })
    );
}

#[test]
// Trace: FR-292-AC-4, FR-292-AC-5
fn graph_keeps_sixty_five_distinct_atom_slots_with_bounded_iterative_validation() {
    for slot_count in [63_u64, 64, 65] {
        let atom_slots = (0..slot_count).map(atom_slot).collect::<Vec<_>>();
        let nodes = (0..slot_count)
            .map(|index| row(index, 7, DiscreteNodeKind::Atom { slot: index }))
            .collect::<Vec<_>>();
        let input = DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Open { origin: u64::MAX },
            root: slot_count - 1,
            prepared_formula: PreparedFormulaIdentity::new(3),
            nodes: &nodes,
            atom_slots: &atom_slots,
        };
        let wide_limits = DiscreteGraphLimits {
            max_nodes: 65,
            max_work: 200,
            ..limits()
        };
        let view = DiscreteGraphView::new(input, wide_limits)
            .expect("63, 64 and 65 rows fit caller limits");
        assert_eq!(
            view.nodes().len(),
            usize::try_from(slot_count).expect("small count")
        );
        assert_eq!(
            view.atom_slots().len(),
            usize::try_from(slot_count).expect("small count")
        );
        assert_eq!(
            view.nodes()[view.nodes().len() - 1].occurrence_index,
            slot_count - 1
        );

        if slot_count == 65 {
            let short_work = DiscreteGraphLimits {
                max_work: 64,
                ..wide_limits
            };
            assert_eq!(
                DiscreteGraphView::new(input, short_work),
                Err(DiscreteGraphError::WorkLimitExceeded {
                    work: 65,
                    limit: 64,
                })
            );
        }
    }
}

#[test]
// Trace: FR-292-AC-1, FR-292-AC-3, FR-292-AC-5
fn mixed_finite_profile_preserves_nested_directions_and_open_upper_bounds() {
    let nodes = [
        row(0, 1, DiscreteNodeKind::Atom { slot: 0 }),
        row(
            1,
            2,
            DiscreteNodeKind::Once {
                interval: DiscreteInterval {
                    start: 1,
                    end: None,
                },
                operand: 0,
            },
        ),
        row(
            2,
            3,
            DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 0,
                    end: Some(u64::MAX),
                },
                operand: 1,
            },
        ),
    ];
    let atom_slots = [atom_slot(19)];
    let input = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        profile: DiscreteProfile::MixedFiniteV1.as_str(),
        extent: DiscreteExtent::Closed { last: 12 },
        root: 2,
        prepared_formula: PreparedFormulaIdentity::new(41),
        nodes: &nodes,
        atom_slots: &atom_slots,
    };

    let view = DiscreteGraphView::new(input, limits()).expect("mixed finite graph is admitted");
    assert_eq!(view.profile(), DiscreteProfile::MixedFiniteV1);
    assert_eq!(
        view.nodes()[1].kind,
        DiscreteNodeKind::Once {
            interval: DiscreteInterval {
                start: 1,
                end: None,
            },
            operand: 0,
        }
    );
}

#[test]
// Trace: FR-292-AC-4, FR-292-AC-7
fn deeply_nested_graph_uses_bounded_iterative_validation() {
    let mut nodes = Vec::new();
    nodes.push(row(0, 1, DiscreteNodeKind::True));
    for index in 1..2048_u64 {
        nodes.push(row(
            index,
            index,
            DiscreteNodeKind::Not { operand: index - 1 },
        ));
    }
    let input = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        profile: DiscreteProfile::ClosedTraceV1.as_str(),
        extent: DiscreteExtent::Closed { last: 0 },
        root: 2047,
        prepared_formula: PreparedFormulaIdentity::new(2),
        nodes: &nodes,
        atom_slots: &[],
    };
    let deep_limits = DiscreteGraphLimits {
        max_nodes: 2048,
        max_atom_slots: 0,
        max_work: 4096,
    };
    let view = DiscreteGraphView::new(input, deep_limits).expect("deep graph is bounded");
    assert_eq!(view.nodes().len(), 2048);
    assert_eq!(view.root(), 2047);
}

#[cfg(feature = "alloc")]
#[test]
// Trace: FR-292-AC-3, FR-292-AC-7
fn export_preserves_supported_v1_and_v2_graphs_and_refuses_unrepresentable_values() {
    use tl_syntax::{DiscreteExportError, FormulaSchemaVersion};

    let slots = [atom_slot(17)];
    let future_nodes = [
        row(0, 1, DiscreteNodeKind::Atom { slot: 0 }),
        row(
            1,
            2,
            DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 0,
                    end: Some(u32::MAX.into()),
                },
                operand: 0,
            },
        ),
    ];
    let future = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Closed { last: u64::MAX },
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(4),
            nodes: &future_nodes,
            atom_slots: &slots,
        },
        limits(),
    )
    .expect("valid future graph");
    let exported = future
        .to_formula_document(FormulaSchemaVersion::V1)
        .expect("future graph exports to v1");
    assert_eq!(exported.schema_version(), FormulaSchemaVersion::V1);
    assert_eq!(exported.root().0, 1);
    assert_eq!(
        exported.nodes()[0].kind,
        tl_syntax::NodeKind::Proposition {
            proposition: tl_syntax::PropositionId(0),
        }
    );

    let open_nodes = [
        row(0, 1, DiscreteNodeKind::Atom { slot: 0 }),
        row(
            1,
            2,
            DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 2,
                    end: None,
                },
                operand: 0,
            },
        ),
    ];
    let open = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Closed { last: 3 },
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(7),
            nodes: &open_nodes,
            atom_slots: &slots,
        },
        limits(),
    )
    .expect("open interval graph is valid");
    assert!(matches!(
        open.to_formula_document(FormulaSchemaVersion::V1),
        Err(DiscreteExportError::OpenUpperInterval { row: 1 })
    ));

    let wide_nodes = [
        row(0, 1, DiscreteNodeKind::True),
        row(
            1,
            2,
            DiscreteNodeKind::Future {
                interval: DiscreteInterval {
                    start: 0,
                    end: Some(u64::from(u32::MAX) + 1),
                },
                operand: 0,
            },
        ),
    ];
    let wide = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Closed { last: u64::MAX },
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(9),
            nodes: &wide_nodes,
            atom_slots: &[],
        },
        limits(),
    )
    .expect("wide interval graph is valid");
    assert!(matches!(
        wide.to_formula_document(FormulaSchemaVersion::V1),
        Err(DiscreteExportError::WideIntervalEndpoint { .. })
    ));

    let duplicate_labels = [atom_slot(55), atom_slot(55)];
    let distinct_slot_nodes = [
        row(0, 1, DiscreteNodeKind::Atom { slot: 0 }),
        row(1, 2, DiscreteNodeKind::Atom { slot: 1 }),
        row(2, 3, DiscreteNodeKind::And { left: 0, right: 1 }),
    ];
    let distinct_slots = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::ClosedTraceV1.as_str(),
            extent: DiscreteExtent::Closed { last: 0 },
            root: 2,
            prepared_formula: PreparedFormulaIdentity::new(8),
            nodes: &distinct_slot_nodes,
            atom_slots: &duplicate_labels,
        },
        limits(),
    )
    .expect("separate slots may carry equal opaque labels");
    let exported = distinct_slots
        .to_formula_document(FormulaSchemaVersion::V1)
        .expect("dense slot ordinals preserve distinct propositions");
    assert_eq!(
        exported.nodes()[0].kind,
        tl_syntax::NodeKind::Proposition {
            proposition: tl_syntax::PropositionId(0),
        }
    );
    assert_eq!(
        exported.nodes()[1].kind,
        tl_syntax::NodeKind::Proposition {
            proposition: tl_syntax::PropositionId(1),
        }
    );

    let past_nodes = [
        row(0, 1, DiscreteNodeKind::Atom { slot: 0 }),
        row(
            1,
            2,
            DiscreteNodeKind::Once {
                interval: DiscreteInterval {
                    start: 1,
                    end: Some(3),
                },
                operand: 0,
            },
        ),
    ];
    let past = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::OriginCompleteHistoryV1.as_str(),
            extent: DiscreteExtent::Closed { last: 3 },
            root: 1,
            prepared_formula: PreparedFormulaIdentity::new(5),
            nodes: &past_nodes,
            atom_slots: &slots,
        },
        limits(),
    )
    .expect("valid past graph");
    assert_eq!(
        past.to_formula_document(FormulaSchemaVersion::V2)
            .expect("past graph exports to v2")
            .schema_version(),
        FormulaSchemaVersion::V2
    );
    assert!(matches!(
        past.to_formula_document(FormulaSchemaVersion::V1),
        Err(DiscreteExportError::ProfileNotRepresentable { .. })
    ));

    let mixed_nodes = [row(0, 1, DiscreteNodeKind::True)];
    let mixed = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: DiscreteProfile::MixedFiniteV1.as_str(),
            extent: DiscreteExtent::Closed { last: 0 },
            root: 0,
            prepared_formula: PreparedFormulaIdentity::new(6),
            nodes: &mixed_nodes,
            atom_slots: &[],
        },
        limits(),
    )
    .expect("valid mixed-profile graph");
    assert!(matches!(
        mixed.to_formula_document(FormulaSchemaVersion::V1),
        Err(DiscreteExportError::ProfileNotRepresentable { .. })
    ));
}

#[cfg(feature = "alloc")]
#[test]
// Trace: FR-292-AC-3, FR-292-AC-5, FR-292-AC-6
fn existing_formula_editions_lift_and_export_without_changing_wire_semantics() {
    use tl_syntax::{
        DiscreteAtomBinding, FormulaDocument, FormulaSchemaVersion, InfiniteClock,
        InfiniteFormulaDocument, InfiniteNode, InfiniteNodeKind, Interval, Node, NodeId, NodeKind,
        OwnedDiscreteGraph, PropositionId, SemanticProfile, SourceSpan, TemporalInterval,
        UnboundedInterval,
    };

    let limits = DiscreteGraphLimits {
        max_nodes: 16,
        max_atom_slots: 4,
        max_work: 32,
    };
    let atom_bindings = [DiscreteAtomBinding {
        proposition: PropositionId(7),
        identity: AtomSlotIdentity::new(700),
    }];
    let subformulas = [
        PreparedSubformulaIdentity::new(10),
        PreparedSubformulaIdentity::new(11),
    ];
    let finite_v1 = FormulaDocument::new(
        SemanticProfile::ClosedTraceV1,
        NodeId(1),
        vec![
            Node::with_span(
                NodeKind::Proposition {
                    proposition: PropositionId(7),
                },
                SourceSpan::new(3, 7).expect("valid source span"),
            ),
            Node::new(NodeKind::Future {
                interval: Interval::new(0, 2).expect("ordered test interval"),
                operand: NodeId(0),
            }),
        ],
    )
    .expect("valid v1 source");
    let lifted = OwnedDiscreteGraph::from_formula_document(
        &finite_v1,
        DiscreteExtent::Closed { last: 2 },
        PreparedFormulaIdentity::new(1),
        &subformulas,
        &atom_bindings,
        limits,
    )
    .expect("v1 source lifts with host identity metadata");
    let round_trip = lifted
        .view(limits)
        .expect("lifted v1 graph validates")
        .to_formula_document(FormulaSchemaVersion::V1)
        .expect("v1 source exports");
    assert_eq!(round_trip.semantic_view(), finite_v1.semantic_view());
    assert_eq!(round_trip.nodes()[0].span, None);

    let finite_v2 = FormulaDocument::new_v2(
        SemanticProfile::OriginCompleteHistoryV1,
        NodeId(1),
        vec![
            Node::new(NodeKind::Proposition {
                proposition: PropositionId(7),
            }),
            Node::new(NodeKind::Once {
                interval: Interval::new(0, 2).expect("ordered test interval"),
                operand: NodeId(0),
            }),
        ],
    )
    .expect("valid v2 source");
    let lifted = OwnedDiscreteGraph::from_formula_document(
        &finite_v2,
        DiscreteExtent::Closed { last: 2 },
        PreparedFormulaIdentity::new(12),
        &subformulas,
        &atom_bindings,
        limits,
    )
    .expect("v2 source lifts with host identity metadata");
    let round_trip = lifted
        .view(limits)
        .expect("lifted v2 graph validates")
        .to_formula_document(FormulaSchemaVersion::V2)
        .expect("v2 source exports");
    assert_eq!(round_trip.semantic_view(), finite_v2.semantic_view());

    let infinite_source = InfiniteFormulaDocument::new(
        SemanticProfile::InfiniteTraceV1,
        InfiniteClock::EventPosition,
        NodeId(1),
        vec![
            InfiniteNode::with_span(
                InfiniteNodeKind::Proposition {
                    proposition: PropositionId(7),
                },
                SourceSpan::new(1, 4).expect("valid source span"),
            ),
            InfiniteNode::new(InfiniteNodeKind::Future {
                interval: TemporalInterval::Unbounded(UnboundedInterval::new(1)),
                operand: NodeId(0),
            }),
        ],
    )
    .expect("valid unbounded source");
    let unbounded = OwnedDiscreteGraph::from_infinite_document(
        &infinite_source,
        DiscreteExtent::Open { origin: 0 },
        PreparedFormulaIdentity::new(2),
        &subformulas,
        &atom_bindings,
        limits,
    )
    .expect("unbounded source lifts with host identity metadata");
    let unbounded_round_trip = unbounded
        .view(limits)
        .expect("lifted unbounded graph validates")
        .to_infinite_document(InfiniteClock::EventPosition)
        .expect("unbounded source exports");
    assert_eq!(unbounded_round_trip.clock(), infinite_source.clock());
    assert_eq!(unbounded_round_trip.root(), infinite_source.root());
    assert!(unbounded_round_trip
        .nodes()
        .iter()
        .map(|node| node.kind)
        .eq(infinite_source.nodes().iter().map(|node| node.kind)));
    assert_eq!(unbounded_round_trip.nodes()[0].span, None);
}
