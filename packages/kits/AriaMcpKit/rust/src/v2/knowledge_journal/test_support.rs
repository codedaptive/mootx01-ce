//! Shared setup for this folder's tests: an admission at the Elevated
//! ceiling, and facts, drawers and tunnels carrying a given adjective bitmap.

use genius_locus_kit::EstateHandle;
use locus_kit::{adjectives::{AdjectiveExportability, AdjectiveSensitivity, State}, drawer::Drawer, kg_fact::KGFact, tunnel::Tunnel, tunnel_operational::TunnelKind};
use uuid::Uuid;

use super::V2KnowledgeJournalAdmission;

pub(super) const PUBLIC: i64 = AdjectiveExportability::Public as i64;

pub(super) fn admission(exportable_only: bool) -> V2KnowledgeJournalAdmission {
    V2KnowledgeJournalAdmission {
        estate_id: Uuid::nil(),
        estate_handle: EstateHandle::new([1; 16], 0, 0).unwrap(),
        caller_binding: "test".into(),
        maximum_sensitivity: AdjectiveSensitivity::Elevated,
        exportable_only,
        now_millis: 0,
        live_grant_id: None,
    }
}

pub(super) fn adjectives(state: State, sensitivity: AdjectiveSensitivity, exportability: i64) -> i64 {
    state.raw_value() | (sensitivity.raw_value() << 6) | (exportability << 12)
}

pub(super) fn fact(bitmap: i64) -> KGFact {
    let mut fact = KGFact::new("f".into(), "s".into(), "p".into(), "o".into(), String::new(), 0);
    fact.adjective_bitmap = bitmap;
    fact
}

pub(super) fn drawer(bitmap: i64) -> Drawer {
    let mut drawer = Drawer::new("d", "content", "node", "test", 0, "test");
    drawer.adjective_bitmap = bitmap;
    drawer
}

pub(super) fn edge(kind: TunnelKind, bitmap: i64) -> Tunnel {
    let mut tunnel = Tunnel::new("t".into(), "w".into(), "r".into(), "w".into(), "r".into(),
        "supersedes".into(), "test".into(), 0);
    tunnel.kind = kind;
    tunnel.adjective_bitmap = bitmap;
    tunnel
}
