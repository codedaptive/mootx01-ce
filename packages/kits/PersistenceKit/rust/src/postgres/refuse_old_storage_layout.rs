use super::*;

const SCHEMAS_HOLDING_A_RELATION: &str = "SELECT n.nspname::text FROM pg_catalog.pg_namespace n \
     WHERE EXISTS (SELECT 1 FROM pg_catalog.pg_class c WHERE c.relnamespace = n.oid \
                   AND c.relkind IN ('r', 'p', 'v', 'm', 'S', 'f', 'i', 'I'))";

pub(super) fn refuse_old_storage_layout(client: &mut Client) -> StorageResult<bool> {
    if refuse_non_persistence_kit_store(client)? {
        require_current_storage_layout(client)?;
        let packed = client.query(audit_packed_layout_probe::AUDIT_PACKED_LAYOUT_PROBE, &[])
            .map_err(|e| StorageError::BackendError {
                underlying: format!("audit layout probe: {}", pg_err_text(&e)),
            })?;
        if !packed.is_empty() {
            return Err(audit_packed_layout_refusal());
        }
        return Ok(false);
    }
    let schemas = client.query(SCHEMAS_HOLDING_A_RELATION, &[])
        .map_err(|e| map_pg_err(e, "pg_namespace"))?;
    if schemas.iter().any(|row| is_estate_id_schema_name(row.get(0))) {
        return Err(crate::storage_layout::storage_layout_refusal(0));
    }
    Ok(true)
}

fn audit_packed_layout_refusal() -> StorageError {
    StorageError::BackendUnavailable {
        reason: "the PostgreSQL audit table _storagekit_audit has the hlc_packed audit layout; \
                 run `mootx01 upgrade` to convert it (PERSISTENCEKIT_SPEC B-10)"
            .to_string(),
    }
}
