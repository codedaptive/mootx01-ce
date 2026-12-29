use std::collections::BTreeMap;

use observer_sink::MetricRow;

/// Delta-derived rates from the latest two samples per metric: returns
/// `(rpc_rate, cpu_pct)`. Each is `None` when fewer than two samples exist or the two timestamps do not advance.
pub(super) fn server_rates(
    latest_by_name: &BTreeMap<String, (MetricRow, Option<MetricRow>)>,
) -> (Option<f64>, Option<f64>) {
    let rpc_rate = latest_by_name.get("server.rpc_count").and_then(|(newer, older)| {
        older.as_ref().and_then(|o| {
            let wall = newer.ts_epoch - o.ts_epoch;
            if wall > 0.0 {
                Some((newer.value - o.value).max(0.0) / wall)
            } else {
                None
            }
        })
    });
    let cpu_pct = latest_by_name.get("server.cpu_user_ms").and_then(|(newer, older)| {
        older.as_ref().and_then(|o| {
            let wall_ms = (newer.ts_epoch - o.ts_epoch) * 1000.0;
            if wall_ms > 0.0 {
                Some((100.0_f64).min(((newer.value - o.value).max(0.0) / wall_ms * 100.0).max(0.0)))
            } else {
                None
            }
        })
    });
    (rpc_rate, cpu_pct)
}
