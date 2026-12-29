// codechi:test rit
//! Liveness: the inbound `device_local_bits` rule for `kg_facts` follows Cluster A membership.

use std::collections::BTreeMap;
use locus_kit::inbound_sync::device_local_bits;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;

use super::support::*;

// --- Inbound device-local bits for kg_facts ----------------------------------

/// The inbound device-local rule for `kg_facts`. A fact that is not living
/// on arrival must carry bit 14, because its vectors are no longer owed. Every raw
/// outside Cluster A, undeclared raws 4 to 15 included, must set bit 14 the way
/// raw 32 does.
#[test]
fn sp4_v5_inbound_fact_bit14_follows_cluster_a_membership() {
    let (_store, _estate, storage) = in_memory_estate("sp4-v5");
    let mut mismatches = Vec::new();
    for raw in RAW_RANGE {
        let values = BTreeMap::from([
            ("adjectiveBitmap".to_string(), TypedValue::Bitmap(raw)),
            ("operationalBitmap".to_string(), TypedValue::Bitmap(0)),
        ]);
        let out = device_local_bits("kg_facts", values, storage.row_store().as_ref()).expect("device_local_bits");
        let operational = match out.get("operationalBitmap") {
            Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v,
            other => panic!("operationalBitmap should be an integer, got {other:?}"),
        };
        let set = operational & KGFact::FACT_VECTORS_INDEXED_FLAG != 0;
        let expected = !SP4_LIVING_RAWS.contains(&raw);
        if set != expected {
            mismatches.push(format!("inbound fact at raw {raw}: bit 14 = {set}, ruling expects {expected}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
