use super::{run_pre_catalog_estate_steps, without_resident_daemon};

pub fn pre_catalog_estate_steps_report(now_ms: i64) -> Option<Result<(), String>> {
    without_resident_daemon(|| run_pre_catalog_estate_steps(now_ms))
}
