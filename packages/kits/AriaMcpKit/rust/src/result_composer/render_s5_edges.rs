//! `render_s5_edges`: the S5 graph-edge surface.

use super::{normalize_value, render_s2_row, ComposedResult, EdgeRow, SEP};

/// Render the S5 graph-edge surface.
/// direction: "outgoing" | "incoming"
///
/// Row shape: tunnelID · kind/label[(lifecycle)] · <S2 pick fields no score>
pub fn render_s5_edges(direction: &str, edges: &[EdgeRow]) -> ComposedResult {
    let n = edges.len();
    let noun = if n == 1 { "connection" } else { "connections" };
    let header = format!("found {} {} {}, one per line", n, direction, noun);
    let mut lines = vec![header];
    for edge in edges {
        let kind_field = match &edge.lifecycle {
            Some(lc) if lc != "active" => format!("{} ({})", edge.kind_label, lc),
            _ => edge.kind_label.clone(),
        };
        // Far endpoint: S2 pick fields (six columns without a score prefix).
        let far = render_s2_row(&edge.far_endpoint);
        // Normalize tunnel_id and kind_field so embedded separators or
        // newlines (e.g. free-text tunnel labels) cannot split the row.
        let tunnel_norm = normalize_value(&edge.tunnel_id);
        let kind_norm   = normalize_value(&kind_field);
        let row = [tunnel_norm.as_str(), kind_norm.as_str(), &far].join(SEP);
        lines.push(row);
    }
    ComposedResult { text: lines.join("\n"), structured: None }
}
