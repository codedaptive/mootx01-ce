// codechi:test rit
//! A re-grade synced from a peer is applied here, with this device's events, on both write paths.

use std::collections::BTreeMap;

use locus_kit::adjectives::{AdjectiveSensitivity, Trust};
use locus_kit::fact_source_regrade::INBOUND_ACTOR;
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::{ACCESS, REGRADED, UNTOUCHED, bits, fixture, regrade_events, row};

#[test]
fn a_regrade_synced_from_a_peer_is_applied_here_with_this_devices_events_on_both_write_paths() {
    for path in ["upsert_sync", "transaction"] {
        let f = fixture();
        let before: BTreeMap<&str, _> = REGRADED.iter().chain(UNTOUCHED.iter()).map(|id| (*id, row(&f.storage, "kg_facts", id))).collect();
        // The peer raised the source to elevated and its trust to derived; its
        // record is the stored row with the new adjective bitmap.
        let mut record = row(&f.storage, "drawers", &f.source.id);
        record.retain(|key, _| !key.starts_with("g_"));
        // Sensitivity is bits 6-11 and trust bits 18-23 (cookbook §2.3).
        let mut adjective = bits(&record, "adjectiveBitmap");
        adjective = (adjective & !(63 << 6)) | (AdjectiveSensitivity::Elevated.raw_value() << 6);
        adjective = (adjective & !(63 << 18)) | (Trust::Derived.raw_value() << 18);
        record.insert("adjectiveBitmap".into(), TypedValue::Bitmap(adjective));
        let seam = InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock());
        let deliver = || {
            if path == "upsert_sync" {
                seam.row_store().upsert_sync("drawers", record.clone(), &["id".into()]).unwrap();
            } else {
                seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                    txn.row_store().upsert_sync("drawers", record.clone(), &["id".into()]).map(|_| ())
                }).unwrap();
            }
        };
        deliver();
        for id in REGRADED {
            let fact = row(&f.storage, "kg_facts", id);
            assert_eq!(bits(&fact, "adjectiveBitmap"), (bits(&before[id], "adjectiveBitmap") & !ACCESS) | (adjective & ACCESS),
                "{path} {id}: the access fields follow the synced source");
            assert_eq!(bits(&fact, "operationalBitmap") & !KGFact::ACCESS_FLOOR_MASK, bits(&before[id], "operationalBitmap"));
            let regrade = regrade_events(&f, id);
            assert_eq!(regrade.len(), 1, "{path} {id}: this device records its own event");
            assert_eq!(regrade[0].actor, INBOUND_ACTOR);
        }
        for id in UNTOUCHED {
            assert_eq!(row(&f.storage, "kg_facts", id), before[id], "{path} {id}: unchanged");
        }
        // The same record again changes nothing and records nothing.
        deliver();
        for id in REGRADED { assert_eq!(regrade_events(&f, id).len(), 1, "{path} {id}: no second event"); }
    }
}
