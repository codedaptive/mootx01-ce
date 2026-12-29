//! The palace receipt carries `drawersSkippedPartialWrite` in the Swift receipt's position.

use std::sync::{Arc, Mutex};

use vault_kit::DrawerMapping;

use super::support::{
    import, open_on_held_storage, pend_head, receipts, relabel_chroma_palace, write_chroma_palace,
    ALPHA,
};
use crate::common::TempPath;

/// The palace receipt carries `drawersSkippedPartialWrite` between `tunnelsCreated` and
/// `occurredAt`, the position the Swift receipt uses. Both the clean run (0) and the refused run
/// (1) are checked.
#[test]
fn palace_receipt_carries_drawers_skipped_partial_write() {
    let palace = TempPath::dir("palace-receipt-partial-write");
    write_chroma_palace(palace.path(), "public");
    let (coord, handle, storage) = open_on_held_storage();
    let coord = Arc::new(Mutex::new(coord));

    let clean = import(&coord, &handle, palace.path()).expect("fixture: import 1 must succeed");
    let clean_receipts = receipts(&coord.lock().unwrap(), &handle);
    assert_eq!(clean_receipts.len(), 1, "import 1 files one receipt; receipts: {clean_receipts:?}");
    let expected_tail = format!(
        "\"tunnelsCreated\":{},\"drawersSkippedPartialWrite\":0,\"occurredAt\":\"",
        clean.tunnels_created
    );
    assert!(
        clean_receipts[0].contains(&expected_tail),
        "the clean receipt lacks `{expected_tail}`: {}",
        clean_receipts[0]
    );
    assert!(
        clean_receipts[0].contains("\"operation\":\"palace-bridge-import\""),
        "the clean receipt names the palace import: {}",
        clean_receipts[0]
    );

    pend_head(&coord.lock().unwrap(), &handle, &storage, DrawerMapping::lineage_id(ALPHA));
    relabel_chroma_palace(palace.path(), "private");
    import(&coord, &handle, palace.path())
        .unwrap_or_else(|e| panic!("a refused update must not abort the import: {e:?}"));

    let texts = receipts(&coord.lock().unwrap(), &handle);
    assert_eq!(texts.len(), 2, "the refused re-import files its own receipt; receipts: {texts:?}");
    let refused = texts
        .iter()
        .find(|t| t.contains("\"drawersSkippedPartialWrite\":1"))
        .unwrap_or_else(|| panic!("no receipt carries drawersSkippedPartialWrite:1; receipts: {texts:?}"));
    assert!(
        refused.contains("\"drawersSkippedPartialWrite\":1,\"occurredAt\":\""),
        "the refused receipt lacks the key order between drawersSkippedPartialWrite and occurredAt: {refused}"
    );
    assert!(
        refused.contains("\"operation\":\"palace-bridge-import\""),
        "the refused receipt names the palace import: {refused}"
    );
}
