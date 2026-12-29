use super::*;

pub fn declared_table_exists(conn: &Connection, schema: &SchemaDeclaration) -> StorageResult<bool> {
    for table in &schema.tables {
        if main_base_table_exists(conn, &table.name)? {
            return Ok(true);
        }
    }
    Ok(false)
}
