//! NoSyncEngine: passthrough backend. enable returns AlreadyEnabled
//! on repeat calls; push/pull return NotEnabled before enable, then
//! empty receipts; subscribe returns a receiver whose sender is
//! dropped immediately rather than a long-lived never-emitting receiver.
//!
//! Used when sync is structurally not wanted (development,
//! tests, deployments without iCloud or federation).

mod no_sync_engine;
mod no_sync_engine_sync_engine;

pub use no_sync_engine::NoSyncEngine;
