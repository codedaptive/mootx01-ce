use super::*;

pub fn declared_table_exists(client: &mut Client, schema: &SchemaDeclaration) -> StorageResult<bool> {
    for table in &schema.tables {
        if estate_base_table_exists(client, &table.name)? {
            return Ok(true);
        }
    }
    Ok(false)
}
