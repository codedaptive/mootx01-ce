// codechi:test zit
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// estate_admin_merge_tests.rs — the admin-section merge behind GET /api/estates
// (multi-estate-mount, Rust port). The merge combines the host's local
// EstateAdmin section with the daemon's /api/admin/estates section into one
// `admin.hosted` list. Estates are matched by UUID, compared ASCII-case-insensitively.
// It also covers the `dutyState` wire key that each row carries.
//
// Vectors V1-V8 are the shared contract vectors; the Swift twin uses the same names
// where the language allows. Every test here is a pure function over in-memory
// payloads: no store, no socket, no environment variables.
//
// These vectors pin the local-first union, whole daemon-row replacement, optional
// dutyState wire encoding, and duplicate daemon UUID ordering. The route-level
// test in tests/integration/estates_route_union_tests.rs reads serde_json::Value and asserts the
// daemon row and dutyState by UUID, never by hosted-row count.

use moot_mgr::admin_payloads::{EstateAdminEntry, EstateAdminPayload};
use moot_mgr::merge_admin_sections;

/// Fixture UUIDs in upper case. The trailing digits keep each estate distinct in
/// failure output.
const U1: &str = "AAAAAAAA-0000-0000-0000-000000000001";
const U2: &str = "AAAAAAAA-0000-0000-0000-000000000002";
const U3: &str = "AAAAAAAA-0000-0000-0000-000000000003";
const U4: &str = "AAAAAAAA-0000-0000-0000-000000000004";

/// The lowercase spelling of U1. A daemon may report a UUID in either case, so the
/// merge must treat U1 and this value as the same estate. It is written as a literal
/// rather than computed with `to_ascii_lowercase()`, so the vector is fixed text
/// and cannot drift with the helper.
const U1_LOWER: &str = "aaaaaaaa-0000-0000-0000-000000000001";

/// A row with the default backend ("SQLite"), the default mount state ("mounted"),
/// and no duty state. Used for local rows, which never carry a duty state, and for
/// daemon rows that omit the key. The kind is always "GLK".
fn e(uuid: &str, name: &str) -> EstateAdminEntry {
    e_full(uuid, name, "SQLite", "mounted", None)
}

/// A row with a duty state, on the default backend and mount state.
fn e_duty(uuid: &str, name: &str, duty: &str) -> EstateAdminEntry {
    e_full(uuid, name, "SQLite", "mounted", Some(duty))
}

/// The full row constructor. `duty` is `None` for a row with no duty state, which
/// is what the local EstateAdmin produces and what a daemon omitting the key yields.
fn e_full(
    uuid: &str,
    name: &str,
    backend: &str,
    mount: &str,
    duty: Option<&str>,
) -> EstateAdminEntry {
    EstateAdminEntry {
        estate_uuid: uuid.to_string(),
        estate_name: name.to_string(),
        kind: "GLK".to_string(),
        backend: backend.to_string(),
        mount_state: mount.to_string(),
        duty_state: duty.map(str::to_string),
    }
}

/// Wrap rows in a section. The section itself is the unit the merge's Option
/// tracks, so tests build it explicitly.
fn section(hosted: Vec<EstateAdminEntry>) -> EstateAdminPayload {
    EstateAdminPayload { hosted }
}

/// The hosted rows of a merge result. Panics, naming the failure, when the merge
/// returned None, because every vector that calls this has at least one side present.
fn hosted_of(merged: Option<EstateAdminPayload>) -> Vec<EstateAdminEntry> {
    merged
        .expect("merge must return Some when at least one side is present")
        .hosted
}

/// V1 (union): local [U1 "l1", U2 "l2"] and daemon [U3 "d3", duty "running"] merge to
/// [l1, l2, d3]. Local rows keep duty state None, and the daemon row keeps its own.
#[test]
fn v1_union_keeps_local_rows_then_appends_unmatched_daemon_rows() {
    let local = section(vec![e(U1, "l1"), e(U2, "l2")]);
    let daemon = section(vec![e_duty(U3, "d3", "running")]);
    let hosted = hosted_of(merge_admin_sections(Some(&local), Some(&daemon)));
    assert_eq!(
        hosted,
        vec![e(U1, "l1"), e(U2, "l2"), e_duty(U3, "d3", "running")],
        "V1: union of disjoint estates"
    );
}

/// V2 (collision, case-insensitive): local U1 and daemon U1_LOWER name the same estate.
/// The result holds exactly one row, and it is the WHOLE daemon row. The daemon's
/// lowercase UUID text, name, backend, mount state and duty state all come from the
/// daemon. No field of the local row survives.
#[test]
fn v2_collision_matches_uuid_case_insensitively_and_daemon_row_wins_whole() {
    let local = section(vec![e_full(U1, "local", "SQLite", "mounted", None)]);
    let daemon = section(vec![e_full(
        U1_LOWER,
        "daemon",
        "PostgreSQL",
        "quiesced",
        Some("running"),
    )]);
    let hosted = hosted_of(merge_admin_sections(Some(&local), Some(&daemon)));
    assert_eq!(
        hosted,
        vec![e_full(U1_LOWER, "daemon", "PostgreSQL", "quiesced", Some("running"))],
        "V2: exactly one row, the whole daemon row"
    );
    assert_eq!(hosted[0].estate_uuid, U1_LOWER, "V2: the daemon's lowercase UUID text is kept");
    assert_eq!(hosted[0].duty_state.as_deref(), Some("running"), "V2: dutyState from the daemon");
}

/// V3 (daemon down): a None daemon section leaves the local section unchanged.
/// Degradation must not drop local estates.
#[test]
fn v3_daemon_unreachable_returns_local_rows_unchanged() {
    let local = section(vec![e(U1, "l1"), e(U2, "l2")]);
    let merged = merge_admin_sections(Some(&local), None);
    assert_eq!(
        merged,
        Some(section(vec![e(U1, "l1"), e(U2, "l2")])),
        "V3: local section passes through when the daemon is absent"
    );
}

/// V4 (daemon row without dutyState): a daemon that predates the duty key still
/// decodes. The missing key becomes None, and the merge carries that None through
/// to the result row.
#[test]
fn v4_daemon_row_without_duty_state_decodes_to_none_and_merges_to_none() {
    let json = r#"{"hosted":[{"estateUUID":"aaaaaaaa-0000-0000-0000-000000000001","estateName":"d","kind":"GLK","backend":"SQLite","mountState":"mounted"}]}"#;
    let daemon: EstateAdminPayload =
        serde_json::from_str(json).expect("V4: a row without dutyState must decode");
    assert_eq!(daemon.hosted[0].duty_state, None, "V4: absent key decodes to None");

    let local = section(vec![e(U1, "local")]);
    let hosted = hosted_of(merge_admin_sections(Some(&local), Some(&daemon)));
    assert_eq!(
        hosted,
        vec![e_full(U1_LOWER, "d", "SQLite", "mounted", None)],
        "V4: daemon row replaces the local row"
    );
    assert_eq!(hosted[0].duty_state, None, "V4: dutyState stays None after the merge");
}

/// V5 (order): local rows keep their order. A collided local row is replaced in its own
/// slot by the daemon row. Unmatched daemon rows follow, in daemon order.
/// local [U2, U1] and daemon [U4, u1 (duty "stopped"), U3] give
/// [U2 local, u1 daemon in U1's slot, U4 daemon, U3 daemon].
#[test]
fn v5_order_is_local_order_then_unmatched_daemon_order() {
    let local = section(vec![e(U2, "l2"), e(U1, "l1")]);
    let daemon = section(vec![
        e(U4, "d4"),
        e_duty(U1_LOWER, "d1", "stopped"),
        e(U3, "d3"),
    ]);
    let hosted = hosted_of(merge_admin_sections(Some(&local), Some(&daemon)));
    assert_eq!(
        hosted,
        vec![
            e(U2, "l2"),
            e_duty(U1_LOWER, "d1", "stopped"),
            e(U4, "d4"),
            e(U3, "d3"),
        ],
        "V5: local order, then unmatched daemon order"
    );
}

/// V6 (edges): both sides absent give None. An absent local with a present daemon gives
/// the daemon section as-is. An empty local section with an absent daemon gives
/// Some(empty). The Option tracks whether a section is present, not how many rows it holds.
#[test]
fn v6_edges_both_absent_is_none_and_one_side_passes_through() {
    assert_eq!(merge_admin_sections(None, None), None, "V6: (nil, nil) is nil");

    let daemon = section(vec![e_duty(U3, "d3", "running")]);
    assert_eq!(
        merge_admin_sections(None, Some(&daemon)),
        Some(section(vec![e_duty(U3, "d3", "running")])),
        "V6: (nil, [d3]) is [d3]"
    );

    let empty_local = section(vec![]);
    assert_eq!(
        merge_admin_sections(Some(&empty_local), None),
        Some(section(vec![])),
        "V6: (Some([]), nil) is Some([]), not nil"
    );
}

/// V8 (duplicate daemon UUIDs): the first row wins a local match; unmatched
/// duplicates are appended in daemon order, including with a present empty local.
#[test]
fn v8_duplicate_daemon_uuids_first_match_wins_and_unmatched_duplicates_append() {
    let daemon = section(vec![e(U1, "a"), e(U1_LOWER, "b")]);
    let local = section(vec![e(U1, "l")]);
    assert_eq!(
        hosted_of(merge_admin_sections(Some(&local), Some(&daemon))),
        vec![e(U1, "a")],
        "V8: the first daemon row wins a local match"
    );

    let empty_local = section(vec![]);
    assert_eq!(
        hosted_of(merge_admin_sections(Some(&empty_local), Some(&daemon))),
        vec![e(U1, "a"), e(U1_LOWER, "b")],
        "V8: unmatched duplicate rows retain daemon order"
    );
}

/// V7 (round trip): dutyState "running" is written as a key and decodes back to an
/// equal entry. A nil dutyState is omitted from the encoded object. It is not written
/// as null, because the daemon and the Swift host both treat an absent key as nil.
#[test]
fn v7_duty_state_round_trips_and_nil_is_omitted_from_the_encoding() {
    let running = e_duty(U3, "d3", "running");
    let encoded = serde_json::to_string(&running).expect("V7: encode a running entry");
    assert!(
        encoded.contains(r#""dutyState":"running""#),
        "V7: running entry must encode its dutyState key, got {encoded}"
    );
    let back: EstateAdminEntry =
        serde_json::from_str(&encoded).expect("V7: decode the running entry");
    assert_eq!(back, running, "V7: running entry decodes equal to the original");

    let local = e(U1, "l1");
    let encoded = serde_json::to_string(&local).expect("V7: encode a nil-duty entry");
    assert!(
        !encoded.contains("dutyState"),
        "V7: nil dutyState must be omitted from the encoding, got {encoded}"
    );
}
