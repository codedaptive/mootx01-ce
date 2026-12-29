//! commands/run_dreaming_cycle.rs — `run_dreaming_cycle`, the one call from `mootx01 dream` into the dreaming runner.

use aria_mcp::dream_runner::{DreamRunError, DreamRunResult};
use aria_mcp::estate_registry::EstateOpening;
use persistence_kit::EstateEncryptionConfig;

pub fn run_dreaming_cycle(
    estate_path: &str,
    owner: &str,
    opening: EstateOpening,
    encryption_config: EstateEncryptionConfig,
    now_epoch_secs: f64,
    session_id: &str,
    after_open: impl FnOnce() -> Result<(), String>,
) -> Result<DreamRunResult, DreamRunError> {
    aria_mcp::dream_runner::run_one_dreaming_cycle_with_after_open(
        estate_path,
        owner,
        opening,
        encryption_config,
        now_epoch_secs,
        session_id,
        after_open,
    )
}
