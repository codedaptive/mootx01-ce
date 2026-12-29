// codechi:test zit
//! write_confirmation.rs — the shared write-confirmation vectors W1-W15 (SPEC § 5 B-6).
//!
//! `bridge::confirms_write(reply, format)` decides whether a secondary backend's
//! write reply proves the write was stored. The bridge reads the reply by that
//! backend's own `resultFormat`, after the mirror checks have passed. The
//! names and inputs here are the shared vectors; the Swift port asserts the same
//! names with the same inputs, so a vector that changes here must change there.
//!
//! This module checks confirmation and refusal for both result formats. It is one module
//! of the crate's single integration-test program (tests/main.rs). Run it alone through
//! `make test-one DIR=apps/moot-bridge/rust` with `CARGO_TEST_ARGS="write_confirmation::"`.

use moot_bridge::bridge::confirms_write;
use moot_bridge::config::ResultFormat;
use serde_json::{json, Value};

/// A full JSON-RPC reply object whose `result.content` is `content`.
fn reply_with_content(content: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": 1, "result": { "content": content } })
}

/// A full JSON-RPC reply object carrying one text item.
fn reply_with_text(text: &str) -> Value {
    reply_with_content(json!([{ "type": "text", "text": text }]))
}

/// The mootx01 result shape.
fn moot_text() -> ResultFormat {
    ResultFormat::MootText
}

/// The MemPalace-style result shape. `idKey` is `None` when the server returns no
/// stable id. `contentKey` is not read by write confirmation, so it is fixed here.
fn json_objects(id_key: Option<&str>) -> ResultFormat {
    ResultFormat::JsonObjects {
        id_key: id_key.map(str::to_owned),
        content_key: "text".to_owned(),
    }
}

/// Asserts one vector: `confirms_write(reply, format)` must equal `expected`.
fn check(vector: &str, reply: &Value, format: &ResultFormat, expected: bool) {
    assert_eq!(
        confirms_write(reply, format),
        expected,
        "{vector}: confirms_write({reply}, {format:?}) must be {expected}"
    );
}

// MARK: - mootText: `filed memory <UUID>` (W1-W7)

/// W1: a lowercase UUID after `filed memory ` confirms.
#[test]
fn w01_moot_text_lowercase_uuid_confirms() {
    check(
        "W1",
        &reply_with_text("filed memory 0f8fad5b-d9cb-469f-a165-70867728950e"),
        &moot_text(),
        true,
    );
}

/// W2: uppercase hex is accepted, and text after the 36 UUID characters is not read.
#[test]
fn w02_moot_text_uppercase_uuid_with_trailing_note_confirms() {
    check(
        "W2",
        &reply_with_text("filed memory 0F8FAD5B-D9CB-469F-A165-70867728950E\nnote: x"),
        &moot_text(),
        true,
    );
}

/// W3: a prefix that is not a UUID fails.
#[test]
fn w03_moot_text_non_uuid_fails() {
    check("W3", &reply_with_text("filed memory not-a-uuid"), &moot_text(), false);
}

/// W4: the prefix is exact and lowercase, so `Filed memory` fails.
#[test]
fn w04_moot_text_capitalised_prefix_fails() {
    check(
        "W4",
        &reply_with_text("Filed memory 0f8fad5b-d9cb-469f-a165-70867728950e"),
        &moot_text(),
        false,
    );
}

/// W5: a UUID one character short (35 characters) fails.
#[test]
fn w05_moot_text_uuid_one_character_short_fails() {
    check(
        "W5",
        &reply_with_text("filed memory 0f8fad5b-d9cb-469f-a165-70867728950"),
        &moot_text(),
        false,
    );
}

/// W6: a reply with no text item fails. Here `content` is an empty array.
#[test]
fn w06_moot_text_empty_content_fails() {
    check("W6", &reply_with_content(json!([])), &moot_text(), false);
}

/// W7: only the first TEXT item is read, so a leading image item is skipped and the
/// text item after it is the one that confirms.
#[test]
fn w07_moot_text_first_text_item_is_the_one_read() {
    let reply = reply_with_content(json!([
        { "type": "image", "data": "x" },
        { "type": "text", "text": "filed memory 0f8fad5b-d9cb-469f-a165-70867728950e" }
    ]));
    check("W7", &reply, &moot_text(), true);
}

// MARK: - jsonObjects: the text parses as a JSON object (W8-W15)

/// W8: the text is a JSON object and `drawer_id` holds a non-empty string.
#[test]
fn w08_json_objects_id_key_present_confirms() {
    check(
        "W8",
        &reply_with_text(r#"{"success":true,"drawer_id":"x"}"#),
        &json_objects(Some("drawer_id")),
        true,
    );
}

/// W9: a failure object with no `drawer_id` fails, even though it is a JSON object.
#[test]
fn w09_json_objects_success_false_without_id_fails() {
    check(
        "W9",
        &reply_with_text(r#"{"success":false,"error":"e"}"#),
        &json_objects(Some("drawer_id")),
        false,
    );
}

/// W10: MemPalace's "no palace" failure carries no `drawer_id`, so it fails.
#[test]
fn w10_json_objects_no_palace_error_fails() {
    check(
        "W10",
        &reply_with_text(r#"{"error":"No palace found"}"#),
        &json_objects(Some("drawer_id")),
        false,
    );
}

/// W11: text that does not parse as JSON fails.
#[test]
fn w11_json_objects_non_json_text_fails() {
    check(
        "W11",
        &reply_with_text("not json"),
        &json_objects(Some("drawer_id")),
        false,
    );
}

/// W12: an empty `drawer_id` string is not a non-empty id, so it fails.
#[test]
fn w12_json_objects_empty_id_fails() {
    check(
        "W12",
        &reply_with_text(r#"{"drawer_id":""}"#),
        &json_objects(Some("drawer_id")),
        false,
    );
}

/// W13: with no `idKey`, any JSON object confirms by parsing alone.
#[test]
fn w13_json_objects_without_id_key_any_object_confirms() {
    check(
        "W13",
        &reply_with_text(r#"{"anything":1}"#),
        &json_objects(None),
        true,
    );
}

/// W14: with no `idKey`, a JSON array is not an object, so it fails.
#[test]
fn w14_json_objects_without_id_key_array_fails() {
    check("W14", &reply_with_text("[1,2]"), &json_objects(None), false);
}

/// W15: a pretty-printed multi-line object parses the same as a compact one.
#[test]
fn w15_json_objects_pretty_multiline_confirms() {
    check(
        "W15",
        &reply_with_text("{\n  \"success\": true,\n  \"drawer_id\": \"d1\"\n}"),
        &json_objects(Some("drawer_id")),
        true,
    );
}
