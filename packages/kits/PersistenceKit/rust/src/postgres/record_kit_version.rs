use super::*;
use super::meta_version::write_meta_version;

pub fn record_kit_version(client: &mut Client, kit_id: &str, version: i32) -> StorageResult<()> {
    write_meta_version(client, &format!("schema_version:{kit_id}"), version)?;
    if version > read_meta_version(client, "schema_version")? {
        write_meta_version(client, "schema_version", version)?;
    }
    Ok(())
}
