// codechi:test rit
//! The import receipt and default-wing routing. Encode enqueue is not
//! asserted here: the in-memory coordinator registers no corpus, so
//! enqueued stays 0.

use super::super::*;
use super::support::*;
use crate::drawer_mapping::DrawerMapping;
use crate::sha256_hex::sha256_hex;
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
};
use std::sync::Arc;


#[test]
fn receipt_carries_digest_and_counts() {
    let (coordinator, handle) = open_estate();
    let report = {
        let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
        bridge
            .import_seed(
                &fixture_seed_path(),
                &handle,
                None,
                NOW,
                None,
                genius_locus_kit::EncodeSpeed::Foreground,
            )
            .expect("import succeeds")
    };

    // Digest is the SHA-256 of the exact input bytes.
    let data = std::fs::read(fixture_seed_path()).expect("fixture readable");
    let expected = sha256_hex(&data);
    assert_eq!(report.seed_sha256, expected);

    let receipts: Vec<_> = coordinator
        .lock()
        .unwrap()
        .recall_diary_entries(&handle)
        .expect("diary")
        .into_iter()
        .filter(|e| e.agent_name == crate::vault_bridge::VaultBridge::RECEIPT_AGENT_NAME)
        .collect();
    assert_eq!(receipts.len(), 1);
    let receipt = &receipts[0];
    assert_eq!(receipt.topic, "vault-receipt");
    assert_eq!(receipt.filed_at, NOW);
    assert!(receipt.entry.contains("\"operation\":\"json-import\""));
    assert!(receipt.entry.contains("\"seedName\":\"fixture-valid-seed\""));
    assert!(receipt.entry.contains("\"drawersWritten\":3"));
    assert!(receipt.entry.contains("\"factsWritten\":2"));
    assert!(receipt.entry.contains("\"tunnelsCreated\":2"));
    assert!(receipt
        .entry
        .contains(&format!("\"seedSha256\":\"{expected}\"")));
}

#[test]
fn no_receipt_on_failure() {
    let (coordinator, handle) = open_estate();

    let mut occupying = CaptureFrame::new(
        "occupies r0001",
        CaptureChannel::ImportedFile,
        "rm",
        LatticeAnchor::udc("000"),
        "test",
        "no-embedding",
    );
    occupying.lineage_id = Some(DrawerMapping::lineage_id("r0001"));
    coordinator
        .lock()
        .unwrap()
        .capture(&handle, occupying, NOW)
        .expect("capture");

    {
        let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
        let _ = bridge.import_seed(
            &fixture_seed_path(),
            &handle,
            None,
            NOW,
            None,
            genius_locus_kit::EncodeSpeed::Foreground,
        );
    }

    let receipts: Vec<_> = coordinator
        .lock()
        .unwrap()
        .recall_diary_entries(&handle)
        .expect("diary")
        .into_iter()
        .filter(|e| e.agent_name == crate::vault_bridge::VaultBridge::RECEIPT_AGENT_NAME)
        .collect();
    assert!(receipts.is_empty());
}

#[test]
fn default_wing_routes_records_omitting_wing() {
    let (coordinator, handle) = open_estate();
    {
        let mut bridge = JsonImportBridge::new(Arc::clone(&coordinator));
        bridge
            .import_seed(
                &fixture_seed_path(),
                &handle,
                Some("SeedWing"),
                NOW,
                None,
                genius_locus_kit::EncodeSpeed::Foreground,
            )
            .expect("import succeeds");
    }

    let frame = RecallFrame {
        filter_chain: vec![Filter::Unconfirmed],
        hydration_level: HydrationLevel::Structured,
        limit: Some(100),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    let coordinator = coordinator.lock().unwrap();
    let drawers = coordinator.recall(&handle, frame, NOW).expect("recall");
    let r2 = drawers
        .iter()
        .find(|d| d.lineage_id == DrawerMapping::lineage_id("r0002"))
        .expect("r0002 present");
    let names = crate::drawer_mapping::resolve_drawer_node_names(
        &coordinator,
        &handle,
        std::slice::from_ref(r2),
    );
    assert_eq!(
        names.get(&r2.parent_node_id).map(|(w, _)| w.as_str()),
        Some("SeedWing")
    );
}
