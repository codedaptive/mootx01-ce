//! Verifies one composer fixture case against its golden text, by shape.
//! One function kept whole: splitting it would change its logic.

use aria_mcp::result_composer::{
    self,
    BatchGetEntry, CandidateRowData, EdgeRow,
    FactSearchRow, FactTimelineRow, FederatedSection, FullRecordData, FullRecordTunnel,
    SynthesisData, TabularCellValue, TabularColumnStats, TabularQueryData,
    TabularStatsData,
};

use crate::composer_fixture_support::decode_candidate_row;

use super::support::{decode_control_signals, decode_s6_cell};

// ─── per-shape verification ───────────────────────────────────────────────────

pub(super) fn verify_case(tc: &serde_json::Value) {
    let name = tc["name"].as_str().unwrap_or("unknown");
    let shape = tc["shape"].as_str().unwrap_or("");

    match shape {

        // ── S2 listing ────────────────────────────────────────────────────────

        "s2_listing" => {
            let wing = tc["wing"].as_str().unwrap_or("");
            let room = tc["room"].as_str().unwrap_or("");
            let rows: Vec<CandidateRowData> = tc["rows"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(decode_candidate_row)
                .collect();
            let result = result_composer::render_s2_listing(wing, room, &rows);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S2 listing text mismatch", name);
        }

        // ── S2 batch get ──────────────────────────────────────────────────────

        "s2_batch" => {
            let requested_count = tc["requestedCount"].as_u64().unwrap_or(0) as usize;
            let raw_rows = tc["rows"].as_array().unwrap_or(&vec![]).clone();
            let mut entries: Vec<BatchGetEntry> = Vec::new();
            let mut resolved = 0usize;
            for row_json in &raw_rows {
                let found = row_json["found"].as_bool().unwrap_or(false);
                if found {
                    entries.push(BatchGetEntry::Found(decode_candidate_row(row_json)));
                    resolved += 1;
                } else {
                    entries.push(BatchGetEntry::NotFound(
                        row_json["id"].as_str().unwrap_or("").to_string()
                    ));
                }
            }
            let result = result_composer::render_s2_batch_get(&entries, resolved, requested_count);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S2 batch text mismatch", name);
        }

        // ── S2 empty listing ──────────────────────────────────────────────────

        "s2_listing_empty" => {
            let wing = tc["wing"].as_str().unwrap_or("");
            let room = tc["room"].as_str().unwrap_or("");
            let result = result_composer::render_empty_s2_listing(wing, room);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S2 empty listing text mismatch", name);
        }

        // ── S3 full record ────────────────────────────────────────────────────

        "s3" => {
            let rec = &tc["record"];
            let tunnels: Vec<FullRecordTunnel> = rec["tunnels"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(|t| FullRecordTunnel {
                    is_outgoing: t["direction"].as_str().unwrap_or("") == "outgoing",
                    other_id: t["targetID"].as_str().unwrap_or("").to_string(),
                    label: t["label"].as_str().unwrap_or("").to_string(),
                })
                .collect();
            let record = FullRecordData {
                id: rec["id"].as_str().unwrap_or("").to_string(),
                room: rec["room"].as_str().unwrap_or("").to_string(),
                wing: rec["wing"].as_str().unwrap_or("").to_string(),
                subject: rec["subject"].as_str().map(|s| s.to_string()),
                filed_at: rec["filedAt"].as_str().unwrap_or("").to_string(),
                event_time: rec["eventTime"].as_str().unwrap_or("").to_string(),
                state: rec["state"].as_str().unwrap_or("").to_string(),
                trust: rec["trust"].as_str().unwrap_or("").to_string(),
                sensitivity: rec["sensitivity"].as_str().unwrap_or("").to_string(),
                exportability: rec["exportability"].as_str().unwrap_or("").to_string(),
                confirmation: rec["confirmation"].as_str().unwrap_or("").to_string(),
                lineage_id: rec["lineageID"].as_str().unwrap_or("").to_string(),
                tunnels,
                content: rec["content"].as_str().unwrap_or("").to_string(),
            };
            let result = result_composer::render_s3_record(&record);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S3 text mismatch", name);
        }

        // ── S4 fact search ────────────────────────────────────────────────────

        "s4_search" => {
            let facts: Vec<FactSearchRow> = tc["facts"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(|f| FactSearchRow {
                    fact_id: f["factID"].as_str().unwrap_or("").to_string(),
                    subject: f["subject"].as_str().unwrap_or("").to_string(),
                    predicate: f["predicate"].as_str().unwrap_or("").to_string(),
                    object: f["object"].as_str().unwrap_or("").to_string(),
                    source_drawer_id: if f["sourceDrawerID"].is_null() {
                        None
                    } else {
                        f["sourceDrawerID"].as_str().map(|s| s.to_string())
                    },
                    filed_at: f["filedAt"].as_str().unwrap_or("").to_string(),
                })
                .collect();
            let result = result_composer::render_s4_fact_search(&facts);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S4 search text mismatch", name);
        }

        // ── S4 fact timeline ──────────────────────────────────────────────────

        "s4_timeline" => {
            let facts: Vec<FactTimelineRow> = tc["facts"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(|f| FactTimelineRow {
                    filed_at: f["filedAt"].as_str().unwrap_or("").to_string(),
                    lifecycle: f["lifecycle"].as_str().unwrap_or("").to_string(),
                    fact_id: f["factID"].as_str().unwrap_or("").to_string(),
                    subject: f["subject"].as_str().unwrap_or("").to_string(),
                    predicate: f["predicate"].as_str().unwrap_or("").to_string(),
                    object: f["object"].as_str().unwrap_or("").to_string(),
                    source_drawer_id: if f["sourceDrawerID"].is_null() {
                        None
                    } else {
                        f["sourceDrawerID"].as_str().map(|s| s.to_string())
                    },
                })
                .collect();
            let result = result_composer::render_s4_fact_timeline(&facts);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S4 timeline text mismatch", name);
        }

        // ── S5 edge rows ──────────────────────────────────────────────────────

        "s5" => {
            let direction = tc["direction"].as_str().unwrap_or("outgoing");
            let edges: Vec<EdgeRow> = tc["edges"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(|e| EdgeRow {
                    tunnel_id: e["tunnelID"].as_str().unwrap_or("").to_string(),
                    kind_label: e["kindLabel"].as_str().unwrap_or("").to_string(),
                    lifecycle: if e["lifecycle"].is_null() {
                        None
                    } else {
                        e["lifecycle"].as_str().map(|s| s.to_string())
                    },
                    far_endpoint: decode_candidate_row(&e["farEndpoint"]),
                })
                .collect();
            let result = result_composer::render_s5_edges(direction, &edges);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S5 text mismatch", name);
        }

        // ── S6 tabular query ──────────────────────────────────────────────────

        "s6_query" => {
            let columns: Vec<String> = tc["columns"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .filter_map(|c| c.as_str().map(|s| s.to_string()))
                .collect();
            let rows: Vec<Vec<Option<TabularCellValue>>> = tc["rows"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(|row| {
                    row.as_array().unwrap_or(&vec![])
                        .iter()
                        .map(decode_s6_cell)
                        .collect()
                })
                .collect();
            let data = TabularQueryData {
                dataset_id: tc["datasetID"].as_str().unwrap_or("").to_string(),
                dataset_name: tc["datasetName"].as_str().unwrap_or("").to_string(),
                returned: tc["returned"].as_u64().unwrap_or(0) as usize,
                total: tc["total"].as_u64().map(|n| n as usize),
                limit: tc["limit"].as_u64().unwrap_or(0) as usize,
                order_column: tc["orderCol"].as_str().unwrap_or("").to_string(),
                order_direction: tc["orderDir"].as_str().unwrap_or("").to_string(),
                columns,
                rows,
            };
            let result = result_composer::render_s6_query(&data);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S6 query text mismatch", name);
        }

        // ── S6 dataset stats ──────────────────────────────────────────────────

        "s6_stats" => {
            let col_stats: Vec<TabularColumnStats> = tc["columns"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(|c| TabularColumnStats {
                    name: c["name"].as_str().unwrap_or("").to_string(),
                    count: c["count"].as_u64().unwrap_or(0) as usize,
                    nulls: c["nulls"].as_u64().unwrap_or(0) as usize,
                    distinct: c["distinct"].as_u64().unwrap_or(0) as usize,
                    min: if c["min"].is_null() { None } else { c["min"].as_str().map(|s| s.to_string()) },
                    max: if c["max"].is_null() { None } else { c["max"].as_str().map(|s| s.to_string()) },
                    mean: if c["mean"].is_null() { None } else { c["mean"].as_str().map(|s| s.to_string()) },
                    stddev: if c["stddev"].is_null() { None } else { c["stddev"].as_str().map(|s| s.to_string()) },
                })
                .collect();
            let data = TabularStatsData {
                dataset_id: tc["datasetID"].as_str().unwrap_or("").to_string(),
                dataset_name: tc["datasetName"].as_str().unwrap_or("").to_string(),
                total_rows: tc["totalRows"].as_u64().unwrap_or(0) as usize,
                total_columns: tc["totalCols"].as_u64().unwrap_or(0) as usize,
                columns: col_stats,
            };
            let result = result_composer::render_s6_stats(&data);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] S6 stats text mismatch", name);
        }

        // ── Grounded synthesis ────────────────────────────────────────────────

        "synthesis" | "synthesis_whole_estate" => {
            let rows: Vec<CandidateRowData> = tc["rows"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(decode_candidate_row)
                .collect();
            let control = decode_control_signals(&tc["control"]);
            let cue_terms: Option<Vec<String>> = if tc["cueTerms"].is_null() {
                None
            } else {
                tc["cueTerms"].as_array().map(|arr| {
                    arr.iter().filter_map(|e| e.as_str().map(|s| s.to_string())).collect()
                })
            };
            let summary = tc["summary"].as_str().unwrap_or("").to_string();
            let data = SynthesisData {
                drawer_count: tc["drawerCount"].as_u64().unwrap_or(0) as usize,
                cue_terms,
                summary,
                rows,
                control,
            };
            let result = result_composer::render_synthesis(&data);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] synthesis text mismatch", name);
            // Verify top-level keys if provided.
            if let Some(top_level) = tc.get("expectedStructuredTopLevel") {
                let got = result.structured.as_ref().expect("synthesis must have structured");
                if let Some(exp_cues) = top_level.get("cues") {
                    assert_eq!(got["cues"], *exp_cues, "[{}] synthesis cues mismatch", name);
                }
                if let Some(exp_summary) = top_level.get("summary") {
                    assert_eq!(got["summary"], *exp_summary, "[{}] synthesis summary mismatch", name);
                }
            }
        }

        // ── Vague recall ──────────────────────────────────────────────────────

        "vague" => {
            let summaries: Vec<CandidateRowData> = tc["summaries"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(decode_candidate_row)
                .collect();
            let originals: Vec<CandidateRowData> = tc["originals"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(decode_candidate_row)
                .collect();
            let control = decode_control_signals(&tc["control"]);
            let result = result_composer::render_vague_recall(&summaries, &originals, &control);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] vague recall text mismatch", name);
        }

        // ── Distilled recall ──────────────────────────────────────────────────

        "distilled" => {
            let rows: Vec<CandidateRowData> = tc["rows"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(decode_candidate_row)
                .collect();
            let control = decode_control_signals(&tc["control"]);
            let result = result_composer::render_distilled_recall(&rows, &control);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] distilled recall text mismatch", name);
        }

        // ── Federated recall ──────────────────────────────────────────────────

        "federated" => {
            let sections: Vec<FederatedSection> = tc["estates"]
                .as_array().unwrap_or(&vec![])
                .iter()
                .map(|e| FederatedSection {
                    estate_name: e["estateName"].as_str().unwrap_or("").to_string(),
                    estate_id: e["estateID"].as_str().unwrap_or("").to_string(),
                    rows: e["rows"]
                        .as_array().unwrap_or(&vec![])
                        .iter()
                        .map(decode_candidate_row)
                        .collect(),
                    control: decode_control_signals(&e["control"]),
                })
                .collect();
            let result = result_composer::render_federated_recall(&sections);
            let expected_text = tc["expectedText"].as_str().unwrap_or("");
            assert_eq!(result.text, expected_text, "[{}] federated recall text mismatch", name);
        }

        other => {
            panic!("[{}] unknown fixture shape '{}' — update composer_conformance.rs", name, other);
        }
    }
}
