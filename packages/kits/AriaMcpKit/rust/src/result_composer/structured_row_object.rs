//! `structured_row_object`: one structuredContent row object.

use super::{normalize_value, CandidateRowData};
use crate::column_three_text::column_three_text;
use serde_json::{json, Value};

/// Build one structured row object for a CandidateRowData.
/// Optional fields are ABSENT (not null) when text column renders `-`.
pub fn structured_row_object(row: &CandidateRowData) -> Value {
    let mut obj = serde_json::Map::new();
    obj.insert("id".to_string(), json!(row.id));

    // Subject: absent when None.
    if let Some(subject) = &row.subject {
        obj.insert("subject".to_string(), json!(subject));
    }

    // Best span: absent when None or when byte-identical to subject
    // after normalization (same rule as text rendering).
    let subj_norm = row.subject.as_deref().map(normalize_value).unwrap_or_default();
    if let Some(bs_norm) = column_three_text(row) {
        if !bs_norm.is_empty() && bs_norm != subj_norm {
            obj.insert("bestSpan".to_string(), json!(bs_norm));
        }
    }

    // SSC facts: absent when None. Raw string (e.g. "kind: hobby, entity: painting").
    if let Some(ssc) = &row.ssc_facts {
        obj.insert("sscFacts".to_string(), json!(ssc));
    }

    obj.insert("eventTime".to_string(), json!(row.event_time));

    // Score: absent on S2 surfaces (score == None).
    if let Some(score) = row.score {
        obj.insert("score".to_string(), json!(score));
    }

    // Room: absent when None.
    if let Some(room) = &row.room {
        obj.insert("room".to_string(), json!(room));
    }

    // Surface extensions: absent when None.
    if let Some(retrieval_source) = &row.retrieval_source {
        obj.insert("retrievalSource".to_string(), json!(retrieval_source));
    }
    if let Some(distilled) = &row.distilled {
        obj.insert("distilled".to_string(), json!(distilled));
    }
    if let Some(representation) = &row.representation {
        obj.insert("representation".to_string(), json!(representation));
    }
    if let Some(tier) = &row.tier {
        obj.insert("tier".to_string(), json!(tier));
    }
    if let Some(estate_id) = &row.estate_id {
        obj.insert("estateID".to_string(), json!(estate_id));
    }
    if let Some(content) = &row.content {
        obj.insert("content".to_string(), json!(content));
    }
    if let Some(extents) = &row.extents {
        obj.insert("extent".to_string(), Value::Array(extents.iter().map(|e| json!(e)).collect()));
    }
    if let Some(exemplars) = &row.exemplars {
        obj.insert("exemplars".to_string(), Value::Array(exemplars.iter().map(|e| json!(e)).collect()));
    }

    Value::Object(obj)
}
