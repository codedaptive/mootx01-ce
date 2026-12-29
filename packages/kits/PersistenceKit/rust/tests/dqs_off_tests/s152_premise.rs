// codechi:test zit
//! S-152 premise: historical fixtures reopen DQS off and hold the rows their mapping names.

use super::*;

/// S-152 premise, Rust engine. `OLD_SHAPE` is the audit table in its old shape, with the real S-72 chronological
/// index built while the split columns do not exist. The file is built with DQS on from the shared SQL source,
/// then reopened through the routed open.
#[test]
fn s152_old_shape_chrono_index_reopens_dqs_off_on_the_linked_engine() {
    let dir = ScratchDir::new("pk_s152_old_shape");
    let path = dir.file("estate.sqlite");
    drop(crate::historical_fixtures::build_section_with_dqs_on(&path, "OLD_SHAPE"));
    s152_routed_dqs_off_reopen(&path, 2, IntegrityBeforeReindex::Ok);
}

/// S-152 premise, Rust engine. `STALE_CHRONO` is the stale-completed case: the chronological index was built while
/// the split columns did not exist, and the columns were then added with the zero default. The integrity mismatch
/// is the expected stale state.
#[test]
fn s152_stale_completed_chrono_index_reopens_dqs_off_on_the_linked_engine() {
    let dir = ScratchDir::new("pk_s152_stale_chrono");
    let path = dir.file("estate.sqlite");
    drop(crate::historical_fixtures::build_section_with_dqs_on(&path, "STALE_CHRONO"));
    s152_routed_dqs_off_reopen(&path, 2, IntegrityBeforeReindex::Mismatch);
}

/// S-152 premise on the checked-in bytes. The copy is the file both ports read, so this shows the Rust port's
/// routed reopen of the shared OLD_SHAPE file, not only of a file the test built.
#[test]
fn s152_checked_in_old_shape_bytes_reopen_dqs_off() {
    let dir = ScratchDir::new("pk_s152_bytes_old_shape");
    let path = dir.file("estate.sqlite");
    std::fs::copy(crate::historical_fixtures::fixture_path("OLD_SHAPE"), &path).expect("copy the OLD_SHAPE fixture");
    s152_routed_dqs_off_reopen(&path, 2, IntegrityBeforeReindex::Ok);
}

/// S-152 premise on the checked-in bytes: the shared STALE_CHRONO file, the stale-completed index.
#[test]
fn s152_checked_in_stale_completed_bytes_reopen_dqs_off() {
    let dir = ScratchDir::new("pk_s152_bytes_stale_chrono");
    let path = dir.file("estate.sqlite");
    std::fs::copy(crate::historical_fixtures::fixture_path("STALE_CHRONO"), &path)
        .expect("copy the STALE_CHRONO fixture");
    s152_routed_dqs_off_reopen(&path, 2, IntegrityBeforeReindex::Mismatch);
}

/// Every fixture file holds exactly the rows the mapping names, with the packed hlc and split columns it records.
/// Consumers address rows through `historical_fixtures::row_id`, so this is the proof that the address is right.
#[test]
fn s152_fixture_rows_match_the_mapping_for_every_variant() {
    for variant in crate::historical_fixtures::VARIANTS {
        let dir = ScratchDir::new(&format!("pk_s152_map_{}", variant.to_ascii_lowercase()));
        let path = dir.file("estate.sqlite");
        std::fs::copy(crate::historical_fixtures::fixture_path(variant), &path)
            .unwrap_or_else(|e| panic!("copy the {variant} fixture: {e}"));
        let conn = raw_connection(&path);
        crate::historical_fixtures::assert_dqs(&conn, false, "a routed reopen of the fixture");

        if variant == "OLD_SHAPE" {
            let stored: Vec<(String, i64)> = conn
                .prepare(r#"SELECT "event_id", "hlc" FROM "_storagekit_audit" ORDER BY "event_id""#)
                .expect("prepare the old-shape read")
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .expect("query the old-shape read")
                .map(|r| r.expect("row"))
                .collect();
            assert_eq!(
                stored,
                vec![
                    ("e0".to_owned(), tuple(1_000_000_000_000, 3, 7).packed() as i64),
                    ("e1".to_owned(), tuple(42, 1, 2).packed() as i64),
                ],
                "the OLD_SHAPE rows store their packed hlc"
            );
            continue;
        }

        let expected = mapped_rows(variant);
        let count: i64 = conn
            .query_row(r#"SELECT COUNT(*) FROM "_storagekit_audit""#, [], |r| r.get(0))
            .expect("count the fixture rows");
        assert_eq!(count, expected.len() as i64, "{variant} holds {} rows", expected.len());

        let number = crate::historical_fixtures::variant_number(variant);
        for mapped in expected {
            let id = crate::historical_fixtures::row_id(number, mapped.role).to_string();
            let (hlc, physical, logical, node): (i64, i64, i64, i64) = conn
                .query_row(
                    r#"SELECT "hlc", "physical_time", "logical_count", "node_id" FROM "_storagekit_audit" NOT INDEXED WHERE "row_id" = ?1"#,
                    rusqlite::params![id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .unwrap_or_else(|e| panic!("{variant} role {} must be addressable by row_id: {e}", mapped.role));
            let event = crate::historical_fixtures::event_id(number, mapped.role).to_string();
            let by_event: i64 = conn
                .query_row(
                    r#"SELECT COUNT(*) FROM "_storagekit_audit" NOT INDEXED WHERE "event_id" = ?1 AND "row_id" = ?2"#,
                    rusqlite::params![event, id],
                    |r| r.get(0),
                )
                .expect("count the row by its event id");
            assert_eq!(by_event, 1, "{variant} role {} is addressable by its event_id", mapped.role);
            assert_eq!(hlc, mapped.hlc.packed() as i64, "{variant} role {} packed hlc", mapped.role);
            assert_eq!(
                (physical, logical, node),
                (mapped.split.physical_time, mapped.split.logical_count as i64, mapped.split.node_id as i64),
                "{variant} role {} split columns", mapped.role
            );
        }
    }
}
