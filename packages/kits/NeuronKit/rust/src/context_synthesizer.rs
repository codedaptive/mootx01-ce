//! Pure synthesis over a recall page: reads only, produces a `ContextDocument`.
//! Output is gated byte-for-byte against shared conformance vectors.
//!
//! Per NEURONKIT_SPEC the synthesizer is reads-only and writes
//! nothing to the substrate (C-9). It exposes only a pure function over a
//! recall page: no estate handle, no IO, no clocks.
//
// Over 150 lines: the inline tests, which stay in the module root so their test IDs hold.

mod context_document;
mod drawer_row_meta;
mod default_for_drawer_row_meta;
mod synthesize;
mod meta_or_default;
mod make_summary;
mod top_patterns;
mod is_bare_year_or_numeric;
mod currently_believed_rate;
mod make_recommendations;
mod make_key_insights;
mod most_frequent;
mod tokens;
#[cfg(test)]
mod make_key_insights_gate_tests;

pub use context_document::ContextDocument;
pub use drawer_row_meta::DrawerRowMeta;
pub use synthesize::synthesize;
pub use make_summary::make_summary;
pub use top_patterns::top_patterns;
pub use currently_believed_rate::currently_believed_rate;
pub use make_recommendations::make_recommendations;
pub use make_key_insights::make_key_insights;
pub use tokens::tokens;

#[cfg(test)]
use crate::hybrid_recall::{DrawerRow, RecallPage};

#[cfg(test)]
mod tests {
    use super::*;

    fn row(content: &str) -> DrawerRow {
        DrawerRow {
            id: format!("id-{}", content.len()),
            content: content.to_string(),
        }
    }

    fn meta(wing: &str, room: &str, believed: bool) -> DrawerRowMeta {
        DrawerRowMeta {
            parent_node_id: "(no node)".to_string(),
            wing: wing.to_string(),
            room: room.to_string(),
            is_currently_believed: believed,
            provenance: 0, // Default: normal provenance sensitivity (admissible).
        }
    }

    fn meta_node(node: &str) -> DrawerRowMeta {
        DrawerRowMeta {
            parent_node_id: node.to_string(),
            ..DrawerRowMeta::default()
        }
    }

    #[test]
    fn empty_page_produces_empty_document() {
        let page = RecallPage {
            rows: vec![],
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &[], 3);
        assert_eq!(doc.summary, "");
        assert!(doc.patterns.is_empty());
        assert_eq!(doc.success_rate, 0.0);
        assert_eq!(doc.average_reward, 0.0);
        assert!(doc.recommendations.is_empty());
        assert!(doc.key_insights.is_empty());
    }

    #[test]
    fn summary_names_count_and_dominant_node() {
        let rows = vec![row("a"), row("b"), row("c")];
        let m = vec![
            meta_node("node-x"),
            meta_node("node-x"),
            meta_node("node-y"),
        ];
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &m, 3);
        assert_eq!(doc.summary, "3 drawers; dominant node node-x.");
    }

    #[test]
    fn patterns_rank_by_frequency_then_first_seen() {
        let rows = vec![
            row("carbon organic compounds"),
            row("organic chemistry carbon"),
            row("physics waves photons"),
        ];
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &[], 3);
        assert_eq!(
            doc.patterns,
            vec!["carbon", "organic", "compounds", "chemistry", "physics"]
        );
    }

    #[test]
    fn recommendations_match_pattern_count() {
        let rows = vec![row("alpha beta gamma delta")];
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &[], 3);
        assert_eq!(doc.recommendations.len(), doc.patterns.len());
    }

    #[test]
    fn no_pattern_produces_neutral_recommendation() {
        let rows = vec![row("a bb ccc")];
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &[], 3);
        assert!(doc.patterns.is_empty());
        assert_eq!(doc.recommendations.len(), 1);
        assert!(doc.recommendations[0].contains("broadening the recall frame"));
    }

    #[test]
    fn key_insights_take_first_line_up_to_three_rows() {
        let rows = vec![
            row("line one\nbody body"),
            row("single line"),
            row("three\nthree body"),
            row("four — should not appear"),
        ];
        // Meta is parallel and full-length; all rows have admissible provenance (0).
        let m: Vec<DrawerRowMeta> = rows.iter().map(|_| meta("w", "r", true)).collect();
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &m, 3);
        assert_eq!(doc.key_insights, vec!["line one", "single line", "three"]);
    }

    #[test]
    fn currently_believed_rate_counts_fraction() {
        let rows = vec![row("a"), row("b"), row("c")];
        let m = vec![
            meta("w", "r", true),
            meta("w", "r", true),
            meta("w", "r", false),
        ];
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &m, 3);
        assert!((doc.success_rate - (2.0 / 3.0)).abs() < 1e-6);
    }

    /// Gates the KEYINSIGHTS-PROV fail-closed rule in `make_key_insights`.
    ///
    /// When the meta vector is shorter than the row vector, `meta.get(i)?` returns
    /// `None` for every row index with no corresponding entry, which propagates as
    /// `filter_map` suppression — that row contributes no excerpt. Unknown provenance
    /// means no excerpt; admissible provenance means one excerpt per row.
    ///
    /// Guard: `meta.get(i)?` must stay. `meta_or_default` would classify the missing
    /// row with default provenance 0 (admissible), giving row 1 a second excerpt.
    #[test]
    fn key_insights_missing_meta_entry_contributes_nothing() {
        let rows = vec![
            row("admitted excerpt\nbody text"),
            row("suppressed content\nshould not appear"),
        ];
        // Only one meta entry: row 0 is admissible (provenance 0), row 1 has none.
        let m = vec![meta("w", "r", true)];
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        // max_count of 3 ensures the cap does not limit the result to one element.
        let doc = synthesize(&page, &m, 3);
        assert_eq!(
            doc.key_insights,
            vec!["admitted excerpt"],
            "row with no meta entry must not appear in key_insights (fail-closed)"
        );
        assert!(
            !doc.key_insights.iter().any(|s| s.contains("suppressed content")),
            "row 1 content must be absent from key_insights"
        );
    }

    #[test]
    fn key_insights_fallback_to_content_for_all_rows() {
        // First-line content is the excerpt for each admissible row.
        let rows = vec![
            row("first line\nbody"),
            row("single line"),
        ];
        // Meta is parallel and full-length; all rows have admissible provenance (0).
        let m: Vec<DrawerRowMeta> = rows.iter().map(|_| meta("w", "r", true)).collect();
        let page = RecallPage {
            rows,
            page_index: 0,
            is_last: true,
        };
        let doc = synthesize(&page, &m, 3);
        assert_eq!(
            doc.key_insights,
            vec!["first line", "single line"],
            "admissible rows use first-line content extraction"
        );
    }
}
