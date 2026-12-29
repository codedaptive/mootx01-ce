// codechi:test zit
//! Seed-file parse: fact and tunnel validation, and the row and byte ceilings.

use super::super::*;
use super::support::*;

#[test]
fn empty_fact_field_is_hard_error() {
    expect_error(
        &seed(
            ONE_RECORD,
            r#"[{"subject": "", "predicate": "p", "object": "o", "record_id": "r1"}]"#,
            "[]",
        ),
        &["fact[0]", "subject", "empty"],
    );
}

#[test]
fn dangling_fact_record_id_names_the_id() {
    expect_error(
        &seed(
            ONE_RECORD,
            r#"[{"subject": "s", "predicate": "p", "object": "o", "record_id": "r9999"}]"#,
            "[]",
        ),
        &["fact[0]", "record_id", "\"r9999\"", "does not resolve"],
    );
}

#[test]
fn dangling_tunnel_endpoints_name_the_id() {
    expect_error(
        &seed(
            ONE_RECORD,
            "[]",
            r#"[{"from": "r9", "to": "r1", "kind": "references"}]"#,
        ),
        &["tunnel[0]", "from", "\"r9\"", "does not resolve"],
    );
    expect_error(
        &seed(
            ONE_RECORD,
            "[]",
            r#"[{"from": "r1", "to": "r8", "kind": "references"}]"#,
        ),
        &["tunnel[0]", "to", "\"r8\"", "does not resolve"],
    );
}

#[test]
fn bad_tunnel_kind_lists_the_vocabulary() {
    expect_error(
        &seed(
            ONE_RECORD,
            "[]",
            r#"[{"from": "r1", "to": "r1", "kind": "links"}]"#,
        ),
        &["tunnel[0]", "kind", "links", "references"],
    );
}

#[test]
fn row_ceiling_is_hard_error() {
    let limits = JsonImportLimits {
        max_rows: 2,
        ..Default::default()
    };
    expect_parse_error(
        &seed(
            r#"[{"id": "r1", "content": "a", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                    {"id": "r2", "content": "b", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                    {"id": "r3", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]"#,
            "[]",
            "[]",
        ),
        &limits,
        &["row ceiling", "3", "2"],
    );
}

#[test]
fn byte_ceiling_is_hard_error_before_decode() {
    let limits = JsonImportLimits {
        max_seed_file_bytes: 16,
        ..Default::default()
    };
    expect_parse_error(&seed(ONE_RECORD, "[]", "[]"), &limits, &["byte ceiling", "16"]);
}
