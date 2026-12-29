use super::*;

pub fn postgres_indices(client: &mut Client, schema: &SchemaDeclaration) -> StorageResult<()> {
    for index in &schema.indices {
        postgres_batch(client, &create_index_sql(index, schema)?)?;
    }
    Ok(())
}
