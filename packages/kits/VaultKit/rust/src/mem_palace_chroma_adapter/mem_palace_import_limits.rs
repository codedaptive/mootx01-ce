use super::max_import_rows::MAX_IMPORT_ROWS;
use super::max_materialized_bytes::MAX_MATERIALIZED_BYTES;
use super::max_sqlite_vm_steps::MAX_SQLITE_VM_STEPS;
use super::max_tunnels_json_bytes::MAX_TUNNELS_JSON_BYTES;
use super::sqlite_progress_grain::SQLITE_PROGRESS_GRAIN;

/// The ceilings one MemPalace import may not cross.
///
/// Every default is sized against a REAL palace (`~/.mempalace`) rather than
/// invented — see each constant it defaults to for the observed figure and the
/// headroom factor. Defaults that reject a real palace would be a broken feature
/// rather than a control, so the headroom is deliberate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemPalaceImportLimits {
    /// See [`MAX_TUNNELS_JSON_BYTES`].
    pub max_tunnels_json_bytes: usize,
    /// See [`MAX_IMPORT_ROWS`].
    pub max_import_rows: usize,
    /// See [`MAX_MATERIALIZED_BYTES`].
    pub max_materialized_bytes: usize,
    /// See [`MAX_SQLITE_VM_STEPS`].
    pub max_sqlite_vm_steps: usize,
    /// See [`SQLITE_PROGRESS_GRAIN`].
    pub sqlite_progress_grain: usize,
}

impl Default for MemPalaceImportLimits {
    fn default() -> Self {
        Self {
            max_tunnels_json_bytes: MAX_TUNNELS_JSON_BYTES,
            max_import_rows: MAX_IMPORT_ROWS,
            max_materialized_bytes: MAX_MATERIALIZED_BYTES,
            max_sqlite_vm_steps: MAX_SQLITE_VM_STEPS,
            sqlite_progress_grain: SQLITE_PROGRESS_GRAIN,
        }
    }
}
