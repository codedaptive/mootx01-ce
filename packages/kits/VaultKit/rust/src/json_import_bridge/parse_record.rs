//! Over 150 lines: `parse_record` is one function whose body cannot be split
//! without a logic edit; the label helpers only it uses sit beside it.

use std::collections::BTreeSet;

use crate::error::VaultKitError;
use locus_kit::{
    adjectives::{AdjectiveExportability, AdjectiveSensitivity},
    drawer_operational::ContentKind,
    subject_register,
    subject_register::SubjectViolation,
};

use super::err::err;
use super::json_value_helpers::string_or_type;
use super::parse_utc_iso8601_ms::parse_utc_iso8601_ms;
use super::JsonSeedRecord;

// MARK: - Element parsers

// Closed key vocabulary (rigid schema: unknown keys are hard errors,
// because a misspelled optional key silently changing an estate is exactly
// the partial-damage class this lane exists to eliminate).
const RECORD_KEYS: [&str; 10] = [
    "id", "content", "event_time", "wing", "room", "kind", "sensitivity", "exportability",
    "subject", "capture_date",
];

pub(super) fn parse_record(
    element: &serde_json::Value,
    index: usize,
    seen_ids: &mut BTreeSet<String>,
    now_ms: i64,
) -> Result<JsonSeedRecord, VaultKitError> {
    let object = element
        .as_object()
        .ok_or_else(|| err(format!("record[{index}]: must be a JSON object")))?;
    // id first so every later error can name it.
    let id = match object.get("id").and_then(|v| v.as_str()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => return Err(err(format!("record[{index}]: id is missing or empty"))),
    };
    let at = format!("record[{index}] (id \"{id}\")");

    if let Some(unknown) = object.keys().find(|k| !RECORD_KEYS.contains(&k.as_str())) {
        return Err(err(format!(
            "{at}: unknown key \"{unknown}\" — schema v1.2 record keys are id, content, event_time, wing, room, kind, sensitivity, exportability, subject, capture_date"
        )));
    }
    if seen_ids.contains(&id) {
        return Err(err(format!(
            "{at}: duplicate id — ids must be unique within the seed file"
        )));
    }
    seen_ids.insert(id.clone());

    let content = match object.get("content").and_then(|v| v.as_str()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => {
            return Err(err(format!(
                "{at}: content is missing or empty (I-5: content must be non-empty)"
            )))
        }
    };
    let event_time_raw = object
        .get("event_time")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            err(format!(
                "{at}: event_time is missing (expected UTC ISO8601, e.g. 2026-01-03T09:00:00Z)"
            ))
        })?;
    let event_time_ms = parse_utc_iso8601_ms(event_time_raw).ok_or_else(|| {
        err(format!(
            "{at}: event_time is not UTC ISO8601 (\"{event_time_raw}\" — expected the form 2026-01-03T09:00:00Z; offset forms are not accepted)"
        ))
    })?;
    let room = match object.get("room").and_then(|v| v.as_str()) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => return Err(err(format!("{at}: room is missing or empty"))),
    };

    let wing: Option<String> = if object.contains_key("wing") {
        match object.get("wing").and_then(|v| v.as_str()) {
            Some(s) if !s.is_empty() => Some(s.to_string()),
            _ => {
                return Err(err(format!(
                    "{at}: wing is empty (omit it to use the default wing)"
                )))
            }
        }
    } else {
        None
    };

    let kind: ContentKind = if object.contains_key("kind") {
        let label = object.get("kind").and_then(|v| v.as_str());
        match label.and_then(kind_from_label) {
            Some(k) => k,
            None => {
                return Err(err(format!(
                    "{at}: unknown kind \"{}\" (valid: prose, code, transcript, list, structuredJSON, imageCaption)",
                    string_or_type(object.get("kind"))
                )))
            }
        }
    } else {
        ContentKind::Prose
    };

    let sensitivity: AdjectiveSensitivity = if object.contains_key("sensitivity") {
        let label = object.get("sensitivity").and_then(|v| v.as_str());
        match label.and_then(sensitivity_from_label_strict) {
            Some(s) => s,
            None => {
                return Err(err(format!(
                    "{at}: unknown sensitivity \"{}\" (valid: normal, elevated, restricted, secret)",
                    string_or_type(object.get("sensitivity"))
                )))
            }
        }
    } else {
        AdjectiveSensitivity::Normal
    };

    let exportability: AdjectiveExportability = if object.contains_key("exportability") {
        let label = object.get("exportability").and_then(|v| v.as_str());
        match label.and_then(exportability_from_label_strict) {
            Some(e) => e,
            None => {
                return Err(err(format!(
                    "{at}: unknown exportability \"{}\" (valid: private, public)",
                    string_or_type(object.get("exportability"))
                )))
            }
        }
    } else {
        AdjectiveExportability::Private
    };

    // Schema v1.1 — optional subject field. When present: validated by
    // SubjectRegister's full trimmed-single-line rule (non-empty, single
    // line, trimmed, ≤120 chars, no narrative-frame prefix). A crafted
    // multiline subject would render verbatim in MCP recall output as
    // trusted compact text — reject at parse time, not write time.
    // The error names the first violation SubjectRegister reports, in its
    // fixed order (untrimmed, multiline, too long, narrative frame); an
    // empty subject is reported alone.
    // Absent → None (subject-debt candidate for AI backfill).
    let subject: Option<String> = if object.contains_key("subject") {
        match object.get("subject").and_then(|v| v.as_str()) {
            Some(s) => {
                let vs = subject_register::violations(s);
                if let Some(v) = vs.first() {
                    match v {
                        SubjectViolation::Empty => {
                            return Err(err(format!(
                                "{at}: subject is empty (omit it or provide a non-empty string ≤120 chars)"
                            )))
                        }
                        SubjectViolation::TooLong(n) => {
                            return Err(err(format!(
                                "{at}: subject exceeds the 120-character contract ({n} chars)"
                            )))
                        }
                        SubjectViolation::Multiline => {
                            return Err(err(format!(
                                "{at}: subject must be a single line (no embedded newlines)"
                            )))
                        }
                        SubjectViolation::Untrimmed => {
                            return Err(err(format!(
                                "{at}: subject has leading or trailing whitespace"
                            )))
                        }
                        SubjectViolation::NarrativeFrame(prefix) => {
                            return Err(err(format!(
                                "{at}: subject starts with a narrative-frame prefix (\"{prefix}\")"
                            )))
                        }
                    }
                }
                Some(s.to_string())
            }
            None => {
                return Err(err(format!("{at}: subject is not a string")))
            }
        }
    } else {
        None
    };

    // Schema v1.2 — optional per-record capture timestamp. When present,
    // this record's filed_at (and the HLC physical time derived from it)
    // equals capture_date_ms rather than the batch `now`. Absent → None;
    // capture_batch falls back to the caller's batch `now`. Validation
    // mirrors event_time: UTC ISO8601 only; offset forms are rejected for
    // cross-port parser parity.
    let capture_date_ms: Option<i64> = if object.contains_key("capture_date") {
        let raw = object
            .get("capture_date")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                err(format!(
                    "{at}: capture_date is not a string (expected UTC ISO8601, e.g. 2026-01-15T10:00:00Z)"
                ))
            })?;
        let ms = parse_utc_iso8601_ms(raw).ok_or_else(|| {
            err(format!(
                "{at}: capture_date is not UTC ISO8601 (\"{raw}\" — expected the form 2026-01-15T10:00:00Z; offset forms are not accepted)"
            ))
        })?;
        // Future-skew gate: capture_date becomes
        // filed_at and the HLC physical time, and the HLC generator advances
        // its clock to any FUTURE value it is handed — one far-future seed
        // row would poison every later write's HLC and the audit timeline
        // with it. Historical dates are the feature and pass untouched;
        // only dates beyond now + 24h (generous zone/skew allowance) are
        // rejected, in total validation so zero-partial-write holds.
        if ms - now_ms > 24 * 3600 * 1000 {
            return Err(err(format!(
                "{at}: capture_date \"{raw}\" is more than 24h in the future — a future capture instant would poison the estate's HLC clock; use the real capture time or omit the key"
            )));
        }
        Some(ms)
    } else {
        None
    };

    // Invariant I-22 (SUBSTRATE_MATHEMATICS §13): a secret row can never be public. The storage gate
    // refuses this combination on every write, so it MUST be rejected here
    // in total validation — otherwise a multi-window seed could commit
    // earlier windows before the gate's refusal, breaking the
    // zero-partial-write contract. Rejected, not clamped: silent mutation
    // of a seed's declared adjectives is the same determinism hazard as
    // silent dedup.
    if sensitivity == AdjectiveSensitivity::Secret && exportability == AdjectiveExportability::Public
    {
        return Err(err(format!(
            "{at}: exportability \"public\" is not allowed with sensitivity \"secret\" (invariant I-22)"
        )));
    }

    Ok(JsonSeedRecord {
        id,
        content,
        event_time_ms,
        wing,
        room,
        kind,
        sensitivity,
        exportability,
        subject,
        capture_date_ms,
    })
}

/// Record kinds admitted at this boundary — the same six content kinds the
/// `moot_file_memory` surface accepts. The internal kinds
/// (`FingerprintOnly`, `Dataset`) are deliberately NOT importable: they
/// are system-managed representations, not seedable content.
fn kind_from_label(label: &str) -> Option<ContentKind> {
    match label {
        "prose" => Some(ContentKind::Prose),
        "code" => Some(ContentKind::Code),
        "transcript" => Some(ContentKind::Transcript),
        "list" => Some(ContentKind::List),
        "structuredJSON" => Some(ContentKind::StructuredJson),
        "imageCaption" => Some(ContentKind::ImageCaption),
        _ => None,
    }
}

/// Strict sensitivity labels — unlike the palace lane's lenient
/// `sensitivity_from_label` (which defaults unknown labels to Normal),
/// the rigid schema REJECTS unknown labels.
fn sensitivity_from_label_strict(label: &str) -> Option<AdjectiveSensitivity> {
    match label {
        "normal" => Some(AdjectiveSensitivity::Normal),
        "elevated" => Some(AdjectiveSensitivity::Elevated),
        "restricted" => Some(AdjectiveSensitivity::Restricted),
        "secret" => Some(AdjectiveSensitivity::Secret),
        _ => None,
    }
}

/// Strict exportability labels; unknown labels are rejected.
fn exportability_from_label_strict(label: &str) -> Option<AdjectiveExportability> {
    match label {
        "private" => Some(AdjectiveExportability::Private),
        "public" => Some(AdjectiveExportability::Public),
        _ => None,
    }
}
