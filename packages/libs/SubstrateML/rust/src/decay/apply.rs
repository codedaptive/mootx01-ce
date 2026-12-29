// decay/apply.rs
//
// `apply`: Apply exponential decay to every cell.

use intellectus_lib::{report, StatSample};

use crate::viz_graph_signals::VizGraphSignals;

use super::DecayingMatrix;

/// Apply exponential decay to every cell. `now_seconds` is the
/// current HLC physical_time (in seconds). If `now_seconds <=
/// matrix.last_decay_time_seconds` this is a no-op (decay never
/// goes backward).
///
/// VizGraph telemetry: when monitoring is enabled, emits
/// `VizGraphSignals::EDGE_DECAYED_WEIGHT` with the applied decay factor
/// (1.0 when no-op). Tagged by estate, matrix dimensions, and elapsed
/// seconds. Off-path is a single AtomicBool load + branch.
///
/// # Parameters
/// - `estate`: Estate identifier tag for VizGraph telemetry.
/// - `ts`: Caller-supplied epoch seconds. Never read a clock here.
pub fn apply(matrix: &mut DecayingMatrix, now_seconds: i64,
             estate: &str, ts: f64) {
    let dt = (now_seconds - matrix.last_decay_time_seconds) as f64;
    if dt <= 0.0 {
        // No-op: elapsed time is zero or negative. Emit factor = 1.0 so
        // the Topology view knows a decay check ran but nothing changed.
        let rows_str = matrix.rows.to_string();
        let cols_str = matrix.cols.to_string();
        report!({
            let mut tags = std::collections::HashMap::new();
            tags.insert("estate".to_string(), estate.to_string());
            tags.insert("matrix_rows".to_string(), rows_str.clone());
            tags.insert("matrix_cols".to_string(), cols_str.clone());
            tags.insert("elapsed_seconds".to_string(), "0".to_string());
            StatSample::metric(
                VizGraphSignals::EDGE_DECAYED_WEIGHT.to_string(),
                1.0,
                tags,
                ts,
            )
        });
        return;
    }
    let factor = (-dt * std::f64::consts::LN_2 / matrix.half_life_seconds).exp();
    for v in matrix.values.iter_mut() {
        *v *= factor;
    }
    matrix.last_decay_time_seconds = now_seconds;

    // VizGraph emit: edge.decayed_weight — decay pass complete.
    // Value = the multiplicative factor applied to every cell
    // (0 < factor ≤ 1.0). The Topology view refreshes edge-weight
    // rendering when the factor deviates significantly from 1.0.
    let rows_str = matrix.rows.to_string();
    let cols_str = matrix.cols.to_string();
    let elapsed_str = (dt as i64).to_string();
    report!({
        let mut tags = std::collections::HashMap::new();
        tags.insert("estate".to_string(), estate.to_string());
        tags.insert("matrix_rows".to_string(), rows_str.clone());
        tags.insert("matrix_cols".to_string(), cols_str.clone());
        tags.insert("elapsed_seconds".to_string(), elapsed_str.clone());
        StatSample::metric(
            VizGraphSignals::EDGE_DECAYED_WEIGHT.to_string(),
            factor,
            tags,
            ts,
        )
    });
}
