use super::*;
use crate::STORAGE_LAYOUT_KIT_ID;

pub fn postgres_layout_version(storage: &PostgresStorage) -> StorageResult<i32> {
    storage
        .checkout()
        .and_then(|mut conn| {
            read_meta_version_if_present(conn.get_mut(), &format!("schema_version:{STORAGE_LAYOUT_KIT_ID}"))
        })
        .map_err(|e| e.redacted(&storage.pool.secret_forms))
}
