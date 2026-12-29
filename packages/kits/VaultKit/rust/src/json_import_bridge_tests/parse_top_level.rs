// codechi:test rit
//! Seed-file parse: the valid fixture, event-time instants and the top-level shape.

use super::super::*;
use super::support::*;
use crate::json_import_bridge::parse_utc_iso8601_ms::parse_utc_iso8601_ms;
use locus_kit::{
    adjectives::{AdjectiveExportability, AdjectiveSensitivity},
    drawer_operational::ContentKind,
    tunnel_operational::TunnelKind,
};

#[test]
fn valid_fixture_parses_with_defaults_and_file_order() {
    let data = std::fs::read(fixture_seed_path()).expect("fixture readable");
    let file = JsonSeedFile::parse(&data, &JsonImportLimits::default(), 1_790_000_000_000).expect("valid");

    assert_eq!(file.format_version, 1);
    assert_eq!(file.name, "fixture-valid-seed");
    assert_eq!(file.records.len(), 3);
    assert_eq!(file.facts.len(), 2);
    assert_eq!(file.tunnels.len(), 2);

    // records array order IS ingestion order — never sorted.
    let ids: Vec<&str> = file.records.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["r0001", "r0002", "r0003"]);

    // Optional fields get schema-v1 defaults.
    let r2 = &file.records[1];
    assert_eq!(r2.wing, None);
    assert_eq!(r2.kind, ContentKind::Prose);
    assert_eq!(r2.sensitivity, AdjectiveSensitivity::Normal);
    assert_eq!(r2.exportability, AdjectiveExportability::Private);

    // Explicit fields survive verbatim.
    let r3 = &file.records[2];
    assert_eq!(r3.wing.as_deref(), Some("Benchmark"));
    assert_eq!(r3.kind, ContentKind::Transcript);
    assert_eq!(r3.sensitivity, AdjectiveSensitivity::Elevated);
    assert_eq!(r3.exportability, AdjectiveExportability::Public);

    // Tunnel kinds decode from the closed vocabulary.
    assert_eq!(file.tunnels[0].kind, TunnelKind::Supersedes);
    assert_eq!(file.tunnels[1].kind, TunnelKind::References);
    assert_eq!(file.tunnels[1].label, None);
}

#[test]
fn fractional_second_utc_event_time_parses_to_exact_instant() {
    let file = parse_str(&seed(
        r#"[{"id": "r1", "content": "c", "event_time": "2026-01-05T08:15:00.250Z", "room": "rm"}]"#,
        "[]",
        "[]",
    ))
    .expect("valid");
    let base = parse_utc_iso8601_ms("2026-01-05T08:15:00Z").unwrap();
    assert_eq!(file.records[0].event_time_ms, base + 250);
}

#[test]
fn malformed_json_is_one_hard_error() {
    expect_error("{not json", &["malformed JSON"]);
}

#[test]
fn top_level_array_rejected() {
    expect_error("[1, 2]", &["top level", "object"]);
}

#[test]
fn wrong_format_version_names_the_version_found() {
    expect_error(
        r#"{"format_version": 2, "name": "t", "records": []}"#,
        &["format_version", "2", "expected 1"],
    );
}

#[test]
fn missing_format_version_is_hard_error() {
    expect_error(r#"{"name": "t", "records": []}"#, &["format_version", "missing"]);
}

#[test]
fn missing_or_empty_name_is_hard_error() {
    expect_error(r#"{"format_version": 1, "records": []}"#, &["name", "missing or empty"]);
    expect_error(
        r#"{"format_version": 1, "name": "", "records": []}"#,
        &["name", "missing or empty"],
    );
}

#[test]
fn missing_records_is_hard_error() {
    expect_error(r#"{"format_version": 1, "name": "t"}"#, &["records", "missing"]);
}

#[test]
fn unknown_top_level_key_rejected() {
    expect_error(
        r#"{"format_version": 1, "name": "t", "records": [], "extra": 1}"#,
        &["unknown top-level key", "extra"],
    );
}
