// codechi:test zit
use persistence_kit::*;

use crate::inbound_sync_support::{minimal, row, stored};

#[test]
fn inbound_subject_not_subject_is_device_local() {
    let bit = 1i64 << 32;
    let other = 1i64 << 26;
    for path in ["insert_sync", "upsert_sync"] {
        let m = minimal();
        let sent = row(Some("same"), Some(TypedValue::Bitmap(bit | other)));
        if path == "insert_sync" {
            m.seam.row_store().insert_sync("drawers", sent).unwrap();
        } else {
            m.seam.row_store().upsert_sync("drawers", sent, &["id".into()]).unwrap();
        }
        assert_eq!(stored(&m, "drawers"), Some(other), "{path}: peer bit does not arrive");
    }
    let m = minimal();
    m.base.row_store().insert("drawers", row(Some("same"), Some(TypedValue::Bitmap(bit | other)))).unwrap();
    m.seam.row_store().upsert_sync("drawers", row(Some("same"), Some(TypedValue::Bitmap(other))), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers"), Some(bit | other), "same content keeps local bit");
    m.seam.row_store().upsert_sync("drawers", row(Some("changed"), Some(TypedValue::Bitmap(bit | other))), &["id".into()]).unwrap();
    assert_eq!(stored(&m, "drawers"), Some(other), "changed content clears local bit");
}
