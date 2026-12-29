// matrix/refresh/matrix_refresh_status.rs — the refresh owner's reported phase,
// generation, watermark and migration state.

use substrate_types::hlc::HLC;

#[derive(Clone, Debug)]
pub struct MatrixRefreshStatus {
    pub phase: String,
    pub generation: Option<String>,
    pub watermark: HLC,
    pub reason: Option<String>,
    pub migration_phase: String,
    pub reclaimed_bytes: i64,
}
impl Default for MatrixRefreshStatus {
    fn default() -> Self {
        Self {
            phase: "idle".into(),
            generation: None,
            watermark: HLC::ZERO,
            reason: None,
            migration_phase: "complete".into(),
            reclaimed_bytes: 0,
        }
    }
}
