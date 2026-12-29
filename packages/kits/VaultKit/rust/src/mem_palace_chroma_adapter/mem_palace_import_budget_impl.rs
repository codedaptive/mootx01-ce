use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use rusqlite::Connection;

use super::mem_palace_import_budget::MemPalaceImportBudget;
use super::mem_palace_import_limits::MemPalaceImportLimits;
use crate::error::VaultKitError;

impl MemPalaceImportBudget {
    /// Start a fresh budget at `limits`.
    pub fn new(limits: MemPalaceImportLimits) -> Self {
        Self {
            limits,
            rows_read: 0,
            bytes_materialized: 0,
            progress_ticks: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// The ceilings this budget enforces.
    pub fn limits(&self) -> MemPalaceImportLimits {
        self.limits
    }

    pub fn install_progress_guard(&self, conn: &mut Connection) -> Result<(), VaultKitError> {
        let ticks = Arc::clone(&self.progress_ticks);
        let grain = self.limits.sqlite_progress_grain;
        let max_steps = self.limits.max_sqlite_vm_steps;
        conn.progress_handler(
            grain as std::os::raw::c_int,
            Some(move || (ticks.fetch_add(1, Ordering::Relaxed) + 1) * grain > max_steps),
        )
        .map_err(|e| VaultKitError::AdapterError(format!("install SQLite progress guard: {e}")))
    }

    /// Whether the progress guard has already tripped, so a SQLite error
    /// can be reported as the step limit by name instead of as SQLite's
    /// generic "interrupted" diagnostic.
    pub fn vm_step_limit_exceeded(&self) -> bool {
        self.progress_ticks.load(Ordering::Relaxed) * self.limits.sqlite_progress_grain
            > self.limits.max_sqlite_vm_steps
    }

    /// Charge one row and its column bytes, or fail naming the limit that
    /// was crossed and the value observed when it was crossed.
    pub fn charge_row(&mut self, byte_count: usize) -> Result<(), VaultKitError> {
        self.rows_read += 1;
        if self.rows_read > self.limits.max_import_rows {
            return Err(VaultKitError::AdapterError(format!(
                "MemPalace import limit exceeded: read {} SQLite rows, over the \
                 max_import_rows limit of {}. The palace is larger than this importer \
                 will materialize; raise MemPalaceImportLimits::max_import_rows to \
                 import it.",
                self.rows_read, self.limits.max_import_rows
            )));
        }
        self.bytes_materialized += byte_count;
        if self.bytes_materialized > self.limits.max_materialized_bytes {
            return Err(VaultKitError::AdapterError(format!(
                "MemPalace import limit exceeded: materialized {} bytes of SQLite column \
                 text, over the max_materialized_bytes limit of {}. Raise \
                 MemPalaceImportLimits::max_materialized_bytes to import this palace.",
                self.bytes_materialized, self.limits.max_materialized_bytes
            )));
        }
        Ok(())
    }

    /// Charge a whole file read against `max_tunnels_json_bytes`. Called
    /// with the size from the filesystem BEFORE the file is opened, so an
    /// oversized file is never read into memory at all.
    pub fn charge_tunnels_file(
        &mut self,
        byte_count: usize,
        path: &Path,
    ) -> Result<(), VaultKitError> {
        if byte_count > self.limits.max_tunnels_json_bytes {
            return Err(VaultKitError::AdapterError(format!(
                "MemPalace import limit exceeded: tunnels.json at {} is {} bytes, over the \
                 max_tunnels_json_bytes limit of {}. The file was not read. Raise \
                 MemPalaceImportLimits::max_tunnels_json_bytes to import this palace.",
                path.display(),
                byte_count,
                self.limits.max_tunnels_json_bytes
            )));
        }
        self.bytes_materialized += byte_count;
        if self.bytes_materialized > self.limits.max_materialized_bytes {
            return Err(VaultKitError::AdapterError(format!(
                "MemPalace import limit exceeded: materialized {} bytes after reading \
                 tunnels.json at {}, over the max_materialized_bytes limit of {}.",
                self.bytes_materialized,
                path.display(),
                self.limits.max_materialized_bytes
            )));
        }
        Ok(())
    }

    /// The error for a query the progress guard interrupted, naming the
    /// step limit rather than surfacing SQLite's generic diagnostic.
    pub fn step_limit_error(&self) -> VaultKitError {
        VaultKitError::AdapterError(format!(
            "MemPalace import limit exceeded: a SQLite query ran past the \
             max_sqlite_vm_steps limit of {} virtual-machine steps and was interrupted. \
             The palace's database is degenerate or hostile — a query plan that burns \
             steps without returning rows. Raise \
             MemPalaceImportLimits::max_sqlite_vm_steps only if the palace is known good.",
            self.limits.max_sqlite_vm_steps
        ))
    }

    /// Map a rusqlite error, reporting the step limit by name when the
    /// progress guard is what stopped the query.
    pub fn map_sql_error(&self, context: &str, e: rusqlite::Error) -> VaultKitError {
        if self.vm_step_limit_exceeded() {
            return self.step_limit_error();
        }
        VaultKitError::AdapterError(format!("{context}: {e}"))
    }
}
