//! A re-import onto a pending head: the refused update is counted and the import runs on.

use locus_kit::{adjectives::State, drawer::Drawer};
use vault_kit::VaultBridge;

use super::pending_head_support::{all_drawers, pending_head_fixture, reimport_onto_pending};

// MARK: - Refused update onto a pending head (R-205, S-38)
//
// The head of a lineage is in Pending. A re-import that supersedes it is refused by
// GeniusLocusKit's state gate with `VerbError::DisciplineViolation`. The bulk import path
// counts that refusal in `ImportReport::drawers_skipped_partial_write`, keeps importing the
// rest of the vault, and writes its receipt with the count. The refused head is left as it was.

/// The refused update is counted, not raised. The import returns Ok, the counts say what
/// happened, and the pending head is unchanged.
#[test]
fn reimport_onto_pending_head_counts_refused_update() {
    let mut fx = pending_head_fixture("refused-count");
    let report = reimport_onto_pending(&mut fx)
        .unwrap_or_else(|e| panic!("a refused update must not abort the import: {e:?}"));

    assert_eq!(report.drawers_skipped_partial_write, 1, "the refused update must be counted");
    assert_eq!(report.drawers_written, 1, "second.md is a new lineage and must be written");
    assert_eq!(report.drawers_updated, 0, "a refused update is not an update");
    assert_eq!(report.items_skipped, 0, "a refused update is not a skipped item");

    let lineage: Vec<Drawer> = all_drawers(&fx.coord.lock().unwrap(), &fx.handle)
        .into_iter()
        .filter(|d| d.lineage_id == fx.lineage_id)
        .collect();
    assert_eq!(lineage.len(), 1, "the refused update must leave the lineage with its one drawer");
    assert_eq!(
        lineage[0].adjective_bitmap & 63,
        State::Pending.raw_value(),
        "the head must still be pending"
    );
    assert_eq!(lineage[0].content.trim(), "v1", "the head must still hold the v1 content");
}

/// The import runs past the refused update: the new note is written, and the run files its
/// own receipt.
#[test]
fn import_continues_past_refused_update_to_receipt() {
    let mut fx = pending_head_fixture("continues");
    reimport_onto_pending(&mut fx)
        .unwrap_or_else(|e| panic!("the import must continue past the refused update: {e:?}"));

    let contents: Vec<String> = all_drawers(&fx.coord.lock().unwrap(), &fx.handle)
        .into_iter()
        .map(|d| d.content)
        .collect();
    assert!(
        contents.iter().any(|c| c.contains("the second note arrives")),
        "research/second.md must be written after the refused update; estate content: {contents:?}"
    );

    let receipts = fx
        .coord
        .lock()
        .unwrap()
        .diary_entries(&fx.handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts");
    let texts: Vec<&str> = receipts.iter().map(|r| r.entry.as_str()).collect();
    assert_eq!(receipts.len(), 2, "the re-import must file its own receipt; receipts: {texts:?}");
    assert!(
        receipts
            .iter()
            .all(|r| r.entry.contains("\"operation\":\"vault-import\"")),
        "every import receipt names the vault-import operation; receipts: {texts:?}"
    );
}

/// The re-import's receipt carries the refused count, with the key in the same position as
/// the Swift receipt.
#[test]
fn import_receipt_carries_nonzero_drawers_skipped_partial_write() {
    let mut fx = pending_head_fixture("receipt-count");
    reimport_onto_pending(&mut fx)
        .unwrap_or_else(|e| panic!("the import must continue past the refused update: {e:?}"));

    let receipts = fx
        .coord
        .lock()
        .unwrap()
        .diary_entries(&fx.handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .expect("read receipts");
    let texts: Vec<&str> = receipts.iter().map(|r| r.entry.as_str()).collect();
    let refused_run = receipts
        .iter()
        .find(|r| r.entry.contains("\"drawersSkippedPartialWrite\":1"))
        .unwrap_or_else(|| panic!("no receipt carries drawersSkippedPartialWrite:1; receipts: {texts:?}"));
    assert!(
        refused_run.entry.contains("\"drawersWritten\":1"),
        "the re-import receipt must count second.md as written: {}",
        refused_run.entry
    );
    assert!(
        refused_run.entry.contains("\"drawersUpdated\":0"),
        "the re-import receipt must count no update: {}",
        refused_run.entry
    );
    assert!(
        refused_run
            .entry
            .contains("\"drawersSkippedPartialWrite\":1,\"occurredAt\":\""),
        "receipt lacks the Swift key order between drawersSkippedPartialWrite and occurredAt: {}",
        refused_run.entry
    );
}
