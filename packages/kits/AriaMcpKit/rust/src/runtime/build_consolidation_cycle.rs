use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Build the consolidation-sweep cycle (signal 11) for `handle`.
/// Each fire runs one bounded `consolidation_sweep_report` pass under the
/// default `ConsolidationConfig` with no candidate-limit override; the
/// sweep persists its vague drawers itself and the closure returns only the
/// report.
pub fn build_consolidation_cycle(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
) -> Option<
    Arc<
        dyn Fn() -> Result<
                genius_locus_kit::brain::consolidation_cycle::ConsolidationSweepReport,
                String,
            > + Send
            + Sync,
    >,
> {
    let sweep_coord = Arc::clone(coord);
    Some(Arc::new(move || {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as i64;
        match sweep_coord.lock() {
            Ok(coord) => coord
                .consolidation_sweep_report(
                    &handle,
                    now_ms,
                    &genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig::default(),
                    None,
                )
                .map_err(|e| format!("{e:?}")),
            Err(e) => Err(format!("coordinator lock poisoned: {e}")),
        }
    }))
}
