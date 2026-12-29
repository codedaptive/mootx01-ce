//! `generate_session_with_state`: the review engine's session builder, with the
//! session's durable action and completion state applied. `super::generate_session`
//! calls it with no state for the parity vectors.

use std::collections::BTreeSet;

use super::{build_obj, derive_id, detect_duplicates, drawer_subject, estate_fingerprint, offered_action_drawers, trim_swift_whitespaces};
use super::{DrawerInput, ReviewKind};
use crate::grapheme_prefix::grapheme_prefix;

/// Generate a review session with the session's durable state applied.
///
/// - `applied_action_ids` / `reversed_action_ids`: action ids (lowercase, as
///   emitted) the review has applied and reversed. An action's
///   `reversalAvailable` is true when its id is applied and not reversed.
/// - `completion_status`: written verbatim as the session's `completionStatus`.
///
/// Every other field is the same as `generate_session` gives for the same inputs.
pub fn generate_session_with_state(
    kind: ReviewKind,
    drawers: &[DrawerInput],
    now: &str,
    applied_action_ids: &BTreeSet<String>,
    reversed_action_ids: &BTreeSet<String>,
    completion_status: serde_json::Value,
) -> serde_json::Value {
    // Filter to active drawers: non-tombstoned AND not system-origin.
    //
    // System-origin drawers (added_by prefixed "system:") are implementation
    // artifacts — e.g. the "personal/capture" sentinel — that must not appear
    // in review sessions, actions, or duplicate groups.
    let active: Vec<&DrawerInput> = drawers
        .iter()
        .filter(|d| {
            d.tombstoned_at.is_none()
                && !d
                    .added_by
                    .as_deref()
                    .unwrap_or("")
                    .starts_with("system:")
        })
        .collect();

    // Compute estate fingerprint from active drawers.
    let source_estate_state = estate_fingerprint(&active);

    // Derive session ID: SHA-256(namespace + "session\0kind\0now\0fingerprint")
    let session_id = derive_id(&["session", kind.wire_str(), now, &source_estate_state]);

    // Build section title and section ID.
    let section_title = kind.section_title();
    let section_id = derive_id(&["section", &session_id, section_title]);

    // Sort drawers for item ordering: filedAt DESC, id ASC; cap 20.
    let mut sorted_drawers: Vec<&DrawerInput> = active.clone();
    sorted_drawers.sort_by(|a, b| {
        // Primary: filedAt descending (lexicographic; valid for UTC ISO8601).
        let cmp_time = b.filed_at.cmp(&a.filed_at);
        if cmp_time != std::cmp::Ordering::Equal {
            return cmp_time;
        }
        // Secondary: id ascending.
        a.id.cmp(&b.id)
    });
    let sorted_drawers: Vec<&DrawerInput> = sorted_drawers.into_iter().take(20).collect();

    // Build items from the sorted drawers with their section-relative index.
    let items: Vec<serde_json::Value> = sorted_drawers
        .iter()
        .enumerate()
        .map(|(idx, drawer)| {
            // Item ID: SHA-256(namespace + "item\0sectionID\0drawerID\0idx")
            let item_id = derive_id(&["item", &section_id, &drawer.id, &idx.to_string()]);
            let subject = drawer_subject(drawer);
            // Detail: first 120 extended grapheme clusters, trimmed, matching
            // Swift's prefix(120), which counts Characters, not scalars or bytes.
            // Trim uses is_swift_whitespace (excludes \n); the whitespace set must stay exact for parity.
            let detail = trim_swift_whitespaces(grapheme_prefix(&drawer.content, 120));
            build_obj([
                ("detail", serde_json::Value::String(detail.to_string())),
                ("id", serde_json::Value::String(item_id)),
                ("subject", serde_json::Value::String(subject)),
            ])
        })
        .collect();

    // Build the section (empty sections array when no active drawers).
    let sections: Vec<serde_json::Value> = if items.is_empty() {
        vec![]
    } else {
        vec![build_obj([
            ("id", serde_json::Value::String(section_id.clone())),
            ("items", serde_json::Value::Array(items)),
            ("title", serde_json::Value::String(section_title.to_string())),
        ])]
    };

    // Build actions: one per offered drawer (active, by id ASC, cap 20).
    let actions: Vec<serde_json::Value> = offered_action_drawers(drawers)
        .iter()
        .map(|drawer| {
            // Action ID: SHA-256(namespace + "action\0sessionID\0drawerID")
            let action_id = derive_id(&["action", &session_id, &drawer.id]);
            let subject = drawer_subject(drawer);
            // Every review-mark action is reversible; a reversal is available once
            // the action is applied, until it is reversed.
            let reversal_available = applied_action_ids.contains(&action_id)
                && !reversed_action_ids.contains(&action_id);
            build_obj([
                ("expectedEffect", serde_json::Value::String(format!("Mark '{}' as reviewed.", subject))),
                ("id", serde_json::Value::String(action_id)),
                ("isReversible", serde_json::Value::Bool(true)),
                ("reversalAvailable", serde_json::Value::Bool(reversal_available)),
            ])
        })
        .collect();

    // Detect duplicate groups.
    let duplicate_groups = detect_duplicates(&active, &session_id);

    // Assemble the canonical session object (keys sorted via build_obj / BTreeMap).
    build_obj([
        ("actions", serde_json::Value::Array(actions)),
        ("completionStatus", completion_status),
        ("duplicateGroups", serde_json::Value::Array(duplicate_groups)),
        ("generatedAt", serde_json::Value::String(now.to_string())),
        ("id", serde_json::Value::String(session_id)),
        ("kind", serde_json::Value::String(kind.wire_str().to_string())),
        ("sections", serde_json::Value::Array(sections)),
        ("sourceEstateState", serde_json::Value::String(source_estate_state)),
    ])
}

#[cfg(test)]
#[path = "generate_session_with_state_tests.rs"]
mod tests;
