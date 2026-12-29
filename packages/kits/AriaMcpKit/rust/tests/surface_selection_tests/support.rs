//! Shared setup for the selected-surface tests: the fixture vector lookup, the
//! JSON-schema conformance walk with its UUID and RFC 3339 checks, the released
//! output schema a client reads from `tools/list`, the propose contract check and
//! the ISO 8601 renderer.

use std::collections::BTreeMap;

use aria_mcp::dispatcher::Dispatcher;

use crate::dispatch_support::tool_list;

pub(super) fn vector<'a>(fixture: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
    fixture["vectors"]
        .as_array()
        .expect("shared vectors array")
        .iter()
        .find(|entry| entry["name"] == name)
        .unwrap_or_else(|| panic!("shared vector missing: {name}"))
}

/// Keywords that annotate a schema without constraining the value it describes.
const SCHEMA_ANNOTATION_KEYWORDS: [&str; 7] = [
    "$comment", "$defs", "$schema", "default", "description", "examples", "title",
];

/// Keywords `schema_violation` checks.
const SCHEMA_CHECKED_KEYWORDS: [&str; 9] = [
    "additionalProperties", "const", "enum", "format", "items", "minLength",
    "properties", "required", "type",
];

/// The first way `value` breaks `schema`, named by its JSON path, or `None` when
/// it conforms.
///
/// The walk recurses through every object and every array item, so a violation
/// at any depth is found, not only one level down. A schema keyword the walk does
/// not check is reported as a violation of its own: a schema this walk cannot
/// read fails the test instead of passing values it never looked at.
fn schema_violation(value: &serde_json::Value, schema: &serde_json::Value, path: &str) -> Option<String> {
    use serde_json::Value;

    let Some(schema) = schema.as_object() else {
        return Some(format!("{path}: schema is not an object"));
    };
    if let Some(keyword) = schema.keys().find(|keyword| {
        !SCHEMA_CHECKED_KEYWORDS.contains(&keyword.as_str())
            && !SCHEMA_ANNOTATION_KEYWORDS.contains(&keyword.as_str())
    }) {
        return Some(format!("{path}: schema keyword \"{keyword}\" is not checked by this walk"));
    }
    if let Some(constant) = schema.get("const") {
        if value != constant {
            return Some(format!("{path}: expected constant {constant}, got {value}"));
        }
    }
    if let Some(choices) = schema.get("enum").and_then(Value::as_array) {
        if !choices.contains(value) {
            return Some(format!("{path}: {value} is not one of {choices:?}"));
        }
    }
    let kind = schema.get("type").and_then(Value::as_str);
    let kind_matches = match kind {
        None => true,
        Some("object") => value.is_object(),
        Some("array") => value.is_array(),
        Some("string") => value.is_string(),
        Some("boolean") => value.is_boolean(),
        Some("integer") => value.is_i64() || value.is_u64(),
        Some("number") => value.is_number(),
        Some(other) => return Some(format!("{path}: schema type \"{other}\" is not checked by this walk")),
    };
    if !kind_matches {
        return Some(format!("{path}: expected {}, got {value}", kind.unwrap_or("any")));
    }
    if let Some(text) = value.as_str() {
        if let Some(minimum) = schema.get("minLength").and_then(Value::as_u64) {
            if (text.chars().count() as u64) < minimum {
                return Some(format!("{path}: \"{text}\" is shorter than minLength {minimum}"));
            }
        }
        match schema.get("format").and_then(Value::as_str) {
            Some("uuid") if !is_canonical_uuid(text) => {
                return Some(format!("{path}: \"{text}\" is not a lowercase hyphenated UUID"));
            }
            Some("date-time") if !is_utc_date_time(text) => {
                return Some(format!("{path}: \"{text}\" is not an RFC 3339 UTC instant"));
            }
            Some("uuid" | "date-time") | None => {}
            Some(other) => return Some(format!("{path}: format \"{other}\" is not checked by this walk")),
        }
    }
    if let Some(object) = value.as_object() {
        let properties = schema.get("properties").and_then(Value::as_object);
        if let Some(required) = schema.get("required").and_then(Value::as_array) {
            for key in required.iter().filter_map(Value::as_str) {
                if !object.contains_key(key) {
                    return Some(format!("{path}: required key \"{key}\" is missing"));
                }
            }
        }
        match schema.get("additionalProperties") {
            None | Some(Value::Bool(true)) => {}
            Some(Value::Bool(false)) => {
                for key in object.keys() {
                    if !properties.is_some_and(|declared| declared.contains_key(key)) {
                        return Some(format!("{path}: undeclared key \"{key}\" violates additionalProperties:false"));
                    }
                }
            }
            Some(other) => return Some(format!("{path}: additionalProperties {other} is not checked by this walk")),
        }
        if let Some(declared) = properties {
            for (key, child_schema) in declared {
                if let Some(child) = object.get(key) {
                    if let Some(violation) = schema_violation(child, child_schema, &format!("{path}.{key}")) {
                        return Some(violation);
                    }
                }
            }
        }
    }
    if let Some(items) = value.as_array() {
        if let Some(item_schema) = schema.get("items") {
            for (index, item) in items.iter().enumerate() {
                if let Some(violation) = schema_violation(item, item_schema, &format!("{path}[{index}]")) {
                    return Some(violation);
                }
            }
        }
    }
    None
}

/// Panics with the first violation of `value` against `schema`.
pub(super) fn assert_conforms(value: &serde_json::Value, schema: &serde_json::Value, path: &str) {
    if let Some(violation) = schema_violation(value, schema, path) {
        panic!("{violation}; value: {value}");
    }
}

/// True for the canonical form the wire carries: lowercase, hyphenated, 36 characters.
fn is_canonical_uuid(text: &str) -> bool {
    uuid::Uuid::parse_str(text).is_ok_and(|id| id.hyphenated().to_string() == text)
}

/// True for an RFC 3339 instant in UTC (`Z`), with an optional fraction.
/// Checks Gregorian month lengths and leap years as well as clock ranges.
pub(super) fn is_utc_date_time(text: &str) -> bool {
    let Some(body) = text.strip_suffix('Z') else {
        return false;
    };
    let (whole, fraction) = match body.split_once('.') {
        Some((whole, fraction)) => (whole, Some(fraction)),
        None => (body, None),
    };
    if fraction.is_some_and(|digits| digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit())) {
        return false;
    }
    let bytes = whole.as_bytes();
    if bytes.len() != 19 {
        return false;
    }
    let separators_hold = [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')]
        .iter()
        .all(|&(index, separator)| bytes[index] == separator);
    let digits_hold = [0, 1, 2, 3, 5, 6, 8, 9, 11, 12, 14, 15, 17, 18]
        .iter()
        .all(|&index| bytes[index].is_ascii_digit());
    if !(separators_hold && digits_hold) {
        return false;
    }
    // The bytes at these offsets were checked to be ASCII digits above, so the
    // slices sit on character boundaries.
    let field = |start: usize| -> u32 { whole[start..start + 2].parse().unwrap_or(99) };
    let year: u32 = whole[..4].parse().unwrap();
    let (month, day, hour, minute, second) = (field(5), field(8), field(11), field(14), field(17));
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=max_day).contains(&day) && hour <= 23 && minute <= 59 && second <= 60
}

/// The hunt's cached reference expiry: the pinned instant plus the ten-minute
/// reference TTL (2023-11-14T22:23:20.999Z), floored to whole seconds on the wire.
pub(super) const HUNT_EXPIRES_AT: &str = "2023-11-14T22:23:20Z";

/// The output schema a client receives for `name` from `tools/list`. The
/// dispatcher builds that entry from the same registry the operation declares,
/// so this is the released contract as a client reads it.
pub(super) fn released_output_schema(dispatcher: &Dispatcher, name: &str) -> serde_json::Value {
    let listed = tool_list(dispatcher);
    let tool = listed["result"]["tools"]
        .as_array()
        .expect("tools/list result carries a tools array")
        .iter()
        .find(|tool| tool["name"] == name)
        .unwrap_or_else(|| panic!("tools/list lacks {name}"));
    tool["outputSchema"].clone()
}

/// The propose contract on one successful `data` object, asserted explicitly
/// because the released schema cannot state all of it. The checks are: exactly
/// two keys; `expires_at` equal to the given whole-second UTC instant;
/// one row per requested candidate, in request order (a created or existing
/// row's `tunnel_id` is the stored tunnel joining the pair of the candidate
/// requested at that position: `pairs` from the hunt, `tunnels` read from the
/// estate after the call); a status from the three-value enum; a canonical UUID
/// `tunnel_id` and the `proposed` lifecycle on created and existing rows; and no
/// optional keys on settled rows. Returns the statuses in row order.
pub(super) fn assert_propose_data(
    data: &serde_json::Value,
    requested: &[String],
    pairs: &BTreeMap<String, std::collections::BTreeSet<String>>,
    tunnels: &BTreeMap<String, std::collections::BTreeSet<String>>,
    analysis_ref: &str,
    expires_at: &str,
) -> Vec<String> {
    use std::collections::BTreeSet;

    let top: BTreeSet<&str> = data.as_object().expect("propose data is an object")
        .keys().map(String::as_str).collect();
    assert_eq!(top, BTreeSet::from(["candidates", "expires_at"]), "propose data keys: {data}");
    assert!(!analysis_ref.is_empty(), "the hunt reference is nonempty");
    assert_eq!(data["expires_at"], expires_at, "expires_at is the hunt's cached expiry, floored to whole UTC seconds");
    assert!(
        is_utc_date_time(expires_at) && !expires_at.contains('.'),
        "expires_at is a whole-second UTC instant: {expires_at}"
    );

    let rows = data["candidates"].as_array().expect("candidates is an array");
    assert_eq!(rows.len(), requested.len(), "one row per requested candidate: {data}");
    let mut statuses = Vec::with_capacity(rows.len());
    for (row, candidate_id) in rows.iter().zip(requested) {
        assert!(!candidate_id.is_empty(), "requested candidate IDs are nonempty");
        assert!(row.get("candidate_id").is_none(), "candidate ids are not echoed: {data}");
        let row_keys: BTreeSet<&str> = row.as_object().expect("row is an object")
            .keys().map(String::as_str).collect();
        let status = row["status"].as_str().expect("status is a string");
        match status {
            "created" | "existing" => {
                assert_eq!(
                    row_keys,
                    BTreeSet::from(["lifecycle", "status", "tunnel_id"]),
                    "a {status} row carries its tunnel: {row}"
                );
                let tunnel_id = row["tunnel_id"].as_str().expect("tunnel_id is a string");
                assert!(is_canonical_uuid(tunnel_id), "tunnel_id is a canonical UUID: {tunnel_id}");
                assert_eq!(row["lifecycle"], "proposed", "a proposal is filed under the proposed lifecycle: {row}");
                assert_eq!(tunnels.get(tunnel_id), Some(&pairs[candidate_id]),
                    "the row at {candidate_id}'s position names the tunnel filed for its pair: {data}");
            }
            "settled" => assert_eq!(
                row_keys,
                BTreeSet::from(["status"]),
                "a settled row carries no optional keys: {row}"
            ),
            other => panic!("status must be created, existing or settled, got {other}"),
        }
        statuses.push(status.to_owned());
    }
    statuses
}

pub(super) fn iso8601_utc(millis: i64) -> String {
    let seconds = millis / 1_000;
    let days = seconds / 86_400;
    let time_of_day = seconds % 86_400;
    // Civil-date conversion from days since 1970-01-01 (Howard Hinnant's
    // algorithm), so the test needs no date dependency.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y, m, d, time_of_day / 3_600, (time_of_day % 3_600) / 60, time_of_day % 60
    )
}
