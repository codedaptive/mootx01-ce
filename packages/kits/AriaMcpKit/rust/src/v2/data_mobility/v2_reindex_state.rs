//! `V2ReindexState`: the outcome of a reindex.

use super::V2MaintenanceReport;

#[derive(Debug, Clone, PartialEq, Eq)] pub enum V2ReindexState { Running, AlreadyRunning, Rebuilt(V2MaintenanceReport) }
