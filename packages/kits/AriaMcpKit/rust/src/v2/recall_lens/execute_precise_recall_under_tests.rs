// codechi:test rit
use std::collections::BTreeMap;
use locus_kit::adjectives::AdjectiveSensitivity;
use crate::estate_registry::EstateRegistry;
use super::{execute_precise_recall_under, V2PreciseRecallFailure, V2RecallLensOperation, V2RecallLensRequest};

#[test]
fn precise_recall_refuses_a_different_operation() {
    let registry = EstateRegistry::new_inmemory();
    let request = V2RecallLensRequest { operation: V2RecallLensOperation::LensKeystones, estate_id: None, values: BTreeMap::new() };
    let coordinator = registry.default.coord.lock().unwrap();
    assert!(matches!(execute_precise_recall_under(&coordinator, &registry.default.handle, &request, 1_000, Some(AdjectiveSensitivity::Elevated)), Err(V2PreciseRecallFailure::Unavailable)));
}
