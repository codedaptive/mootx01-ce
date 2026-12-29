use super::*;

pub fn sqlite_tables(conn: &Connection, schema: &SchemaDeclaration) -> StorageResult<()> {
    for table in &schema.tables {
        sqlite_batch(conn, &create_table_sql(table))?;
        for trigger in append_only_triggers(table) {
            sqlite_batch(conn, &trigger)?;
        }
    }
    Ok(())
}
