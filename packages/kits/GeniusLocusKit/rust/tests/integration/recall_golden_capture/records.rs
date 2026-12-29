// How one fixture's recall outputs are recorded: hit labels, bodies, score
// columns and the per-case JSON value.

use std::collections::HashMap;

use genius_locus_kit::recall::{GLKRecallResult, RecallScoreVector};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};

use super::support::GoldenFixture;

/// `d<n>` by drawer id, from every row the estate holds sorted on
/// (event time, body); the latest event time, from which calls are timed.
pub(super) fn labels(fixture: &GoldenFixture) -> (HashMap<String, String>, i64) {
    let estate = fixture.coord.estate_for(&fixture.handle).expect("estate");
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    frame.limit = Some(1_000_000);
    let rows = estate.recall(frame, i64::MAX / 4).collect_all();
    let mut keys: Vec<(i64, String)> = rows.iter().map(|d| (d.event_time, d.content.clone())).collect();
    keys.sort();
    keys.dedup();
    let index: HashMap<(i64, String), usize> = keys.iter().cloned().enumerate().map(|(i, k)| (k, i)).collect();
    let by_id = rows.iter().map(|d| (d.id.clone(), format!("d{}", index[&(d.event_time, d.content.clone())]))).collect();
    (by_id, keys.last().map_or(0, |k| k.0))
}

fn fnv64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3))
}

fn body_record(body: &str) -> String {
    if body.len() <= 96 { body.to_string() } else { format!("len={} fnv64={:016x}", body.len(), fnv64(body.as_bytes())) }
}

fn score_record(v: &RecallScoreVector) -> String {
    [v.locus, v.bm25, v.vector, v.field_fit, v.co_occurrence, v.temporal, v.graph, v.preference,
     v.redundancy_penalty, v.final_score, v.dense, v.span, v.cross]
        .iter().map(|x| format!("{:08x}", x.to_bits())).collect::<Vec<_>>().join(" ")
}

pub(super) fn result_record(result: &Result<GLKRecallResult, String>, labels: &HashMap<String, String>) -> serde_json::Value {
    match result {
        Err(e) => serde_json::json!({ "error": e }),
        Ok(r) => serde_json::json!({
            "hits": r.hits.iter().map(|hit| serde_json::json!([
                labels.get(&hit.id).cloned().unwrap_or_else(|| "unlabelled".into()),
                hit.drawer.as_ref().map(|d| body_record(&d.content)),
                score_record(&hit.score),
            ])).collect::<Vec<_>>(),
            "degraded": r.degraded_stages,
            "withheld": r.withheld_by_sensitivity,
        }),
    }
}
