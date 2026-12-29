//! `RecallTraceJob`: the `recall-trace` stream's job payload, one per recall.

use locus_kit::recall_trace_item::RecallTraceItem;

use super::RecallTraceJobRow;

/// The payload of one job on the per-estate queue's `recall-trace` stream: the
/// trace rows of one external-origin recall, exactly as `insert_recall_traces_at`
/// writes them, plus the recall's `now`.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq)]
pub struct RecallTraceJob {
    pub rows: Vec<RecallTraceJobRow>,
    pub recalled_at_millis: i64,
}

impl RecallTraceJob {
    /// The queue stream the trace jobs travel on, beside `"dreaming"`.
    pub const STREAM_ID: &'static str = "recall-trace";

    /// A job carrying `items` for the recall at `recalled_at_millis`.
    pub fn new(items: &[RecallTraceItem], recalled_at_millis: i64) -> Self {
        let rows = items
            .iter()
            .map(|item| RecallTraceJobRow {
                id: item.id.clone(),
                target: item.target.clone(),
                recalled_at: item.recalled_at.clone(),
                score: item.score,
                operational_bitmap: item.operational_bitmap,
                door: item.door.clone(),
                composition: item.composition.clone(),
                lane_ranks: item.lane_ranks.clone(),
            })
            .collect();
        Self { recalled_at_millis, rows }
    }

    /// The job's rows as the `RecallTraceItem`s `insert_recall_traces_at` takes.
    pub fn items(&self) -> Vec<RecallTraceItem> {
        self.rows
            .iter()
            .map(|row| RecallTraceItem {
                id: row.id.clone(),
                target: row.target.clone(),
                recalled_at: row.recalled_at.clone(),
                score: row.score,
                operational_bitmap: row.operational_bitmap,
                door: row.door.clone(),
                composition: row.composition.clone(),
                lane_ranks: row.lane_ranks.clone(),
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "recall_trace_job_tests.rs"] mod tests;
