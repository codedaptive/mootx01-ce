//! Physical storage maintenance — WAL checkpoint + page reclamation.
//!
//! The shared-content migration (1.1) retires legacy tables through
//! declared schema migrations, which moves their pages to the SQLite
//! freelist but does NOT shrink the database file; this surface returns
//! those pages to the filesystem.
//!
//! Per-backend contract:
//!
//! | Behaviour                  | SQLite            | PostgreSQL      | InMemory |
//! |----------------------------|-------------------|-----------------|----------|
//! | estimated_reclaimable_bytes| freelist×page_size| 0               | 0        |
//! |                            |  + WAL file bytes |                 |          |
//! | perform_maintenance        | checkpoint+VACUUM | no-op (server-  | no-op    |
//! |                            |                   |  managed)       |          |
//! | quiescence check           | rejects when a    | n/a             | n/a      |
//! |                            |  txn is open      |                 |          |
//! | disk-capacity check        | preflight against | n/a             | n/a      |
//! |                            |  live-page bytes  |                 |          |
//!
//! The API lives on the `Storage` trait (defaulted methods) rather than a
//! separate trait because Rust trait objects cannot be capability-probed at
//! runtime; the default is the explicit "backend does not implement physical
//! maintenance" no-op.

mod maintenance_error;
mod maintenance_phase;
mod maintenance_progress;
mod maintenance_report;

pub use maintenance_error::MaintenanceError;
pub use maintenance_phase::MaintenancePhase;
pub use maintenance_progress::MaintenanceProgress;
pub use maintenance_report::MaintenanceReport;
