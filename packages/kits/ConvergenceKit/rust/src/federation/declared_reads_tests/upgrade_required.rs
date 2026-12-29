// codechi:test zit
use super::support::*;
use super::*;

#[test]
fn enable_reports_schema_upgrade_required() {
    let rows = [
        ("federation ledger at 7", 7),
        ("declared table without ledger row", 0),
        ("federation ledger at 9", 9),
    ];
    let mut failed = Vec::new();
    for (label, version) in rows {
        let result = std::panic::catch_unwind(|| {
            let storage = raw_storage(false);
            let current = fed_sync_schema_declaration();
            let schema = match version {
                0 => SchemaDeclaration::new("other-kit", 1, vec![current.tables[0].clone()]),
                7 => SchemaDeclaration::new(
                    current.kit_id.clone(),
                    7,
                    current.tables.iter().filter(|table| table.name != "_fed_outbound_fence").cloned().collect(),
                ),
                _ => SchemaDeclaration::new(current.kit_id.clone(), 9, current.tables.clone()),
            };
            storage.migrate(&schema).unwrap_or_else(|e| panic!("{label}: prepare storage: {e}"));
            let mut engine = FederationSyncEngine::new(
                Arc::new(LocalIdentity::generate()), Arc::new(FederationRelay::new()),
            );
            let error = engine.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), storage)
                .expect_err("enable must refuse the incompatible schema");
            if version == 9 {
                assert!(matches!(error, SyncError::SchemaNewerThanBuild { ref detail }
                    if detail == "ensure _fed_sync_meta: schema mismatch: expected v8, got v9"
                        && !detail.contains("mootx01 upgrade")),
                    "{label}: unexpected error: {error:?}");
                assert_eq!(error.to_string(), "schema newer than this build: ensure _fed_sync_meta: schema mismatch: expected v8, got v9", "{label}");
            } else {
                assert!(matches!(error, SyncError::SchemaUpgradeRequired { ref detail }
                    if detail == "ensure _fed_sync_meta: frozen schema requires migration: ConvergenceKitFederation; run mootx01 upgrade"),
                    "{label}: unexpected error: {error:?}");
                assert_eq!(error.to_string(), "schema upgrade required: ensure _fed_sync_meta: frozen schema requires migration: ConvergenceKitFederation; run mootx01 upgrade", "{label}");
            }
            assert!(matches!(engine.push(), Err(SyncError::NotEnabled)), "{label}: push after failed enable");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
