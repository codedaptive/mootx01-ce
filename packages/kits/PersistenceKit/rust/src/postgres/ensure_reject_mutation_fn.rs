use super::*;

const REJECT_MUTATION_SOURCE: &str = "SELECT p.prosrc FROM pg_catalog.pg_proc p
             JOIN pg_catalog.pg_namespace n ON n.oid = p.pronamespace
             WHERE n.nspname = $1 AND p.proname = '_storagekit_reject_mutation' AND p.prokind = 'f' AND p.pronargs = 0";

pub fn ensure_reject_mutation_fn(client: &mut Client) -> StorageResult<()> {
    note_statement(REJECT_MUTATION_SOURCE);
    let existing = client
        .query_opt(REJECT_MUTATION_SOURCE, &[&ESTATE_SCHEMA_NAME])
        .map_err(|e| map_pg_err(e, "pg_proc"))?;
    if existing.is_some_and(|row| row.get::<_, &str>(0) == REJECT_MUTATION_BODY) {
        return Ok(());
    }
    note_statement(&REJECT_MUTATION_FN);
    client.batch_execute(&REJECT_MUTATION_FN).map_err(|e| StorageError::BackendError {
        underlying: format!("ddl: {}", pg_err_text(&e)),
    })
}
