// codechi:test rit
//! Inbound lookups find the other spelling.

use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::inbound_sync::{InboundSyncStorage, DRAWER_MASK};
use persistence_kit::Storage;
use persistence_kit::types::TypedValue;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, each_backend, lookup, plant, rows, record, bits};

// MARK: - 10. Inbound lookups

/// An inbound drawer row whose id is the other spelling of a held drawer keeps this device's local
/// bits, read from the held row. The check reads every row in either spelling, so it does not
/// assume where the arrival is written.
#[test]
fn inbound_lookups_match_other_spelling() {
    each_backend("inbound_lookups_match_other_spelling", |backend| {
        let h = lookup(backend);
        plant(&h, VECTOR_UPPER);
        h.store.set_span_indexed_at(VECTOR_UPPER, NOW).expect("span the held drawer");
        // The arrival is the held row's record under the other spelling, carrying every device-local bit.
        let mut arrival = record(&h, "drawers", VECTOR_UPPER);
        arrival.insert("id".to_string(), TypedValue::Text(VECTOR_LOWER.to_string()));
        arrival.insert("operationalBitmap".to_string(), TypedValue::Bitmap(DRAWER_MASK));
        let inbound = InboundSyncStorage::new(h.storage.clone(), crate::support::fixed_clock::fixed_clock());
        let stored = inbound.row_store().insert_sync("drawers", arrival);
        assert!(stored.is_ok(), "{backend:?}: the arrival is stored");
        let stored_rows = rows(&h, "drawers", "id", &[VECTOR_UPPER, VECTOR_LOWER]);
        assert!(!stored_rows.is_empty(), "{backend:?}: the arrival is stored");
        for row in &stored_rows {
            assert_eq!(bits(row.get("operationalBitmap")) & DRAWER_MASK, DrawerFeatureFlags::SPAN_INDEXED,
                       "{backend:?}: every row for the drawer keeps this device's local bit");
        }
    });
}
