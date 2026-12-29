//! `render_s6_stats`: the S6 dataset stats surface.

use super::{ComposedResult, TabularStatsData, SEP};

/// Render the S6 dataset stats surface.
pub fn render_s6_stats(data: &TabularStatsData) -> ComposedResult {
    let header = format!(
        "dataset {} \"{}\": {} rows, {} columns",
        data.dataset_id, data.dataset_name, data.total_rows, data.total_columns
    );
    let mut lines = vec![header];
    for col in &data.columns {
        let mut parts = vec![
            col.name.clone(),
            format!("count={}", col.count),
            format!("nulls={}", col.nulls),
            format!("distinct={}", col.distinct),
        ];
        if let Some(min) = &col.min { parts.push(format!("min={}", min)); }
        if let Some(max) = &col.max { parts.push(format!("max={}", max)); }
        if let Some(mean) = &col.mean { parts.push(format!("mean={}", mean)); }
        if let Some(sd) = &col.stddev { parts.push(format!("stddev={}", sd)); }
        lines.push(parts.join(SEP));
    }
    ComposedResult { text: lines.join("\n"), structured: None }
}
