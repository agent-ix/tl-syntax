//! Fallible projections from existing owned formula editions into wide graphs.

use super::discrete::{
    AtomSlotIdentity, DiscreteAtomSlot, DiscreteExtent, DiscreteGraphError, DiscreteGraphInput,
    DiscreteGraphLimits, DiscreteGraphView, DiscreteInterval, DiscreteNode, DiscreteNodeKind,
    DiscreteProfile, PreparedFormulaIdentity, PreparedSubformulaIdentity, DISCRETE_GRAPH_V1,
};
use super::document::FormulaDocument;
use super::graph::{NodeKind, PropositionId};
use super::infinite::InfiniteFormulaDocument;
use alloc::vec::Vec;

/// A caller-owned mapping from a legacy proposition to a prepared atom slot.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DiscreteAtomBinding {
    /// Proposition identity in the source edition.
    pub proposition: PropositionId,
    /// Opaque prepared atom-slot identity retained by the wide graph.
    pub identity: AtomSlotIdentity,
}

/// Owned graph projection used to lift existing editions into the wide view.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnedDiscreteGraph {
    profile: DiscreteProfile,
    extent: DiscreteExtent,
    root: u64,
    prepared_formula: PreparedFormulaIdentity,
    nodes: Vec<DiscreteNode>,
    atom_slots: Vec<DiscreteAtomSlot>,
}

impl OwnedDiscreteGraph {
    /// Lifts a finite formula document while taking host-owned identity metadata explicitly.
    pub fn from_formula_document(
        document: &FormulaDocument,
        extent: DiscreteExtent,
        prepared_formula: PreparedFormulaIdentity,
        subformulas: &[PreparedSubformulaIdentity],
        atom_bindings: &[DiscreteAtomBinding],
        limits: DiscreteGraphLimits,
    ) -> Result<Self, DiscreteGraphImportError> {
        let profile = DiscreteProfile::from(document.semantic_profile());
        let source_nodes = document.nodes();
        let work = source_work(
            source_nodes.iter().map(|node| node.kind.operands()),
            atom_bindings.len(),
            limits,
        )?;
        check_import_limits(source_nodes.len(), atom_bindings.len(), work, limits)?;
        if source_nodes.len() != subformulas.len() {
            return Err(DiscreteGraphImportError::SubformulaCount {
                nodes: source_nodes.len(),
                identities: subformulas.len(),
            });
        }
        check_bindings(atom_bindings)?;

        let mut nodes = reserve_nodes(source_nodes.len())?;
        for (index, node) in source_nodes.iter().enumerate() {
            let occurrence =
                u64::try_from(index).map_err(|_| DiscreteGraphImportError::CountOverflow)?;
            nodes.push(DiscreteNode {
                occurrence_index: occurrence,
                subformula: subformulas[index],
                kind: finite_node(node.kind, occurrence, atom_bindings)?,
            });
        }
        Self::finish(
            profile,
            extent,
            u64::from(document.root().0),
            prepared_formula,
            nodes,
            atom_bindings,
            limits,
        )
    }

    /// Lifts an unbounded formula document while taking host identity and extent metadata explicitly.
    pub fn from_infinite_document(
        document: &InfiniteFormulaDocument,
        extent: DiscreteExtent,
        prepared_formula: PreparedFormulaIdentity,
        subformulas: &[PreparedSubformulaIdentity],
        atom_bindings: &[DiscreteAtomBinding],
        limits: DiscreteGraphLimits,
    ) -> Result<Self, DiscreteGraphImportError> {
        let source_nodes = document.nodes();
        let work = source_work(
            source_nodes.iter().map(|node| node.kind.operands()),
            atom_bindings.len(),
            limits,
        )?;
        check_import_limits(source_nodes.len(), atom_bindings.len(), work, limits)?;
        if source_nodes.len() != subformulas.len() {
            return Err(DiscreteGraphImportError::SubformulaCount {
                nodes: source_nodes.len(),
                identities: subformulas.len(),
            });
        }
        check_bindings(atom_bindings)?;

        let mut nodes = reserve_nodes(source_nodes.len())?;
        for (index, node) in source_nodes.iter().enumerate() {
            let occurrence =
                u64::try_from(index).map_err(|_| DiscreteGraphImportError::CountOverflow)?;
            nodes.push(DiscreteNode {
                occurrence_index: occurrence,
                subformula: subformulas[index],
                kind: infinite_node(node.kind, occurrence, atom_bindings)?,
            });
        }
        Self::finish(
            DiscreteProfile::InfiniteTraceV1,
            extent,
            u64::from(document.root().0),
            prepared_formula,
            nodes,
            atom_bindings,
            limits,
        )
    }

    fn finish(
        profile: DiscreteProfile,
        extent: DiscreteExtent,
        root: u64,
        prepared_formula: PreparedFormulaIdentity,
        nodes: Vec<DiscreteNode>,
        atom_bindings: &[DiscreteAtomBinding],
        limits: DiscreteGraphLimits,
    ) -> Result<Self, DiscreteGraphImportError> {
        let mut atom_slots = Vec::new();
        atom_slots
            .try_reserve_exact(atom_bindings.len())
            .map_err(|_| DiscreteGraphImportError::AllocationFailure {
                requested_bytes: atom_bindings
                    .len()
                    .saturating_mul(core::mem::size_of::<DiscreteAtomSlot>()),
            })?;
        atom_slots.extend(atom_bindings.iter().map(|binding| {
            DiscreteAtomSlot::from_proposition(binding.identity, binding.proposition)
        }));
        let graph = Self {
            profile,
            extent,
            root,
            prepared_formula,
            nodes,
            atom_slots,
        };
        graph.view(limits)?;
        Ok(graph)
    }

    /// Returns the borrowed graph input with host identities unchanged.
    pub fn input(&self) -> DiscreteGraphInput<'_> {
        DiscreteGraphInput {
            edition: DISCRETE_GRAPH_V1,
            profile: self.profile.as_str(),
            extent: self.extent,
            root: self.root,
            prepared_formula: self.prepared_formula,
            nodes: &self.nodes,
            atom_slots: &self.atom_slots,
        }
    }

    /// Revalidates this owned projection under the caller's current limits.
    pub fn view(
        &self,
        limits: DiscreteGraphLimits,
    ) -> Result<DiscreteGraphView<'_>, DiscreteGraphImportError> {
        DiscreteGraphView::new(self.input(), limits).map_err(DiscreteGraphImportError::Graph)
    }
}

fn check_import_limits(
    nodes: usize,
    atoms: usize,
    work: u64,
    limits: DiscreteGraphLimits,
) -> Result<(), DiscreteGraphImportError> {
    let node_count = u64::try_from(nodes).map_err(|_| DiscreteGraphImportError::CountOverflow)?;
    if node_count > limits.max_nodes {
        return Err(DiscreteGraphImportError::Graph(
            DiscreteGraphError::NodeLimitExceeded {
                count: node_count,
                limit: limits.max_nodes,
            },
        ));
    }
    let atom_count = u64::try_from(atoms).map_err(|_| DiscreteGraphImportError::CountOverflow)?;
    if atom_count > limits.max_atom_slots {
        return Err(DiscreteGraphImportError::Graph(
            DiscreteGraphError::AtomSlotLimitExceeded {
                count: atom_count,
                limit: limits.max_atom_slots,
            },
        ));
    }
    if work > limits.max_work {
        return Err(DiscreteGraphImportError::Graph(
            DiscreteGraphError::WorkLimitExceeded {
                work,
                limit: limits.max_work,
            },
        ));
    }
    Ok(())
}

fn source_work(
    operands: impl Iterator<Item = [Option<super::graph::NodeId>; 2]>,
    atom_slots: usize,
    limits: DiscreteGraphLimits,
) -> Result<u64, DiscreteGraphImportError> {
    let mut work =
        u64::try_from(atom_slots).map_err(|_| DiscreteGraphImportError::CountOverflow)?;
    if work > limits.max_work {
        return Err(DiscreteGraphImportError::Graph(
            DiscreteGraphError::WorkLimitExceeded {
                work,
                limit: limits.max_work,
            },
        ));
    }
    for children in operands {
        let child_count = u64::try_from(children.into_iter().flatten().count())
            .map_err(|_| DiscreteGraphImportError::CountOverflow)?;
        let row_work = 1_u64
            .checked_add(child_count)
            .ok_or(DiscreteGraphImportError::CountOverflow)?;
        work = work
            .checked_add(row_work)
            .ok_or(DiscreteGraphImportError::CountOverflow)?;
        if work > limits.max_work {
            return Err(DiscreteGraphImportError::Graph(
                DiscreteGraphError::WorkLimitExceeded {
                    work,
                    limit: limits.max_work,
                },
            ));
        }
    }
    Ok(work)
}

fn check_bindings(bindings: &[DiscreteAtomBinding]) -> Result<(), DiscreteGraphImportError> {
    if bindings
        .windows(2)
        .any(|pair| pair[0].proposition >= pair[1].proposition)
    {
        return Err(DiscreteGraphImportError::AtomBindingsNotStrictlyOrdered);
    }
    Ok(())
}

fn reserve_nodes(count: usize) -> Result<Vec<DiscreteNode>, DiscreteGraphImportError> {
    let mut nodes = Vec::new();
    nodes
        .try_reserve_exact(count)
        .map_err(|_| DiscreteGraphImportError::AllocationFailure {
            requested_bytes: count.saturating_mul(core::mem::size_of::<DiscreteNode>()),
        })?;
    Ok(nodes)
}

fn binding_slot(
    proposition: PropositionId,
    row: u64,
    bindings: &[DiscreteAtomBinding],
) -> Result<u64, DiscreteGraphImportError> {
    let index = bindings
        .binary_search_by_key(&proposition, |binding| binding.proposition)
        .map_err(|_| DiscreteGraphImportError::MissingAtomBinding { row, proposition })?;
    u64::try_from(index).map_err(|_| DiscreteGraphImportError::CountOverflow)
}

fn finite_node(
    kind: NodeKind,
    row: u64,
    bindings: &[DiscreteAtomBinding],
) -> Result<DiscreteNodeKind, DiscreteGraphImportError> {
    let operand = |id: super::graph::NodeId| u64::from(id.0);
    let interval = |value: super::graph::Interval| DiscreteInterval {
        start: u64::from(value.start()),
        end: Some(u64::from(value.end())),
    };
    Ok(match kind {
        NodeKind::False => DiscreteNodeKind::False,
        NodeKind::True => DiscreteNodeKind::True,
        NodeKind::Proposition { proposition } => DiscreteNodeKind::Atom {
            slot: binding_slot(proposition, row, bindings)?,
        },
        NodeKind::Not { operand: child } => DiscreteNodeKind::Not {
            operand: operand(child),
        },
        NodeKind::And { left, right } => DiscreteNodeKind::And {
            left: operand(left),
            right: operand(right),
        },
        NodeKind::Or { left, right } => DiscreteNodeKind::Or {
            left: operand(left),
            right: operand(right),
        },
        NodeKind::Implies { left, right } => DiscreteNodeKind::Implies {
            left: operand(left),
            right: operand(right),
        },
        NodeKind::Equivalent { left, right } => DiscreteNodeKind::Equivalent {
            left: operand(left),
            right: operand(right),
        },
        NodeKind::Future {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Future {
            interval: interval(bounds),
            operand: operand(child),
        },
        NodeKind::Globally {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Globally {
            interval: interval(bounds),
            operand: operand(child),
        },
        NodeKind::Until {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Until {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
        NodeKind::Release {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Release {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
        NodeKind::Once {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Once {
            interval: interval(bounds),
            operand: operand(child),
        },
        NodeKind::Historically {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Historically {
            interval: interval(bounds),
            operand: operand(child),
        },
        NodeKind::StrongPrevious { operand: child } => DiscreteNodeKind::StrongPrevious {
            operand: operand(child),
        },
        NodeKind::Since {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Since {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
        NodeKind::Triggered {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Triggered {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
    })
}

fn infinite_node(
    kind: super::infinite::InfiniteNodeKind,
    row: u64,
    bindings: &[DiscreteAtomBinding],
) -> Result<DiscreteNodeKind, DiscreteGraphImportError> {
    use super::infinite::{InfiniteNodeKind as Kind, TemporalInterval};

    let operand = |id: super::graph::NodeId| u64::from(id.0);
    let interval = |value: TemporalInterval| match value {
        TemporalInterval::Closed(bounds) => DiscreteInterval {
            start: u64::from(bounds.start()),
            end: Some(u64::from(bounds.end())),
        },
        TemporalInterval::Unbounded(bounds) => DiscreteInterval {
            start: u64::from(bounds.start()),
            end: None,
        },
    };
    Ok(match kind {
        Kind::False => DiscreteNodeKind::False,
        Kind::True => DiscreteNodeKind::True,
        Kind::Proposition { proposition } => DiscreteNodeKind::Atom {
            slot: binding_slot(proposition, row, bindings)?,
        },
        Kind::Not { operand: child } => DiscreteNodeKind::Not {
            operand: operand(child),
        },
        Kind::And { left, right } => DiscreteNodeKind::And {
            left: operand(left),
            right: operand(right),
        },
        Kind::Or { left, right } => DiscreteNodeKind::Or {
            left: operand(left),
            right: operand(right),
        },
        Kind::Implies { left, right } => DiscreteNodeKind::Implies {
            left: operand(left),
            right: operand(right),
        },
        Kind::Equivalent { left, right } => DiscreteNodeKind::Equivalent {
            left: operand(left),
            right: operand(right),
        },
        Kind::Future {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Future {
            interval: interval(bounds),
            operand: operand(child),
        },
        Kind::Globally {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Globally {
            interval: interval(bounds),
            operand: operand(child),
        },
        Kind::Until {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Until {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
        Kind::Release {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Release {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
        Kind::Once {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Once {
            interval: interval(bounds),
            operand: operand(child),
        },
        Kind::Historically {
            interval: bounds,
            operand: child,
        } => DiscreteNodeKind::Historically {
            interval: interval(bounds),
            operand: operand(child),
        },
        Kind::StrongPrevious { operand: child } => DiscreteNodeKind::StrongPrevious {
            operand: operand(child),
        },
        Kind::Since {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Since {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
        Kind::Triggered {
            interval: bounds,
            left,
            right,
        } => DiscreteNodeKind::Triggered {
            interval: interval(bounds),
            left: operand(left),
            right: operand(right),
        },
    })
}

/// Typed refusal from lifting an older owned formula edition into the wide graph.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DiscreteGraphImportError {
    /// The host supplied a different number of prepared subformula labels than graph rows.
    SubformulaCount { nodes: usize, identities: usize },
    /// Atom bindings must be unique and sorted by proposition identity.
    AtomBindingsNotStrictlyOrdered,
    /// A formula proposition has no host-supplied slot identity.
    MissingAtomBinding {
        row: u64,
        proposition: PropositionId,
    },
    /// Import work or count conversion overflowed.
    CountOverflow,
    /// Reservation for an owned projection was refused.
    AllocationFailure { requested_bytes: usize },
    /// The lifted graph failed its regular typed validation.
    Graph(DiscreteGraphError),
}

impl core::fmt::Display for DiscreteGraphImportError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::SubformulaCount { nodes, identities } => write!(
                formatter,
                "graph has {nodes} rows but received {identities} subformula identities"
            ),
            Self::AtomBindingsNotStrictlyOrdered => {
                formatter.write_str("atom bindings must be unique and strictly ordered")
            }
            Self::MissingAtomBinding { row, proposition } => write!(
                formatter,
                "node row {row} proposition {} has no atom binding",
                proposition.0
            ),
            Self::CountOverflow => formatter.write_str("discrete graph import count overflow"),
            Self::AllocationFailure { requested_bytes } => write!(
                formatter,
                "cannot reserve {requested_bytes} bytes for the discrete graph"
            ),
            Self::Graph(error) => error.fmt(formatter),
        }
    }
}
