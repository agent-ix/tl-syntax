use tl_syntax::{
    AtomSlotIdentity, CountedEdgeMask, DiscreteExtent, DiscreteGraphError, DiscreteGraphInput,
    DiscreteGraphLimits, DiscreteGraphView, DiscreteInterval, DiscreteNode, DiscreteNodeKind,
    PreparedFormulaIdentity, PreparedSubformulaIdentity, SemanticProfile, DISCRETE_GRAPH_V1,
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
        counted_edges: CountedEdgeMask::default(),
    }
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
                    end: u64::MAX,
                },
                operand: 0,
            },
        ),
    ];
    let atom_slots = [AtomSlotIdentity::new(u64::MAX)];
    let view = DiscreteGraphView::new(
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: SemanticProfile::ClosedTraceV1,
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
                end: u64::MAX,
            },
            operand: 0,
        }
    );
}

#[test]
// Trace: FR-292-AC-2, FR-292-AC-5, FR-292-AC-6
fn graph_rejects_stale_order_and_non_topological_references() {
    let wrong_order = [row(1, 7, DiscreteNodeKind::True)];
    let input = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        profile: SemanticProfile::ClosedTraceV1,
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
        profile: SemanticProfile::ClosedTraceV1,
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

    let invalid_interval = [row(
        0,
        0,
        DiscreteNodeKind::Future {
            interval: DiscreteInterval {
                start: u64::MAX,
                end: 0,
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
    let atom_slots = core::array::from_fn::<_, 65, _>(|index| {
        AtomSlotIdentity::new(u64::try_from(index).expect("small test index"))
    });
    let nodes = core::array::from_fn::<_, 65, _>(|index| {
        row(
            u64::try_from(index).expect("small test index"),
            7,
            DiscreteNodeKind::Atom {
                slot: u64::try_from(index).expect("small test index"),
            },
        )
    });
    let input = DiscreteGraphInput {
        edition: DISCRETE_GRAPH_V1,
        profile: SemanticProfile::ClosedTraceV1,
        extent: DiscreteExtent::Open { origin: u64::MAX },
        root: 64,
        prepared_formula: PreparedFormulaIdentity::new(3),
        nodes: &nodes,
        atom_slots: &atom_slots,
    };
    let wide_limits = DiscreteGraphLimits {
        max_nodes: 65,
        ..limits()
    };
    let view = DiscreteGraphView::new(input, wide_limits).expect("65 rows fit caller limits");
    assert_eq!(view.nodes().len(), 65);
    assert_eq!(view.atom_slots().len(), 65);
    assert_eq!(view.nodes()[64].occurrence_index, 64);
    assert_eq!(view.nodes()[64].kind, DiscreteNodeKind::Atom { slot: 64 });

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
