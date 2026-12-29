use super::*;

pub fn sqlite_indices(conn: &Connection, schema: &SchemaDeclaration) -> StorageResult<()> {
    for index in &schema.indices {
        sqlite_batch(conn, &create_index_sql(index)?)?;
    }
    Ok(())
}
