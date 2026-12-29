//! The service unit and task names: one table.

/// §6 unit names (plain conventional names — no reverse-DNS off Apple).
pub const DAEMON_UNIT: &str = "mootx01.service";
pub const MGR_UNIT: &str = "mootx01-mgr.service";

/// §6 Windows Task Scheduler task names.
pub const DAEMON_TASK: &str = "mootx01";
pub const MGR_TASK: &str = "mootx01-mgr";
