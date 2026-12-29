//! Borrowed, wide-index execution graphs for discrete temporal formulas.

use super::profile::{SemanticProfile, TemporalFamily};
use core::fmt;

/// Stable edition identifier for the borrowed discrete graph interface.
pub const DISCRETE_GRAPH_V1: &str = "tl-syntax.discrete-graph/v1";

/// Opaque identity assigned by the host to one prepared formula.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PreparedFormulaIdentity(u64);

impl PreparedFormulaIdentity {
    /// Creates a host-owned formula identity.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque host value without assigning it TL meaning.
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Opaque identity assigned by the host to reusable immutable subformula data.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PreparedSubformulaIdentity(u64);

impl PreparedSubformulaIdentity {
    /// Creates a host-owned subformula identity.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque host value without assigning it TL meaning.
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Opaque identity of a proposition input slot.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AtomSlotIdentity(u64);

impl AtomSlotIdentity {
    /// Creates a host-owned atom-slot identity.
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the opaque host value without assigning it TL meaning.
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// Inclusive temporal interval whose endpoints retain the caller's full width.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteInterval {
    /// Inclusive lower endpoint.
    pub start: u64,
    /// Inclusive upper endpoint.
    pub end: u64,
}

/// Whether the graph is closed or starts at an explicit open-prefix origin.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DiscreteExtent {
    /// Closed finite extent ending at this inclusive position.
    Closed { last: u64 },
    /// Open extent with an explicit first position.
    Open { origin: u64 },
}

/// Explicit per-edge counted-position policy. Unused edge bits must be false.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CountedEdgeMask {
    /// Whether the first child edge contributes a counted position.
    pub first: bool,
    /// Whether the second child edge contributes a counted position.
    pub second: bool,
}

/// One discrete Boolean or temporal operator in the wide graph vocabulary.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DiscreteNodeKind {
    /// Boolean false.
    False,
    /// Boolean true.
    True,
    /// Proposition read from an atom slot.
    Atom { slot: u64 },
    /// Boolean negation.
    Not { operand: u64 },
    /// Boolean conjunction.
    And { left: u64, right: u64 },
    /// Boolean disjunction.
    Or { left: u64, right: u64 },
    /// Boolean implication.
    Implies { left: u64, right: u64 },
    /// Boolean equivalence.
    Equivalent { left: u64, right: u64 },
    /// Bounded future eventually.
    Future {
        interval: DiscreteInterval,
        operand: u64,
    },
    /// Bounded future globally.
    Globally {
        interval: DiscreteInterval,
        operand: u64,
    },
    /// Bounded future until.
    Until {
        interval: DiscreteInterval,
        left: u64,
        right: u64,
    },
    /// Bounded future release.
    Release {
        interval: DiscreteInterval,
        left: u64,
        right: u64,
    },
    /// Bounded past once.
    Once {
        interval: DiscreteInterval,
        operand: u64,
    },
    /// Bounded past historically.
    Historically {
        interval: DiscreteInterval,
        operand: u64,
    },
    /// Strong previous.
    StrongPrevious { operand: u64 },
    /// Bounded past since.
    Since {
        interval: DiscreteInterval,
        left: u64,
        right: u64,
    },
    /// Bounded past triggered.
    Triggered {
        interval: DiscreteInterval,
        left: u64,
        right: u64,
    },
}

impl DiscreteNodeKind {
    const fn operands(self) -> [Option<u64>; 2] {
        match self {
            Self::False | Self::True | Self::Atom { .. } => [None, None],
            Self::Not { operand }
            | Self::Future { operand, .. }
            | Self::Globally { operand, .. }
            | Self::Once { operand, .. }
            | Self::Historically { operand, .. }
            | Self::StrongPrevious { operand } => [Some(operand), None],
            Self::And { left, right }
            | Self::Or { left, right }
            | Self::Implies { left, right }
            | Self::Equivalent { left, right }
            | Self::Until { left, right, .. }
            | Self::Release { left, right, .. }
            | Self::Since { left, right, .. }
            | Self::Triggered { left, right, .. } => [Some(left), Some(right)],
        }
    }

    const fn interval(self) -> Option<DiscreteInterval> {
        match self {
            Self::Future { interval, .. }
            | Self::Globally { interval, .. }
            | Self::Until { interval, .. }
            | Self::Release { interval, .. }
            | Self::Once { interval, .. }
            | Self::Historically { interval, .. }
            | Self::Since { interval, .. }
            | Self::Triggered { interval, .. } => Some(interval),
            _ => None,
        }
    }

    const fn temporal_family(self) -> Option<TemporalFamily> {
        match self {
            Self::Future { .. }
            | Self::Globally { .. }
            | Self::Until { .. }
            | Self::Release { .. } => Some(TemporalFamily::Future),
            Self::Once { .. }
            | Self::Historically { .. }
            | Self::StrongPrevious { .. }
            | Self::Since { .. }
            | Self::Triggered { .. } => Some(TemporalFamily::Past),
            Self::False
            | Self::True
            | Self::Atom { .. }
            | Self::Not { .. }
            | Self::And { .. }
            | Self::Or { .. }
            | Self::Implies { .. }
            | Self::Equivalent { .. } => None,
        }
    }
}

/// One occurrence row in the caller's topologically ordered graph.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteNode {
    /// Occurrence identity; required to equal this row's zero-based position.
    pub occurrence_index: u64,
    /// Opaque prepared subformula identity supplied by the host.
    pub subformula: PreparedSubformulaIdentity,
    /// Operator and wide child or atom-slot indices.
    pub kind: DiscreteNodeKind,
    /// Counted-position policy for the present child edges.
    pub counted_edges: CountedEdgeMask,
}

/// Caller-supplied work and table limits for graph validation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteGraphLimits {
    /// Maximum node rows admitted.
    pub max_nodes: u64,
    /// Maximum atom slots admitted.
    pub max_atom_slots: u64,
    /// Maximum validation work units admitted.
    pub max_work: u64,
}

/// Borrowed caller input to [`DiscreteGraphView::new`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteGraphInput<'a> {
    /// Versioned graph edition tag.
    pub edition: &'a str,
    /// Admitted semantic profile.
    pub profile: SemanticProfile,
    /// Closed or open graph extent.
    pub extent: DiscreteExtent,
    /// Root node row.
    pub root: u64,
    /// Host identity for the immutable prepared formula.
    pub prepared_formula: PreparedFormulaIdentity,
    /// Topologically ordered occurrence rows.
    pub nodes: &'a [DiscreteNode],
    /// Opaque atom-slot identities.
    pub atom_slots: &'a [AtomSlotIdentity],
}

/// Allocation-free validated view of a borrowed discrete execution graph.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteGraphView<'a> {
    input: DiscreteGraphInput<'a>,
}

impl<'a> DiscreteGraphView<'a> {
    /// Validates graph shape and references in one bounded pass without allocation.
    pub fn new(
        input: DiscreteGraphInput<'a>,
        limits: DiscreteGraphLimits,
    ) -> Result<Self, DiscreteGraphError> {
        if input.edition != DISCRETE_GRAPH_V1 {
            return Err(DiscreteGraphError::UnknownEdition);
        }
        let node_count =
            u64::try_from(input.nodes.len()).map_err(|_| DiscreteGraphError::CountOverflow)?;
        let atom_count =
            u64::try_from(input.atom_slots.len()).map_err(|_| DiscreteGraphError::CountOverflow)?;
        if node_count > limits.max_nodes {
            return Err(DiscreteGraphError::NodeLimitExceeded {
                count: node_count,
                limit: limits.max_nodes,
            });
        }
        if atom_count > limits.max_atom_slots {
            return Err(DiscreteGraphError::AtomSlotLimitExceeded {
                count: atom_count,
                limit: limits.max_atom_slots,
            });
        }
        if input.nodes.is_empty() || input.root >= node_count {
            return Err(DiscreteGraphError::RootOutOfRange {
                root: input.root,
                node_count,
            });
        }

        let mut work = 0_u64;
        for (index, node) in input.nodes.iter().enumerate() {
            work = work
                .checked_add(1)
                .ok_or(DiscreteGraphError::CountOverflow)?;
            if work > limits.max_work {
                return Err(DiscreteGraphError::WorkLimitExceeded {
                    work,
                    limit: limits.max_work,
                });
            }
            let expected_index =
                u64::try_from(index).map_err(|_| DiscreteGraphError::CountOverflow)?;
            if node.occurrence_index != expected_index {
                return Err(DiscreteGraphError::OccurrenceOrder {
                    row: expected_index,
                    occurrence: node.occurrence_index,
                });
            }
            if let DiscreteNodeKind::Atom { slot } = node.kind {
                if slot >= atom_count {
                    return Err(DiscreteGraphError::AtomSlotOutOfRange {
                        node: expected_index,
                        slot,
                        atom_slot_count: atom_count,
                    });
                }
            }
            if let Some(interval) = node.kind.interval() {
                if interval.start > interval.end {
                    return Err(DiscreteGraphError::InvertedInterval {
                        node: expected_index,
                        start: interval.start,
                        end: interval.end,
                    });
                }
            }
            if let Some(family) = node.kind.temporal_family() {
                let compatible = match input.profile {
                    SemanticProfile::ClosedTraceV1 | SemanticProfile::OnlinePrefixV1 => {
                        family == TemporalFamily::Future
                    }
                    SemanticProfile::OriginCompleteHistoryV1 => family == TemporalFamily::Past,
                    SemanticProfile::InfiniteTraceV1 => true,
                };
                if !compatible {
                    return Err(DiscreteGraphError::ProfileIncompatibleNode {
                        profile: input.profile,
                        node: expected_index,
                        family,
                    });
                }
            }
            let operands = node.kind.operands();
            if (operands[0].is_none() && node.counted_edges.first)
                || (operands[1].is_none() && node.counted_edges.second)
            {
                return Err(DiscreteGraphError::CountedEdgeWithoutOperand {
                    node: expected_index,
                });
            }
            for operand in operands.into_iter().flatten() {
                work = work
                    .checked_add(1)
                    .ok_or(DiscreteGraphError::CountOverflow)?;
                if work > limits.max_work {
                    return Err(DiscreteGraphError::WorkLimitExceeded {
                        work,
                        limit: limits.max_work,
                    });
                }
                if operand >= expected_index {
                    return Err(DiscreteGraphError::OperandNotPreceding {
                        node: expected_index,
                        operand,
                    });
                }
            }
        }

        Ok(Self { input })
    }

    /// Returns the admitted semantic profile.
    pub const fn profile(self) -> SemanticProfile {
        self.input.profile
    }

    /// Returns the exact closed or open extent.
    pub const fn extent(self) -> DiscreteExtent {
        self.input.extent
    }

    /// Returns the root row index.
    pub const fn root(self) -> u64 {
        self.input.root
    }

    /// Returns the host's prepared formula identity unchanged.
    pub const fn prepared_formula(self) -> PreparedFormulaIdentity {
        self.input.prepared_formula
    }

    /// Returns all occurrence rows in caller order.
    pub const fn nodes(self) -> &'a [DiscreteNode] {
        self.input.nodes
    }

    /// Returns all opaque atom-slot identities in caller order.
    pub const fn atom_slots(self) -> &'a [AtomSlotIdentity] {
        self.input.atom_slots
    }
}

/// Typed refusal returned when a borrowed discrete graph is invalid or over budget.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum DiscreteGraphError {
    /// The graph edition tag is not supported.
    UnknownEdition,
    /// A count or work calculation overflowed.
    CountOverflow,
    /// The root does not identify a row in the graph.
    RootOutOfRange { root: u64, node_count: u64 },
    /// The graph has more rows than the caller's limit.
    NodeLimitExceeded { count: u64, limit: u64 },
    /// The graph has more atom slots than the caller's limit.
    AtomSlotLimitExceeded { count: u64, limit: u64 },
    /// Validation consumed more work than the caller's limit.
    WorkLimitExceeded { work: u64, limit: u64 },
    /// A node's occurrence identity does not match its row.
    OccurrenceOrder { row: u64, occurrence: u64 },
    /// An atom slot does not identify an entry in the supplied slot table.
    AtomSlotOutOfRange {
        node: u64,
        slot: u64,
        atom_slot_count: u64,
    },
    /// An interval's inclusive lower endpoint exceeds its upper endpoint.
    InvertedInterval { node: u64, start: u64, end: u64 },
    /// An operator's temporal family is incompatible with the selected profile.
    ProfileIncompatibleNode {
        profile: SemanticProfile,
        node: u64,
        family: TemporalFamily,
    },
    /// A child edge does not point to a preceding row.
    OperandNotPreceding { node: u64, operand: u64 },
    /// A counted-edge bit is set where no child exists.
    CountedEdgeWithoutOperand { node: u64 },
}

impl fmt::Display for DiscreteGraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownEdition => formatter.write_str("unknown discrete graph edition"),
            Self::CountOverflow => formatter.write_str("discrete graph count overflow"),
            Self::RootOutOfRange { root, node_count } => {
                write!(formatter, "root {root} is outside {node_count} node rows")
            }
            Self::NodeLimitExceeded { count, limit } => {
                write!(formatter, "node count {count} exceeds limit {limit}")
            }
            Self::AtomSlotLimitExceeded { count, limit } => {
                write!(formatter, "atom-slot count {count} exceeds limit {limit}")
            }
            Self::WorkLimitExceeded { work, limit } => {
                write!(formatter, "validation work {work} exceeds limit {limit}")
            }
            Self::OccurrenceOrder { row, occurrence } => write!(
                formatter,
                "occurrence identity {occurrence} does not match graph row {row}"
            ),
            Self::AtomSlotOutOfRange {
                node,
                slot,
                atom_slot_count,
            } => write!(
                formatter,
                "node {node} atom slot {slot} is outside {atom_slot_count} slots"
            ),
            Self::InvertedInterval { node, start, end } => {
                write!(
                    formatter,
                    "node {node} interval [{start}, {end}] is inverted"
                )
            }
            Self::ProfileIncompatibleNode {
                profile,
                node,
                family,
            } => write!(
                formatter,
                "node {node} has {family:?} direction incompatible with {}",
                profile.as_str()
            ),
            Self::OperandNotPreceding { node, operand } => write!(
                formatter,
                "node {node} operand {operand} must identify a preceding row"
            ),
            Self::CountedEdgeWithoutOperand { node } => {
                write!(formatter, "node {node} counts an absent child edge")
            }
        }
    }
}
