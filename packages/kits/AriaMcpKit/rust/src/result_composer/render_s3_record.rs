//! `render_s3_record`: the S3 full-record shape.

use super::{ComposedResult, FullRecordData};

/// Render the S3 full-record shape.
/// The `subject:` line is omitted when the drawer carries none.
/// Tunnels are capped at 50.
pub fn render_s3_record(record: &FullRecordData) -> ComposedResult {
    let mut lines = vec![
        format!("memory {}", record.id),
        format!("room: {}  wing: {}", record.room, record.wing),
    ];
    if let Some(subject) = &record.subject {
        lines.push(format!("subject: {}", subject));
    }
    lines.push(format!("filed_at: {}", record.filed_at));
    lines.push(format!("event_time: {}", record.event_time));
    lines.push(format!("state: {}", record.state));
    lines.push(format!("trust: {}", record.trust));
    lines.push(format!("sensitivity: {}", record.sensitivity));
    lines.push(format!("exportability: {}", record.exportability));
    lines.push(format!("confirmation: {}", record.confirmation));
    lines.push(format!("lineage: {}", record.lineage_id));
    lines.push(format!("tunnels: {}", record.tunnels.len()));
    for tunnel in record.tunnels.iter().take(50) {
        let arrow = if tunnel.is_outgoing { "→" } else { "←" };
        lines.push(format!("  {} {}  [{}]", arrow, tunnel.other_id, tunnel.label));
    }
    lines.push("content:".to_string());
    lines.push(record.content.clone());
    ComposedResult { text: lines.join("\n"), structured: None }
}
