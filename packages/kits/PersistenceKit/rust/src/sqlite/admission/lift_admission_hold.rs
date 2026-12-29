use rusqlite::config::DbConfig;
use rusqlite::Connection;

use crate::sqlite::{apply_cache_and_temp_store, map_sql_err, run_deferred_setup};
use crate::{EstateConfiguration, StorageResult};

pub(super) fn lift_admission_hold(conn: &Connection, config: &EstateConfiguration) -> StorageResult<()> {
    conn.execute_batch("PRAGMA query_only = 0")
        .map_err(|e| map_sql_err(e, "<activate>"))?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, false)
        .map_err(|e| map_sql_err(e, "<activate>"))?;
    run_deferred_setup(conn, config.sqlite_synchronous)?;
    apply_cache_and_temp_store(conn, config)
}
