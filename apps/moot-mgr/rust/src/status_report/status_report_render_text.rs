// `StatusReport::render_text`: the CLI `status` subcommand's plain-text block.

use super::StatusReport;

impl StatusReport {
    /// Render the report as a plain-text block for the CLI `status` subcommand.
    ///
    /// Deterministic: groups are pre-sorted by key, so the same store state
    /// renders identically. Timestamps use ISO-8601 UTC for stable output.
    pub fn render_text(&self) -> String {
        let mut lines: Vec<String> = Vec::new();
        lines.push("moot-mgr status".to_string());
        lines.push(format!(
            "  monitoring: {}",
            if self.monitoring_enabled { "ON" } else { "OFF" }
        ));
        lines.push(format!(
            "  totals: {} metrics, {} events",
            self.total_metrics, self.total_events
        ));

        lines.push("  by dropbox:".to_string());
        if self.by_dropbox.is_empty() {
            lines.push("    (none)".to_string());
        } else {
            for g in &self.by_dropbox {
                lines.push(format!(
                    "    {}: {} metrics, {} events",
                    g.key, g.metric_count, g.event_count
                ));
            }
        }

        lines.push("  by estate:".to_string());
        if self.by_estate.is_empty() {
            lines.push("    (none)".to_string());
        } else {
            for g in &self.by_estate {
                lines.push(format!("    {}: {} events", g.key, g.event_count));
            }
        }

        lines.push("  recent events:".to_string());
        if self.recent_events.is_empty() {
            lines.push("    (none)".to_string());
        } else {
            for ev in &self.recent_events {
                let ts = persistence_kit::timestamp::format_iso8601_epoch_seconds(ev.ts_epoch);
                lines.push(format!(
                    "    [{}] {} noun={} estate={} dropbox={}",
                    ts, ev.kind, ev.noun_type, ev.estate, ev.dropbox_id
                ));
            }
        }

        lines.push("  store health:".to_string());
        if let Some(h) = &self.store_health {
            lines.push(format!("    size: {} bytes", h.logical_size_bytes));
            if let Some(pages) = h.page_count {
                lines.push(format!("    pages: {pages}"));
            }
            if let Some(free) = h.freelist_page_count {
                lines.push(format!("    freelist pages: {free}"));
            }
            if let Some(wal) = h.wal_frame_count {
                lines.push(format!("    WAL frames: {wal}"));
            }
            if let Some(hit) = h.cache_hit_ratio {
                lines.push(format!("    cache hit ratio: {hit}"));
            }
        } else {
            lines.push("    (introspection unavailable)".to_string());
        }

        lines.join("\n")
    }
}
