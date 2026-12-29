//! `impl V2KnowledgeJournalAdmission`: the read gate and the visibility gates
//! the projection applies.

use locus_kit::{adjectives::{AdjectiveExportability, AdjectiveSensitivity, State}, drawer::Drawer, kg_fact::KGFact, tunnel::Tunnel, tunnel_operational::{TunnelKind, TunnelLifecycle}};

use crate::v2::read_under_grant_audit::ReadGate;

use super::V2KnowledgeJournalAdmission;

impl V2KnowledgeJournalAdmission {
    /// One read's gate: live exactly when a grant is.
    pub(super) fn read_gate(&self) -> ReadGate {
        ReadGate::new(self.estate_id, self.live_grant_id, self.live_grant_id.is_some())
    }
    pub(super) fn under_ceiling(&self, sensitivity: AdjectiveSensitivity) -> bool {
        sensitivity.raw_value() <= self.maximum_sensitivity.raw_value()
    }
    pub(super) fn exportable(&self, exportability: AdjectiveExportability) -> bool {
        !self.exportable_only || exportability == AdjectiveExportability::Public
    }
    /// Fact gate: ceiling and exportability.
    pub(super) fn fact_admitted(&self, fact: &KGFact) -> bool {
        self.under_ceiling(fact.adjective_sensitivity()) && self.exportable(fact.exportability())
    }
    /// Source gate: not tombstoned (timestamp or state), under the
    /// ceiling, and public when exportable-only. Applied to fact sources and
    /// to successor drawers alike.
    pub(super) fn source_visible(&self, drawer: &Drawer) -> bool {
        drawer.tombstoned_at.is_none() && drawer.state() != State::Tombstoned
            && self.under_ceiling(drawer.adjective_sensitivity()) && self.exportable(drawer.exportability())
    }
    /// Successor-edge gate in fact projection: a settled `supersedes` edge
    /// under the ceiling, public when exportable-only.
    pub(super) fn successor_edge_admitted(&self, tunnel: &Tunnel) -> bool {
        tunnel.kind == TunnelKind::Supersedes && tunnel.lifecycle() == TunnelLifecycle::Active
            && self.under_ceiling(tunnel.adjective_sensitivity()) && self.exportable(tunnel_exportability(tunnel))
    }
}

/// Bits 12-17 of the adjective bitmap, unknown raws falling back to `Private`.
/// The Rust LocusKit `Tunnel` has no such accessor, so the journal decodes the
/// field here.
fn tunnel_exportability(tunnel: &Tunnel) -> AdjectiveExportability {
    AdjectiveExportability::from_raw((tunnel.adjective_bitmap >> 12) & 0x3F)
}
