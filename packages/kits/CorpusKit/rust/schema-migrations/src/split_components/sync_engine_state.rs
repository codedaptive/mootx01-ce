// sync_engine_state.rs: `sync_engine_state`, the sync-engine-state component at the split.

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

/// The sync-engine-state component at the split.
pub(super) fn sync_engine_state() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitSyncEngineState",
        1,
        vec![TableDeclaration::new(
            "corpus_sync_engine_state",
            vec![
                ColumnDeclaration::text("engine_kind"),
                ColumnDeclaration::text("initialization_state"),
            ],
            vec!["engine_kind".to_string()],
        )],
    )
}
