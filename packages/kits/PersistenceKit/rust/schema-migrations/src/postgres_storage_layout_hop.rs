use crate::archive::move_estate_id_schemas;
use crate::audit_layout_ladder;
use crate::current_layout_report::current_layout_report;
use crate::estate::Estate;
use crate::ladder::Ladder;
use crate::layout_hop_target::LayoutHopTarget;
use crate::StorageLayoutUpgradeReport;
use persistence_kit::schema_migrations_seam::{
    ensure_reject_mutation_fn, pg_err_text, postgres_layout_version, postgres_layout_write,
    read_meta_version_if_present, record_kit_version, refuse_non_persistence_kit_postgres_store,
    AUDIT_CHRONO_INDEX, AUDIT_INDEX, AUDIT_PACKED_LAYOUT_PROBE, AUDIT_TABLE, BLOB_TABLE, META_TABLE,
};
use persistence_kit::{
    PostgresStorage, StorageError, StorageResult, STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION,
};
use postgres::Client;

const AUDIT_DROP_PACKED_INDEX: &str = r#"DROP INDEX IF EXISTS "_storagekit_audit_row_hlc""#;
const ADD_AUDIT_COLUMNS: &str = r#"ALTER TABLE "_storagekit_audit" ADD COLUMN IF NOT EXISTS "reason" TEXT;
ALTER TABLE "_storagekit_audit" ADD COLUMN IF NOT EXISTS "before_lattice_qid" BIGINT;
ALTER TABLE "_storagekit_audit" ADD COLUMN IF NOT EXISTS "after_lattice_qid" BIGINT NOT NULL DEFAULT 0"#;

impl LayoutHopTarget for PostgresStorage {
    fn stored_layout_version(&self) -> StorageResult<i32> {
        postgres_layout_version(self)
    }

    fn run_layout_hop(&self, stored: i32) -> StorageResult<StorageLayoutUpgradeReport> {
        postgres_layout_write(self, |client| {
            if !refuse_non_persistence_kit_postgres_store(client)? {
                return Ok(StorageLayoutUpgradeReport {
                    from_version: stored,
                    to_version: stored,
                    archived_relations: move_estate_id_schemas(client)?,
                });
            }
            let layout_key = format!("schema_version:{STORAGE_LAYOUT_KIT_ID}");
            if read_meta_version_if_present(client, &layout_key)? >= STORAGE_LAYOUT_VERSION {
                return Ok(current_layout_report());
            }
            upgrade_audit_layout(client)?;
            let archived_relations = move_estate_id_schemas(client)?;
            ensure_reject_mutation_fn(client)?;
            record_kit_version(client, STORAGE_LAYOUT_KIT_ID, STORAGE_LAYOUT_VERSION)?;
            Ok(StorageLayoutUpgradeReport {
                from_version: stored,
                to_version: STORAGE_LAYOUT_VERSION,
                archived_relations,
            })
        })
    }
}

fn upgrade_audit_layout(client: &mut Client) -> StorageResult<()> {
    let ddl = |e: postgres::Error| StorageError::BackendError {
        underlying: format!("ddl: {}", pg_err_text(&e)),
    };
    client.batch_execute(META_TABLE).map_err(ddl)?;
    let packed = client.query(AUDIT_PACKED_LAYOUT_PROBE, &[]).map_err(|e| StorageError::BackendError {
        underlying: format!("audit layout probe: {}", pg_err_text(&e)),
    })?;
    if packed.is_empty() {
        client.batch_execute(AUDIT_TABLE).map_err(ddl)?;
        client.batch_execute(ADD_AUDIT_COLUMNS).map_err(ddl)?;
        client.batch_execute(AUDIT_DROP_PACKED_INDEX).map_err(ddl)?;
    } else {
        Estate::Packed(client).migrate(&audit_layout_ladder())?;
    }
    for sql in [AUDIT_INDEX, AUDIT_CHRONO_INDEX, BLOB_TABLE] {
        client.batch_execute(sql).map_err(ddl)?;
    }
    Ok(())
}
