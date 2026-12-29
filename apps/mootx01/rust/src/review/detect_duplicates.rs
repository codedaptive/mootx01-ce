//! `detect_duplicates`: the session's duplicate drawer groups, with
//! `make_group` and `derive_id_from_joined`, the helpers only it uses.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use crate::community::contract::parse_wire_uuid;
use super::{build_obj, derive_id, drawer_subject, normalize_subject::normalize_subject, review_namespace::REVIEW_NAMESPACE,
    trim_swift_whitespaces, DrawerInput};

/// Detect duplicate drawer groups using two strategies (same-subject then content-identity).
pub(super) fn detect_duplicates(
    active: &[&DrawerInput],
    session_id: &str,
) -> Vec<serde_json::Value> {
    let mut used_ids: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut groups: Vec<(String, serde_json::Value)> = vec![];

    // Strategy 1: same normalized subject.
    // Bucket by normalized subject, sort buckets by key for determinism.
    let mut subject_buckets: BTreeMap<String, Vec<&DrawerInput>> = BTreeMap::new();
    for drawer in active.iter() {
        let sub = drawer_subject(drawer);
        let key = normalize_subject(&sub);
        if !key.is_empty() {
            subject_buckets.entry(key).or_default().push(drawer);
        }
    }
    for (_key, bucket) in &subject_buckets {
        if bucket.len() < 2 { continue; }
        // Only include drawers not already in a group.
        let candidates: Vec<&DrawerInput> = bucket.iter().copied()
            .filter(|d| !used_ids.contains(d.id.as_str()))
            .collect();
        if candidates.len() < 2 { continue; }
        let group_val = make_group(
            &candidates,
            "Records share the same canonical subject.",
            session_id,
        );
        for d in &candidates { used_ids.insert(d.id.as_str()); }
        // Store with group id as sort key.
        let group_id = group_val["id"].as_str().unwrap_or("").to_string();
        groups.push((group_id, group_val));
    }

    // Strategy 2: identical trimmed content.
    let mut content_buckets: BTreeMap<String, Vec<&DrawerInput>> = BTreeMap::new();
    for drawer in active.iter() {
        if used_ids.contains(drawer.id.as_str()) { continue; }
        let key = trim_swift_whitespaces(&drawer.content).to_string();
        if !key.is_empty() {
            content_buckets.entry(key).or_default().push(drawer);
        }
    }
    for (_key, bucket) in &content_buckets {
        if bucket.len() < 2 { continue; }
        let group_val = make_group(
            bucket,
            "Records have identical content.",
            session_id,
        );
        for d in bucket { used_ids.insert(d.id.as_str()); }
        let group_id = group_val["id"].as_str().unwrap_or("").to_string();
        groups.push((group_id, group_val));
    }

    // Sort groups by group id string (UUID lowercase).
    groups.sort_by(|a, b| a.0.cmp(&b.0));
    groups.into_iter().map(|(_, v)| v).collect()
}

/// Build a DuplicateGroup JSON object from a set of candidate drawers.
fn make_group(
    drawers: &[&DrawerInput],
    reason: &str,
    session_id: &str,
) -> serde_json::Value {
    // Sort drawers: filedAt DESC, id ASC.
    let mut sorted: Vec<&DrawerInput> = drawers.to_vec();
    sorted.sort_by(|a, b| {
        let cmp = b.filed_at.cmp(&a.filed_at);
        if cmp != std::cmp::Ordering::Equal { return cmp; }
        a.id.cmp(&b.id)
    });

    // Group ID derived from session_id + sorted drawer ids, joined by "\0".
    // Input format: "group\0{sessionID}\0{id0}\0{id1}\0..."
    let mut id_parts = vec!["group", session_id];
    let drawer_id_refs: Vec<&str> = sorted.iter().map(|d| d.id.as_str()).collect();
    id_parts.extend_from_slice(&drawer_id_refs);
    // Same bytes as derive_id(&id_parts): both join the parts with "\0".
    let joined_input = id_parts.join("\0");
    let group_id = derive_id_from_joined(&joined_input);

    // Two daemon-owned resolution choices.
    let choice1_desc = "Keep the newer record and archive the older one.";
    let choice2_desc = "Merge content into the newer record and archive the older one.";
    let choice1_id = derive_id(&["choice", &group_id, choice1_desc]);
    let choice2_id = derive_id(&["choice", &group_id, choice2_desc]);

    let choices = vec![
        build_obj([
            ("description", serde_json::Value::String(choice1_desc.to_string())),
            ("id", serde_json::Value::String(choice1_id)),
        ]),
        build_obj([
            ("description", serde_json::Value::String(choice2_desc.to_string())),
            ("id", serde_json::Value::String(choice2_id)),
        ]),
    ];

    // recordIDs: sorted drawers' ids (filedAt DESC, id ASC), lowercase hyphenated.
    // Swift's DuplicateGroup holds [UUID], so an id that is not a UUID is dropped.
    let record_ids: Vec<serde_json::Value> = sorted
        .iter()
        .filter_map(|d| parse_wire_uuid(&d.id))
        .map(|uuid| serde_json::Value::String(uuid.to_string()))
        .collect();

    build_obj([
        ("choices", serde_json::Value::Array(choices)),
        ("id", serde_json::Value::String(group_id)),
        ("reason", serde_json::Value::String(reason.to_string())),
        ("recordIDs", serde_json::Value::Array(record_ids)),
    ])
}

/// Derive ID from an already-joined input string.
///
/// Used by make_group where the id_parts array has been joined externally.
fn derive_id_from_joined(joined: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(REVIEW_NAMESPACE);
    hasher.update(joined.as_bytes());
    let digest = hasher.finalize();

    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    bytes[6] = (bytes[6] & 0x0F) | 0x50;
    bytes[8] = (bytes[8] & 0x3F) | 0x80;

    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0], bytes[1], bytes[2], bytes[3],
        bytes[4], bytes[5],
        bytes[6], bytes[7],
        bytes[8], bytes[9],
        bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
    )
}
