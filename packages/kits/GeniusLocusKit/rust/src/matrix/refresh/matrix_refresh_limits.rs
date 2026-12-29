// matrix/refresh/matrix_refresh_limits.rs — the audit, cell and source-row
// budgets one refresh pass may use.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatrixRefreshLimits {
    pub audit_events: usize,
    pub cells: usize,
    pub source_rows: usize,
}
impl Default for MatrixRefreshLimits {
    fn default() -> Self {
        Self {
            audit_events: 1_000_000,
            cells: 1_000_000,
            source_rows: 1_000_000,
        }
    }
}
