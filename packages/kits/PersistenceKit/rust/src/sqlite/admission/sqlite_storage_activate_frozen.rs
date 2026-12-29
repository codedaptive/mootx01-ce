use super::OpenPhase;
use crate::sqlite::{apply_cache_and_temp_store, apply_connection_pragmas, SqliteStorage};
use crate::{StorageError, StorageResult};

impl SqliteStorage {
    pub fn activate_frozen(&self) -> StorageResult<()> {
        let _turn = self.tx_coord.write_turn();
        let mut inner = self.inner.lock().map_err(|_| StorageError::BackendError {
            underlying: "activate_frozen: the connection lock is poisoned".into(),
        })?;
        let state = match inner.phase {
            OpenPhase::Frozen(_) => return Ok(()),
            OpenPhase::Ordinary | OpenPhase::Activated(_) => {
                return Err(StorageError::BackendError {
                    underlying: "activate_frozen: needs an admitted storage; this storage is already writable".into(),
                });
            }
            OpenPhase::Admitted(state) => state,
        };
        inner.refuse_inside_read_snapshot("activate_frozen")?;
        apply_connection_pragmas(&inner.conn, self.config.sqlite_synchronous)?;
        apply_cache_and_temp_store(&inner.conn, &self.config)?;
        inner.phase = OpenPhase::Frozen(state);
        Ok(())
    }
}
