use super::*;

pub fn postgres_tables(client: &mut Client, schema: &SchemaDeclaration) -> StorageResult<()> {
    for table in &schema.tables {
        postgres_batch(client, &create_table_sql(table))?;
        for trigger in append_only_trigger_statements(table) {
            postgres_batch(client, &trigger)?;
        }
    }
    Ok(())
}
