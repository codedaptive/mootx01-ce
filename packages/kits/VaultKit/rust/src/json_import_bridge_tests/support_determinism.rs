//! Shared setup for the determinism harness tests: the canonical seed and
//! the port-neutral estate inventory the harness script compares.

use super::support::NOW;
use crate::sha256_hex::sha256_hex;
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use uuid::Uuid;

/// The canonical determinism seed — every record carries an EXPLICIT
/// wing so the inventory never depends on the ports' default-wing
/// naming. Shared verbatim across ports.
pub(super) const DETERMINISM_SEED: &str = r#"{"format_version": 1, "name": "determinism-harness", "records": [
          {"id": "d1", "content": "determinism record one", "event_time": "2026-03-01T08:00:00Z", "wing": "HarnessA", "room": "alpha/one", "kind": "prose", "sensitivity": "normal", "exportability": "private"},
          {"id": "d2", "content": "determinism record two", "event_time": "2026-03-01T09:30:00.250Z", "wing": "HarnessA", "room": "alpha/two", "kind": "transcript", "sensitivity": "elevated", "exportability": "public"},
          {"id": "d3", "content": "determinism record three", "event_time": "2026-03-02T10:00:00Z", "wing": "HarnessB", "room": "beta/one", "kind": "code", "sensitivity": "restricted", "exportability": "private"},
          {"id": "d4", "content": "determinism record four", "event_time": "2026-03-03T11:15:00Z", "wing": "HarnessB", "room": "beta/one", "kind": "list", "sensitivity": "normal", "exportability": "private"}],
         "facts": [
          {"subject": "harness", "predicate": "counts", "object": "four", "record_id": "d1"},
          {"subject": "harness", "predicate": "spans", "object": "two wings", "record_id": "d3"}],
         "tunnels": [
          {"from": "d2", "to": "d1", "kind": "supersedes", "label": "chain"},
          {"from": "d4", "to": "d3", "kind": "references"}]}"#;

/// Canonical, sorted, port-neutral inventory of the estate's imported
/// drawers, facts, and tunnels. Format pinned byte-identical across ports.
pub(super) fn canonical_inventory(coordinator: &EstateCoordinator, handle: &EstateHandle) -> String {
    let frame = RecallFrame {
        filter_chain: vec![
            Filter::CurrentlyBelieve,
            Filter::Any(vec![
                Filter::UserConfirmed,
                Filter::Unconfirmed,
                Filter::AutomatedConfirmedOnly,
            ]),
            Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
            Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
        ],
        hydration_level: HydrationLevel::Full,
        limit: Some(1_000_000),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let drawers = coordinator.recall(handle, frame, NOW).expect("recall");
    let node_names =
        crate::drawer_mapping::resolve_drawer_node_names(coordinator, handle, &drawers);
    let mut lineage_by_row_id: std::collections::HashMap<String, Uuid> =
        std::collections::HashMap::new();
    let mut lines: Vec<String> = Vec::new();

    for drawer in &drawers {
        lineage_by_row_id.insert(drawer.id.clone(), drawer.lineage_id);
        let empty = (String::new(), String::new());
        let (wing, room) = node_names.get(&drawer.parent_node_id).unwrap_or(&empty);
        let content_hash = sha256_hex(drawer.content.as_bytes());
        lines.push(format!(
            "drawer|{}|{}|{}|{}|{}|{}|{}|{}",
            drawer.lineage_id, // uuid Display is lowercase-hyphenated
            wing,
            room,
            drawer.content_kind().raw_value(),
            drawer.adjective_sensitivity().raw_value(),
            drawer.exportability().raw_value(),
            drawer.event_time,
            content_hash
        ));
    }

    for fact in coordinator.recall_kg_facts(handle).expect("facts") {
        let anchor = lineage_by_row_id
            .get(&fact.source_drawer_id)
            .map(|u| u.to_string())
            .unwrap_or_default();
        lines.push(format!(
            "fact|{}|{}|{}|{}",
            fact.subject, fact.predicate, fact.object, anchor
        ));
    }

    // Tunnels: union over the wings the drawers landed in; synthetic
    // containment tunnels (node-topology echoes) are excluded.
    // including_restricted=true — the sanctioned widening (same as
    // vault export's private scope): the default Normal-tier ceiling
    // would hide tunnels touching restricted drawers, and the harness
    // must inventory EVERYTHING the seed built.
    let mut wings: Vec<String> = drawers
        .iter()
        .filter_map(|d| node_names.get(&d.parent_node_id).map(|(w, _)| w.clone()))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    wings.sort();
    for wing in &wings {
        for tunnel in coordinator
            .recall_tunnels_with_ceiling(handle, wing, true)
            .expect("tunnels")
            .iter()
            .filter(|t| t.added_by != "nodeTopologyProvider")
        {
            let src = tunnel
                .source_drawer_id
                .as_ref()
                .and_then(|id| lineage_by_row_id.get(id))
                .map(|u| u.to_string())
                .unwrap_or_default();
            let tgt = tunnel
                .target_drawer_id
                .as_ref()
                .and_then(|id| lineage_by_row_id.get(id))
                .map(|u| u.to_string())
                .unwrap_or_default();
            lines.push(format!(
                "tunnel|{}|{}/{}|{}/{}|{}|{}|{}",
                tunnel.kind.raw_value(),
                tunnel.source_wing,
                tunnel.source_room,
                tunnel.target_wing,
                tunnel.target_room,
                tunnel.label,
                src,
                tgt
            ));
        }
    }

    lines.sort();
    format!("{}\n", lines.join("\n"))
}
