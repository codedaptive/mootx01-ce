//! Test support for this crate's own integration tests (S-506): pub wrappers
//! over crate-internal items, with no behaviour of their own. Compiled only for
//! the crate's unit tests and under the dev-only `test-seams` feature, which the
//! crate's self dev-dependency enables; never product surface.
//!
//! - `memory_vault` — `MemoryVault` (the in-memory vault the resident service
//!   reads and writes).
//! - `service_over` — a `VaultResidentService` over a `MemoryVault`.
//! - `resident_service_seams` — `ResidentServiceSeams` (the service's manual
//!   cycles, state and hooks).
//! - `read_contained_vault_file` — the contained vault-file read.
//! - `read_contained_vault_file_after_open` — the contained read with a hook
//!   after the file's open.
//! - `from_ir_withholding` — `ObsidianAdapter`'s withholding write.
//! - `to_ir_before_read` — `ObsidianAdapter`'s import walk with a hook before
//!   each note's read.
//! - `create_contained_parent` — the vault write's parent creation and symlink
//!   check.
//! - `lstat_type`, `ensure_contained_directory`, `existing_bytes` — the export
//!   manifest's path checks and no-follow read.
//! - `lock_exclusive`, `replace_export_manifest` — the export manifest merge's
//!   unix lock and atomic replace (seams built on unix only).
//! - `stage_and_rename` — the exchange adapter's no-follow staged write.
//! - `publish_exclusive_with` — the exchange export's exclusive publish over a
//!   test's own link function.
//! - `CycleGate` — the resident's gate, one cycle at a time and the rest FIFO.
//! - `watcher_over`, `check_watcher_now`, `poll_watcher` — a `VaultWatcher`
//!   over a `MemoryVault`, its on-demand delivery and its undelivered poll
//!   (`SnapshotDelta`).
//! - `with_withholding_adapter`, `WithholdingVaultAdapterSeam`,
//!   `export_withholding`, `export_withholding_observing` — a `VaultBridge`
//!   over a test's own withholding adapter, and its withholding export (the
//!   observing one also withholds the paths its projection callback returns).

mod check_watcher_now;
mod create_contained_parent;
mod enqueue_missing_drawers;
mod enqueue_missing_drawers_between;
mod ensure_contained_directory;
mod existing_bytes;
mod export_withholding;
mod export_withholding_observing;
mod from_ir_withholding;
mod import_vault_in_window;
#[cfg(unix)]
mod lock_exclusive;
mod lstat_type;
mod memory_vault;
mod poll_watcher;
mod publish_exclusive;
mod read_contained_vault_file;
mod read_contained_vault_file_after_open;
#[cfg(unix)]
mod replace_export_manifest;
mod resident_service_seams;
mod service_over;
mod stage_and_rename;
mod to_ir_before_read;
mod watcher_over;
mod with_withholding_adapter;
mod withholding_vault_adapter_seam;

pub use crate::resident::cycle_gate::CycleGate;
pub use crate::resident::cycle_stage::CycleStage;
pub use crate::resident::import_stage::ImportStage;
pub use crate::resident::snapshot_delta::SnapshotDelta;
pub use check_watcher_now::check_watcher_now;
pub use create_contained_parent::create_contained_parent;
pub use enqueue_missing_drawers::enqueue_missing_drawers;
pub use enqueue_missing_drawers_between::enqueue_missing_drawers_between;
pub use ensure_contained_directory::ensure_contained_directory;
pub use existing_bytes::existing_bytes;
pub use export_withholding::export_withholding;
pub use export_withholding_observing::export_withholding_observing;
pub use from_ir_withholding::from_ir_withholding;
pub use import_vault_in_window::import_vault_in_window;
#[cfg(unix)]
pub use lock_exclusive::lock_exclusive;
pub use lstat_type::lstat_type;
pub use memory_vault::MemoryVault;
pub use poll_watcher::poll_watcher;
pub use publish_exclusive::publish_exclusive_with;
pub use read_contained_vault_file::read_contained_vault_file;
pub use read_contained_vault_file_after_open::read_contained_vault_file_after_open;
#[cfg(unix)]
pub use replace_export_manifest::replace_export_manifest;
pub use resident_service_seams::ResidentServiceSeams;
pub use service_over::service_over;
pub use stage_and_rename::stage_and_rename;
pub use to_ir_before_read::to_ir_before_read;
pub use watcher_over::watcher_over;
pub use with_withholding_adapter::with_withholding_adapter;
pub use withholding_vault_adapter_seam::WithholdingVaultAdapterSeam;
