// codechi:test rit
//! Vectors for the crate-only projection helpers of the production
//! memory-list snapshot provider: the inventory's capture-provenance admission
//! and the public projection's Unicode subject cap and missing-subject
//! omission, pinned through the service's revision. Unit tests because both
//! helpers are crate-only.

use std::collections::HashMap;

use locus_kit::adjectives::AdjectiveExportability;
use locus_kit::inventory_snapshot_decode::{
    InventorySnapshotDrawer, InventorySnapshotEntry, InventorySnapshotNode,
};
use serde_json::Map;
use uuid::Uuid;

use super::project_complete_inventory::project_complete_inventory;
use super::public_projection;
use crate::v2::memory_list::{
    self, MemoryListAuthorization, MemoryListError, MemoryListFilter, MemoryListRequest,
    MemoryListService, MemoryListSnapshot, MemoryListSnapshotProvider, MemoryListSnapshotRow,
};

/// The inventory admits a drawer by LocusKit's fail-closed decode of its
/// capture provenance: Normal (0) and Elevated (16) are listed; Restricted
/// (32), Secret (48) and the undeclared raws 8 and 63, which decode to Secret,
/// are not.
#[test]
fn capture_provenance_admits_only_raw_normal_and_elevated() {
    let raws = [0_i64, 16, 32, 48, 8, 63];
    let ids: Vec<Uuid> = (1..=raws.len())
        .map(|n| Uuid::parse_str(&format!("{n:08}-0000-4000-8000-000000000000")).unwrap())
        .collect();
    let entries = raws.iter().zip(&ids).map(|(raw, id)| {
        let mut entry = inventory_entry(*id, AdjectiveExportability::Public, 1_700_000_000_000);
        entry.drawer.provenance = raw << 30;
        entry
    }).collect();
    let listed: Vec<Uuid> = project_complete_inventory(
        entries,
        &inventory_nodes(),
        "Agentic Memory",
        None,
        None,
        None,
        |_| "2023-11-14T22:13:20Z".to_owned(),
    )
    .unwrap()
    .iter()
    .map(|row| row.memory_id)
    .collect();
    assert_eq!(listed, vec![ids[0], ids[1]]);
}

#[derive(Clone)]
struct ProjectionProvider {
    estate_id: Uuid,
    authorization: MemoryListAuthorization,
    snapshot: MemoryListSnapshot,
}

impl MemoryListSnapshotProvider for ProjectionProvider {
    fn authorize(&self, _: Option<Uuid>) -> Result<MemoryListAuthorization, MemoryListError> {
        Ok(self.authorization.clone())
    }

    fn capture_authorized_inventory(
        &self,
        _: &MemoryListAuthorization,
        _: &str,
        _: Option<&str>,
        _: Option<MemoryListFilter>,
    ) -> Result<MemoryListSnapshot, MemoryListError> {
        Ok(self.snapshot.clone())
    }

    fn revalidate(&self, _: &MemoryListAuthorization) -> Result<(), MemoryListError> {
        Ok(())
    }
}

fn projection_page(
    projection: Map<String, serde_json::Value>,
    filter: Option<MemoryListFilter>,
) -> memory_list::MemoryListPage {
    let estate_id = Uuid::parse_str("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa").unwrap();
    let memory_id = Uuid::parse_str("10000000-0000-4000-8000-000000000000").unwrap();
    let wing_id = Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap();
    let room_id = Uuid::parse_str("22222222-2222-4222-8222-222222222222").unwrap();
    let authorization = MemoryListAuthorization {
        caller_binding: "caller-binding-a".to_owned(),
        context_id: "context-42".to_owned(),
        policy_version: "policy-v3".to_owned(),
    };
    let snapshot = MemoryListSnapshot {
        estate_id,
        authorization_generation: "authorization-generation-7".to_owned(),
        drawer_rows: 1,
        node_rows: 3,
        serialized_row_bytes: 1024,
        rows: vec![MemoryListSnapshotRow {
            memory_id,
            // 2023-11-14T22:13:20Z in epoch milliseconds, the instant the
            // projection's event_time string renders.
            event_time: 1_700_000_000_000,
            ancestry_ids: vec![wing_id, room_id],
            ancestry_names: vec!["Agentic Memory".to_owned(), "inbox".to_owned()],
            eligibility_state: "current".to_owned(),
            visibility_state: "bulk_exportable".to_owned(),
            projection,
        }],
    };
    let provider = ProjectionProvider {
        estate_id,
        authorization,
        snapshot,
    };
    let request = MemoryListRequest {
        estate_id: Some(provider.estate_id),
        wing: "Agentic Memory".to_owned(),
        room: Some("inbox".to_owned()),
        filter,
        limit: 200,
        cursor: None,
    };
    MemoryListService::new(provider, estate_id)
        .list(request, 1_700_000_000_000)
        .unwrap()
}

#[test]
fn production_projection_caps_unicode_subject_before_payload_and_revision() {
    let memory_id = Uuid::parse_str("10000000-0000-4000-8000-000000000000").unwrap();
    let oversized = "🙂".repeat(513);
    let projection = public_projection(memory_id, "2023-11-14T22:13:20Z", Some("user"), Some(&oversized), false);
    let subject = projection["subject"].as_str().unwrap();
    assert_eq!(subject.chars().count(), 512);
    assert_eq!(subject, "🙂".repeat(512));

    let capped = public_projection(memory_id, "2023-11-14T22:13:20Z", Some("user"), Some(subject), false);
    let oversized_page = projection_page(projection, None);
    let capped_page = projection_page(capped, None);
    assert_eq!(oversized_page.memories, capped_page.memories);
    assert_eq!(
        oversized_page.memories[0]["memory_id"],
        serde_json::json!(memory_id.hyphenated().to_string())
    );
    assert_eq!(
        oversized_page.memories[0]["provenance"],
        serde_json::json!("user")
    );
    assert_eq!(
        oversized_page.memories[0]["subject"],
        serde_json::json!("🙂".repeat(512))
    );
    assert_eq!(oversized_page.revision, capped_page.revision);
    assert_eq!(
        oversized_page.revision,
        "197a764c88a8d4b5e685523f7021d7ab1bbc27389249c46b5b0cc723d2d7d7a4"
    );
}

/// Exportability is adjective bits 12-17, a separate axis from bulk
/// sensitivity (bits 6-11). A Normal drawer is bulk-visible whether it is
/// Public or Private, so the bulk gate alone cannot keep private drawers out
/// of an exportable listing; the selector must test the exportability bits.
#[test]
fn exportable_selector_keeps_public_drawers_and_drops_private_normal_ones() {
    let public_id = Uuid::parse_str("10000000-0000-4000-8000-000000000000").unwrap();
    let private_id = Uuid::parse_str("20000000-0000-4000-8000-000000000000").unwrap();
    let nodes = inventory_nodes();
    let entries = vec![
        inventory_entry(public_id, AdjectiveExportability::Public, 1_700_000_000_000),
        inventory_entry(private_id, AdjectiveExportability::Private, 1_700_000_000_000),
    ];
    let listed = |filter: Option<MemoryListFilter>| -> Vec<Uuid> {
        project_complete_inventory(
            entries.clone(),
            &nodes,
            "Agentic Memory",
            None,
            filter,
            None,
            |_| "2023-11-14T22:13:20Z".to_owned(),
        )
        .unwrap()
        .iter()
        .map(|row| row.memory_id)
        .collect()
    };
    // Control first: without the selector both drawers are bulk-visible and listed.
    assert_eq!(listed(None), vec![public_id, private_id]);
    assert_eq!(listed(Some(MemoryListFilter::Exportable)), vec![public_id]);
}

#[test]
fn production_missing_subject_projection_omits_provenance_and_pins_revision() {
    let memory_id = Uuid::parse_str("10000000-0000-4000-8000-000000000000").unwrap();
    let projection = public_projection(memory_id, "2023-11-14T22:13:20Z", Some("user"), None, true);
    assert!(!projection.contains_key("provenance"));
    assert!(!projection.contains_key("subject"));
    let page = projection_page(projection, Some(MemoryListFilter::MissingSubject));
    assert!(!page.memories[0].contains_key("provenance"));
    assert_eq!(
        page.memories[0]["memory_id"],
        serde_json::json!(memory_id.hyphenated().to_string())
    );
    assert_eq!(
        page.memories[0]["fetch"]["tool"],
        serde_json::json!("moot_memory_get")
    );
    assert_eq!(
        page.revision,
        "5a18be9447e8d3494f77b391ab14a5c32caf2b60914adfbb5403c5fc9e6ffdc6"
    );
}

/// The three-level inventory the selector and precision tests share: one
/// estate, one wing, one room, so every drawer's ancestry resolves.
fn inventory_nodes() -> HashMap<Uuid, InventorySnapshotNode> {
    let root_id = Uuid::parse_str("01000000-0000-4000-8000-000000000000").unwrap();
    let wing_id = Uuid::parse_str("02000000-0000-4000-8000-000000000000").unwrap();
    let room_id = inventory_room_id();
    let node = |id: Uuid, parent_id: Option<Uuid>, name: &str, depth: i32| InventorySnapshotNode {
        id,
        parent_id,
        display_name: name.to_owned(),
        lookup_name: name.to_lowercase(),
        depth,
        lifecycle: 0,
        tombstoned_at: None,
    };
    HashMap::from([
        (root_id, node(root_id, None, "Estate", 0)),
        (wing_id, node(wing_id, Some(root_id), "Agentic Memory", 1)),
        (room_id, node(room_id, Some(wing_id), "inbox", 2)),
    ])
}

fn inventory_room_id() -> Uuid {
    Uuid::parse_str("03000000-0000-4000-8000-000000000000").unwrap()
}

fn inventory_entry(
    memory_id: Uuid,
    exportability: AdjectiveExportability,
    event_time: i64,
) -> InventorySnapshotEntry {
    InventorySnapshotEntry {
        drawer: InventorySnapshotDrawer {
            id: memory_id.hyphenated().to_string(),
            lineage_id: memory_id,
            parent_node_id: inventory_room_id(),
            filed_at: 1_700_000_000_000,
            event_time,
            tombstoned_at: None,
            provenance: 0,
            // Sensitivity bits 6-11 stay 0 (Normal, bulk-visible); only the
            // exportability field at bits 12-17 differs between the two rows.
            adjective_bitmap: exportability.raw_value() << 12,
            subject: Some("subject".to_owned()),
        },
        room: "inbox".to_owned(),
        wing: "Agentic Memory".to_owned(),
        root: "Estate".to_owned(),
    }
}

/// The typed event time is the drawer's milliseconds, carried unchanged into
/// the row the listing sorts. The projection's `event_time` string is that
/// instant rendered to the second, so 123 ms renders as the whole second.
#[test]
fn row_keeps_millisecond_event_time_and_projects_it_to_the_second() {
    let memory_id = Uuid::parse_str("10000000-0000-4000-8000-000000000000").unwrap();
    let entries = vec![inventory_entry(
        memory_id,
        AdjectiveExportability::Public,
        1_700_000_000_123,
    )];
    let rows = project_complete_inventory(
        entries,
        &inventory_nodes(),
        "Agentic Memory",
        None,
        None,
        None,
        crate::result_composer::iso8601_flex,
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].event_time, 1_700_000_000_123);
    assert_eq!(
        rows[0].projection["event_time"],
        crate::result_composer::iso8601_flex(1_700_000_000_000)
    );
}
