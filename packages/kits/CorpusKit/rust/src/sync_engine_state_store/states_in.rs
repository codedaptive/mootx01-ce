use super::{operational, CorpusSyncEngineInitializationState, CorpusSyncEngineKind, TABLE};
use persistence_kit::{RowStore, StorageResult, TypedValue};
use std::collections::BTreeMap;

pub(super) fn states_in(rows: &dyn RowStore) -> StorageResult<BTreeMap<CorpusSyncEngineKind, CorpusSyncEngineInitializationState>> {
    let mut states = BTreeMap::new();
    for row in rows.query(TABLE, None, &[], None, None)? {
        let kind = match row.get("engine_kind") {
            Some(TypedValue::Text(kind)) if kind == "federation" => CorpusSyncEngineKind::Federation,
            _ => return Err(operational("unsupported or unreadable stored sync engine kind")),
        };
        let state = match row.get("initialization_state") {
            Some(TypedValue::Text(state)) if state == "initializationIntent" => CorpusSyncEngineInitializationState::InitializationIntent,
            Some(TypedValue::Text(state)) if state == "initialized" => CorpusSyncEngineInitializationState::Initialized,
            _ => return Err(operational("unreadable stored sync initialization state")),
        };
        states.insert(kind, state);
    }
    Ok(states)
}
