use super::{states_in, CorpusSyncEngineInitializationState, CorpusSyncEngineKind, TABLE};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

/// CorpusKit-owned durable engine initialization records, retained when an engine is disabled.
pub struct CorpusSyncEngineStateStore { storage: Arc<dyn Storage> }

impl CorpusSyncEngineStateStore {
    pub fn open_for_storage(storage: &Arc<dyn Storage>) -> CorpusKitResult<Self> {
        crate::open_current_schemas::open_current_schemas(storage.as_ref(), &[Self::schema_declaration()], &[])?;
        Ok(Self { storage: Arc::clone(storage) })
    }

    /// The standalone v1 declaration. The state is an enum encoded as text, not a noun boolean.
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new("CorpusKitSyncEngineState", 1, vec![TableDeclaration::new(
            TABLE,
            vec![ColumnDeclaration::text("engine_kind"), ColumnDeclaration::text("initialization_state")],
            vec!["engine_kind".into()],
        )])
    }

    pub fn state(&self, kind: CorpusSyncEngineKind) -> CorpusKitResult<Option<CorpusSyncEngineInitializationState>> {
        Ok(states_in(self.storage.row_store().as_ref()).map_err(|e| store_unavailable("sync engine state read", e))?.get(&kind).copied())
    }

    pub(crate) fn intent(&self, kind: CorpusSyncEngineKind) -> CorpusKitResult<()> {
        if self.state(kind)? != Some(CorpusSyncEngineInitializationState::Initialized) {
            self.write(kind, CorpusSyncEngineInitializationState::InitializationIntent)?;
        }
        Ok(())
    }

    pub(crate) fn initialized(&self, kind: CorpusSyncEngineKind) -> CorpusKitResult<()> {
        self.write(kind, CorpusSyncEngineInitializationState::Initialized)
    }

    fn write(&self, kind: CorpusSyncEngineKind, state: CorpusSyncEngineInitializationState) -> CorpusKitResult<()> {
        let kind = match kind { CorpusSyncEngineKind::Federation => "federation" };
        let state = match state {
            CorpusSyncEngineInitializationState::InitializationIntent => "initializationIntent",
            CorpusSyncEngineInitializationState::Initialized => "initialized",
        };
        self.storage.row_store().upsert(TABLE, BTreeMap::from([
            ("engine_kind".into(), TypedValue::Text(kind.into())),
            ("initialization_state".into(), TypedValue::Text(state.into())),
        ]), &["engine_kind".into()]).map_err(|e| store_unavailable("sync engine state write", e))?;
        Ok(())
    }
}
