//! Borrowed, wide-index execution graphs for discrete temporal formulas.

use super::graph::PropositionId;
#[cfg(feature = "alloc")]
use super::graph::{FormulaError, Interval, Node, NodeId, NodeKind};
#[cfg(feature = "alloc")]
use super::infinite::InfiniteFormulaError;
use super::profile::{SemanticProfile, TemporalFamily};
#[cfg(feature = "alloc")]
use alloc::vec::Vec;
use core::fmt;

/// Stable edition identifier for the borrowed discrete graph interface.
pub const DISCRETE_GRAPH_V1: &str = "tl-syntax.discrete-graph/v1";

/// Execution profile accepted by the wide graph boundary.
///
/// `MixedFiniteV1` is an internal execution profile. It does not assert a
/// correspondence with any existing owner or wire profile.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DiscreteProfile {
    /// Complete finite trace with future operators only.
    ClosedTraceV1,
    /// Online prefix with future operators only.
    OnlinePrefixV1,
    /// Origin-complete finite history with past operators only.
    OriginCompleteHistoryV1,
    /// Finite execution profile admitting nested future and past operators.
    MixedFiniteV1,
    /// Infinite discrete trace profile admitting both temporal directions.
    InfiniteTraceV1,
}

impl DiscreteProfile {
    /// Parses a stable profile identity admitted by the graph edition.
    pub fn parse(value: &str) -> Option<Self> {
        DiscreteProfile::ALL
            .into_iter()
            .find(|profile| profile.as_str() == value)
    }

    /// Every profile admitted by this graph edition.
    pub const ALL: [Self; 5] = [
        Self::ClosedTraceV1,
        Self::OnlinePrefixV1,
        Self::OriginCompleteHistoryV1,
        Self::MixedFiniteV1,
        Self::InfiniteTraceV1,
    ];

    /// Returns the stable execution-profile identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClosedTraceV1 => "mltl.closed-trace/v1",
            Self::OnlinePrefixV1 => "mltl.online-prefix/v1",
            Self::OriginCompleteHistoryV1 => "mltl.origin-complete-history/v1",
            Self::MixedFiniteV1 => "tl-syntax.mixed-finite/v1",
            Self::InfiniteTraceV1 => "mltl.infinite-trace/v1",
        }
    }
}

impl From<SemanticProfile> for DiscreteProfile {
    fn from(profile: SemanticProfile) -> Self {
        match profile {
            SemanticProfile::ClosedTraceV1 => Self::ClosedTraceV1,
            SemanticProfile::OnlinePrefixV1 => Self::OnlinePrefixV1,
            SemanticProfile::OriginCompleteHistoryV1 => Self::OriginCompleteHistoryV1,
            SemanticProfile::InfiniteTraceV1 => Self::InfiniteTraceV1,
        }
    }
}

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

/// One dense atom slot plus an optional source-edition proposition identity.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteAtomSlot {
    identity: AtomSlotIdentity,
    source_proposition: Option<PropositionId>,
}

impl DiscreteAtomSlot {
    /// Creates a graph-local slot with no legacy proposition metadata.
    pub const fn new(identity: AtomSlotIdentity) -> Self {
        Self {
            identity,
            source_proposition: None,
        }
    }

    /// Creates a slot lifted from an existing formula edition.
    pub const fn from_proposition(identity: AtomSlotIdentity, proposition: PropositionId) -> Self {
        Self {
            identity,
            source_proposition: Some(proposition),
        }
    }

    /// Returns the host-owned opaque slot identity.
    pub const fn identity(self) -> AtomSlotIdentity {
        self.identity
    }

    /// Returns the source-edition proposition identity, when retained.
    pub const fn source_proposition(self) -> Option<PropositionId> {
        self.source_proposition
    }
}

/// Inclusive temporal interval whose endpoints retain the caller's full width.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteInterval {
    /// Inclusive lower endpoint.
    pub start: u64,
    /// Inclusive upper endpoint.
    pub end: Option<u64>,
}

/// Whether the graph is closed or starts at an explicit open-prefix origin.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DiscreteExtent {
    /// Closed finite extent ending at this inclusive position.
    Closed { last: u64 },
    /// Open extent with an explicit first position.
    Open { origin: u64 },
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
    pub profile: &'a str,
    /// Closed or open graph extent.
    pub extent: DiscreteExtent,
    /// Root node row.
    pub root: u64,
    /// Host identity for the immutable prepared formula.
    pub prepared_formula: PreparedFormulaIdentity,
    /// Topologically ordered occurrence rows.
    pub nodes: &'a [DiscreteNode],
    /// Opaque atom-slot identities. Source proposition metadata, when present,
    /// must be present on every slot and strictly increase in table order.
    pub atom_slots: &'a [DiscreteAtomSlot],
}

/// Allocation-free validated view of a borrowed discrete execution graph.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteGraphView<'a> {
    input: DiscreteGraphInput<'a>,
    profile: DiscreteProfile,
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
        let profile =
            DiscreteProfile::parse(input.profile).ok_or(DiscreteGraphError::UnknownProfile)?;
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
        let mut work = 0_u64;
        let mut legacy_metadata = None;
        let mut previous_proposition = None;
        for slot in input.atom_slots {
            work = work
                .checked_add(1)
                .ok_or(DiscreteGraphError::CountOverflow)?;
            if work > limits.max_work {
                return Err(DiscreteGraphError::WorkLimitExceeded {
                    work,
                    limit: limits.max_work,
                });
            }
            let has_legacy_metadata = slot.source_proposition.is_some();
            if legacy_metadata.is_some_and(|previous| previous != has_legacy_metadata) {
                return Err(DiscreteGraphError::MixedLegacyAtomMetadata);
            }
            legacy_metadata = Some(has_legacy_metadata);
            if let Some(proposition) = slot.source_proposition {
                if previous_proposition.is_some_and(|previous| previous >= proposition) {
                    return Err(DiscreteGraphError::LegacyAtomMetadataNotOrdered);
                }
                previous_proposition = Some(proposition);
            }
        }
        if input.nodes.is_empty() || input.root >= node_count {
            return Err(DiscreteGraphError::RootOutOfRange {
                root: input.root,
                node_count,
            });
        }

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
                if interval.end.is_some_and(|end| interval.start > end) {
                    return Err(DiscreteGraphError::InvertedInterval {
                        node: expected_index,
                        start: interval.start,
                        end: interval.end,
                    });
                }
            }
            if let Some(family) = node.kind.temporal_family() {
                let compatible = match profile {
                    DiscreteProfile::ClosedTraceV1 | DiscreteProfile::OnlinePrefixV1 => {
                        family == TemporalFamily::Future
                    }
                    DiscreteProfile::OriginCompleteHistoryV1 => family == TemporalFamily::Past,
                    DiscreteProfile::MixedFiniteV1 | DiscreteProfile::InfiniteTraceV1 => true,
                };
                if !compatible {
                    return Err(DiscreteGraphError::ProfileIncompatibleNode {
                        profile,
                        node: expected_index,
                        family,
                    });
                }
            }
            let operands = node.kind.operands();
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

        Ok(Self { input, profile })
    }

    /// Returns the exact admitted execution profile, including internal profiles.
    pub const fn profile(self) -> DiscreteProfile {
        self.profile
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
    pub const fn atom_slots(self) -> &'a [DiscreteAtomSlot] {
        self.input.atom_slots
    }

    /// Exports representable graphs as existing formula-v1 or formula-v2 documents.
    ///
    /// This conversion is available only with `alloc`. It refuses profiles,
    /// bounds, and indices that the selected edition cannot represent. Retained
    /// source proposition IDs are reused when available; otherwise dense
    /// atom-slot ordinals are used. Host identities, extent, and diagnostic
    /// spans are omitted, so this is a semantic round trip.
    #[cfg(feature = "alloc")]
    pub fn to_formula_document(
        self,
        edition: super::document::FormulaSchemaVersion,
    ) -> Result<super::document::FormulaDocument, DiscreteExportError> {
        let semantic_profile = match self.profile {
            DiscreteProfile::ClosedTraceV1 => SemanticProfile::ClosedTraceV1,
            DiscreteProfile::OnlinePrefixV1 => SemanticProfile::OnlinePrefixV1,
            DiscreteProfile::OriginCompleteHistoryV1 => {
                if edition == super::document::FormulaSchemaVersion::V1 {
                    return Err(DiscreteExportError::ProfileNotRepresentable {
                        profile: self.profile,
                        edition,
                    });
                }
                SemanticProfile::OriginCompleteHistoryV1
            }
            DiscreteProfile::MixedFiniteV1 | DiscreteProfile::InfiniteTraceV1 => {
                return Err(DiscreteExportError::ProfileNotRepresentable {
                    profile: self.profile,
                    edition,
                });
            }
        };
        if self.input.nodes.len() > super::graph::MAX_FORMULA_DOCUMENT_NODES {
            return Err(DiscreteExportError::DocumentValidation(
                FormulaError::DocumentNodeLimitExceeded {
                    node_count: self.input.nodes.len(),
                    limit: super::graph::MAX_FORMULA_DOCUMENT_NODES,
                },
            ));
        }
        let root = node_id(self.input.root, self.input.root)?;
        let mut nodes = Vec::new();
        nodes
            .try_reserve_exact(self.input.nodes.len())
            .map_err(|_| DiscreteExportError::AllocationFailure {
                requested_bytes: self
                    .input
                    .nodes
                    .len()
                    .saturating_mul(core::mem::size_of::<Node>()),
            })?;
        for node in self.input.nodes {
            nodes.push(legacy_node(*node, self.input.atom_slots)?);
        }
        let result = match edition {
            super::document::FormulaSchemaVersion::V1 => {
                super::document::FormulaDocument::new(semantic_profile, root, nodes)
            }
            super::document::FormulaSchemaVersion::V2 => {
                super::document::FormulaDocument::new_v2(semantic_profile, root, nodes)
            }
        };
        result.map_err(DiscreteExportError::DocumentValidation)
    }

    /// Exports an infinite-profile graph as the existing unbounded-v1 document.
    ///
    /// The caller supplies the clock authority, while the graph supplies only
    /// discrete formula structure. Host identities, extent, and diagnostic
    /// spans are omitted. Retained source proposition IDs are reused; graph-local
    /// slots without them use dense proposition ordinals.
    #[cfg(feature = "alloc")]
    pub fn to_infinite_document(
        self,
        clock: super::infinite::InfiniteClock,
    ) -> Result<super::infinite::InfiniteFormulaDocument, DiscreteExportError> {
        if self.profile != DiscreteProfile::InfiniteTraceV1 {
            return Err(DiscreteExportError::InfiniteProfileRequired {
                actual: self.profile,
            });
        }
        if self.input.nodes.len() > super::graph::MAX_FORMULA_DOCUMENT_NODES {
            return Err(DiscreteExportError::DocumentValidation(
                FormulaError::DocumentNodeLimitExceeded {
                    node_count: self.input.nodes.len(),
                    limit: super::graph::MAX_FORMULA_DOCUMENT_NODES,
                },
            ));
        }
        let root = node_id(self.input.root, self.input.root)?;
        let mut nodes = Vec::new();
        nodes
            .try_reserve_exact(self.input.nodes.len())
            .map_err(|_| DiscreteExportError::AllocationFailure {
                requested_bytes: self
                    .input
                    .nodes
                    .len()
                    .saturating_mul(core::mem::size_of::<super::infinite::InfiniteNode>()),
            })?;
        for node in self.input.nodes {
            nodes.push(infinite_node(*node, self.input.atom_slots)?);
        }
        super::infinite::InfiniteFormulaDocument::new(
            SemanticProfile::InfiniteTraceV1,
            clock,
            root,
            nodes,
        )
        .map_err(DiscreteExportError::InfiniteDocumentValidation)
    }
}

#[cfg(feature = "alloc")]
fn node_id(value: u64, row: u64) -> Result<NodeId, DiscreteExportError> {
    u32::try_from(value)
        .map(NodeId)
        .map_err(|_| DiscreteExportError::WideIndex { row, value })
}

#[cfg(feature = "alloc")]
fn interval(value: DiscreteInterval, row: u64) -> Result<Interval, DiscreteExportError> {
    let end = value
        .end
        .ok_or(DiscreteExportError::OpenUpperInterval { row })?;
    let start =
        u32::try_from(value.start).map_err(|_| DiscreteExportError::WideIntervalEndpoint {
            row,
            endpoint: value.start,
        })?;
    let end = u32::try_from(end)
        .map_err(|_| DiscreteExportError::WideIntervalEndpoint { row, endpoint: end })?;
    Interval::new(start, end).map_err(|_| DiscreteExportError::InvertedInterval { row })
}

#[cfg(feature = "alloc")]
fn legacy_node(
    node: DiscreteNode,
    atom_slots: &[DiscreteAtomSlot],
) -> Result<Node, DiscreteExportError> {
    let row = node.occurrence_index;
    let operand = |value| node_id(value, row);
    let bounds = |value| interval(value, row);
    let kind = match node.kind {
        DiscreteNodeKind::False => NodeKind::False,
        DiscreteNodeKind::True => NodeKind::True,
        DiscreteNodeKind::Atom { slot } => {
            atom_slots
                .get(
                    usize::try_from(slot)
                        .map_err(|_| DiscreteExportError::WideIndex { row, value: slot })?,
                )
                .ok_or(DiscreteExportError::AtomSlotOutOfRange { row, slot })?;
            let proposition = match atom_slots[usize::try_from(slot)
                .map_err(|_| DiscreteExportError::WideIndex { row, value: slot })?]
            .source_proposition()
            {
                Some(proposition) => proposition,
                None => PropositionId(
                    u32::try_from(slot)
                        .map_err(|_| DiscreteExportError::WideIndex { row, value: slot })?,
                ),
            };
            NodeKind::Proposition { proposition }
        }
        DiscreteNodeKind::Not { operand: child } => NodeKind::Not {
            operand: operand(child)?,
        },
        DiscreteNodeKind::And { left, right } => NodeKind::And {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Or { left, right } => NodeKind::Or {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Implies { left, right } => NodeKind::Implies {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Equivalent { left, right } => NodeKind::Equivalent {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Future {
            interval: temporal_interval,
            operand: child,
        } => NodeKind::Future {
            interval: bounds(temporal_interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::Globally {
            interval: temporal_interval,
            operand: child,
        } => NodeKind::Globally {
            interval: bounds(temporal_interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::Until {
            interval: temporal_interval,
            left,
            right,
        } => NodeKind::Until {
            interval: bounds(temporal_interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Release {
            interval: temporal_interval,
            left,
            right,
        } => NodeKind::Release {
            interval: bounds(temporal_interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Once {
            interval: temporal_interval,
            operand: child,
        } => NodeKind::Once {
            interval: bounds(temporal_interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::Historically {
            interval: temporal_interval,
            operand: child,
        } => NodeKind::Historically {
            interval: bounds(temporal_interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::StrongPrevious { operand: child } => NodeKind::StrongPrevious {
            operand: operand(child)?,
        },
        DiscreteNodeKind::Since {
            interval: temporal_interval,
            left,
            right,
        } => NodeKind::Since {
            interval: bounds(temporal_interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Triggered {
            interval: temporal_interval,
            left,
            right,
        } => NodeKind::Triggered {
            interval: bounds(temporal_interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
    };
    Ok(Node::new(kind))
}

#[cfg(feature = "alloc")]
fn infinite_interval(
    value: DiscreteInterval,
    row: u64,
) -> Result<super::infinite::TemporalInterval, DiscreteExportError> {
    let start =
        u32::try_from(value.start).map_err(|_| DiscreteExportError::WideIntervalEndpoint {
            row,
            endpoint: value.start,
        })?;
    match value.end {
        Some(end) => {
            let end = u32::try_from(end)
                .map_err(|_| DiscreteExportError::WideIntervalEndpoint { row, endpoint: end })?;
            let interval = Interval::new(start, end)
                .map_err(|_| DiscreteExportError::InvertedInterval { row })?;
            Ok(super::infinite::TemporalInterval::Closed(interval))
        }
        None => Ok(super::infinite::TemporalInterval::Unbounded(
            super::infinite::UnboundedInterval::new(start),
        )),
    }
}

#[cfg(feature = "alloc")]
fn infinite_node(
    node: DiscreteNode,
    atom_slots: &[DiscreteAtomSlot],
) -> Result<super::infinite::InfiniteNode, DiscreteExportError> {
    use super::infinite::InfiniteNodeKind as Kind;

    let row = node.occurrence_index;
    let operand = |value| node_id(value, row);
    let convert_interval = |value| infinite_interval(value, row);
    let kind = match node.kind {
        DiscreteNodeKind::False => Kind::False,
        DiscreteNodeKind::True => Kind::True,
        DiscreteNodeKind::Atom { slot } => {
            atom_slots
                .get(
                    usize::try_from(slot)
                        .map_err(|_| DiscreteExportError::WideIndex { row, value: slot })?,
                )
                .ok_or(DiscreteExportError::AtomSlotOutOfRange { row, slot })?;
            let proposition = match atom_slots[usize::try_from(slot)
                .map_err(|_| DiscreteExportError::WideIndex { row, value: slot })?]
            .source_proposition()
            {
                Some(proposition) => proposition,
                None => PropositionId(
                    u32::try_from(slot)
                        .map_err(|_| DiscreteExportError::WideIndex { row, value: slot })?,
                ),
            };
            Kind::Proposition { proposition }
        }
        DiscreteNodeKind::Not { operand: child } => Kind::Not {
            operand: operand(child)?,
        },
        DiscreteNodeKind::And { left, right } => Kind::And {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Or { left, right } => Kind::Or {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Implies { left, right } => Kind::Implies {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Equivalent { left, right } => Kind::Equivalent {
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Future {
            interval,
            operand: child,
        } => Kind::Future {
            interval: convert_interval(interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::Globally {
            interval,
            operand: child,
        } => Kind::Globally {
            interval: convert_interval(interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::Until {
            interval,
            left,
            right,
        } => Kind::Until {
            interval: convert_interval(interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Release {
            interval,
            left,
            right,
        } => Kind::Release {
            interval: convert_interval(interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Once {
            interval,
            operand: child,
        } => Kind::Once {
            interval: convert_interval(interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::Historically {
            interval,
            operand: child,
        } => Kind::Historically {
            interval: convert_interval(interval)?,
            operand: operand(child)?,
        },
        DiscreteNodeKind::StrongPrevious { operand: child } => Kind::StrongPrevious {
            operand: operand(child)?,
        },
        DiscreteNodeKind::Since {
            interval,
            left,
            right,
        } => Kind::Since {
            interval: convert_interval(interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
        DiscreteNodeKind::Triggered {
            interval,
            left,
            right,
        } => Kind::Triggered {
            interval: convert_interval(interval)?,
            left: operand(left)?,
            right: operand(right)?,
        },
    };
    Ok(super::infinite::InfiniteNode::new(kind))
}

/// Typed refusal returned when a borrowed discrete graph is invalid or over budget.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum DiscreteGraphError {
    /// The graph edition tag is not supported.
    UnknownEdition,
    /// The graph profile identity is not supported.
    UnknownProfile,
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
    /// Legacy proposition metadata is present on only some slots.
    MixedLegacyAtomMetadata,
    /// Retained source proposition IDs are not strictly ordered and unique.
    LegacyAtomMetadataNotOrdered,
    /// An atom slot does not identify an entry in the supplied slot table.
    AtomSlotOutOfRange {
        node: u64,
        slot: u64,
        atom_slot_count: u64,
    },
    /// An interval's inclusive lower endpoint exceeds its upper endpoint.
    InvertedInterval {
        node: u64,
        start: u64,
        end: Option<u64>,
    },
    /// An operator's temporal family is incompatible with the selected profile.
    ProfileIncompatibleNode {
        profile: DiscreteProfile,
        node: u64,
        family: TemporalFamily,
    },
    /// A child edge does not point to a preceding row.
    OperandNotPreceding { node: u64, operand: u64 },
}

impl fmt::Display for DiscreteGraphError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownEdition => formatter.write_str("unknown discrete graph edition"),
            Self::UnknownProfile => formatter.write_str("unknown discrete graph profile"),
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
            Self::MixedLegacyAtomMetadata => {
                formatter.write_str("legacy proposition metadata must cover every atom slot")
            }
            Self::LegacyAtomMetadataNotOrdered => formatter
                .write_str("legacy proposition metadata must be unique and strictly ordered"),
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
                    "node {node} interval [{start}, {end:?}] is inverted"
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
        }
    }
}

/// Typed refusal when an execution graph cannot be represented by an older edition.
#[cfg(feature = "alloc")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DiscreteExportError {
    /// The selected old edition cannot represent the execution profile.
    ProfileNotRepresentable {
        /// Rejected execution profile.
        profile: DiscreteProfile,
        /// Requested legacy edition.
        edition: super::document::FormulaSchemaVersion,
    },
    /// The unbounded edition requires the infinite-trace execution profile.
    InfiniteProfileRequired {
        /// Supplied profile.
        actual: DiscreteProfile,
    },
    /// A wide node index cannot be represented by the old u32 identity.
    WideIndex { row: u64, value: u64 },
    /// The old interval vocabulary requires a finite upper endpoint.
    OpenUpperInterval { row: u64 },
    /// Reservation for the converted node table was refused.
    AllocationFailure { requested_bytes: usize },
    /// An interval endpoint cannot be represented by the old u32 interval.
    WideIntervalEndpoint { row: u64, endpoint: u64 },
    /// The interval is inverted.
    InvertedInterval { row: u64 },
    /// An atom slot does not resolve in the graph's slot table.
    AtomSlotOutOfRange { row: u64, slot: u64 },
    /// The converted document failed its existing admission checks.
    DocumentValidation(FormulaError),
    /// The converted unbounded document failed its existing admission checks.
    InfiniteDocumentValidation(InfiniteFormulaError),
}

#[cfg(feature = "alloc")]
impl fmt::Display for DiscreteExportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProfileNotRepresentable { profile, edition } => write!(
                formatter,
                "{} cannot be represented by {}",
                profile.as_str(),
                edition.as_str()
            ),
            Self::InfiniteProfileRequired { actual } => write!(
                formatter,
                "{} cannot be represented by the unbounded formula edition",
                actual.as_str()
            ),
            Self::WideIndex { row, value } => {
                write!(formatter, "node index {value} at row {row} exceeds u32")
            }
            Self::OpenUpperInterval { row } => {
                write!(
                    formatter,
                    "open upper interval at row {row} is not representable"
                )
            }
            Self::AllocationFailure { requested_bytes } => write!(
                formatter,
                "cannot reserve {requested_bytes} bytes for the legacy document"
            ),
            Self::WideIntervalEndpoint { row, endpoint } => write!(
                formatter,
                "interval endpoint {endpoint} at row {row} exceeds u32"
            ),
            Self::InvertedInterval { row } => {
                write!(formatter, "interval at row {row} is inverted")
            }
            Self::AtomSlotOutOfRange { row, slot } => {
                write!(formatter, "atom slot {slot} at row {row} is not present")
            }
            Self::DocumentValidation(error) => error.fmt(formatter),
            Self::InfiniteDocumentValidation(error) => error.fmt(formatter),
        }
    }
}
