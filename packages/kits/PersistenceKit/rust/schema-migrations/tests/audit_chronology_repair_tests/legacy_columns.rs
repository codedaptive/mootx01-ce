// codechi:test rit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology};
use rusqlite::params;
use substrate_types::hlc::HLC;
use super::estate_support::{Seeded, assert_chronology_healthy, assert_reads_back};
use super::observer_support::Observer;
use super::probe_support::stored;
use super::row_support::{Stored, at, expected_stored, insert_legacy, insert_stored, packed};
use super::support::{LEGACY_TABLE, REPAIR_NOW_MS, TempDb, raw, storage_at};

#[test]
fn push1_missing_split_subsets_recover_entire_tuple() {
    const SPLIT: [&str; 3] = ["physical_time", "logical_count", "node_id"];
    let damaged = [
        at(1_000_000_000, 3, 2),
        at((1 << 40) - 1, 0xFFFF, 127),
        at(7, 0, -128),
        at(5, 1, -3),
        at(0, 0, 0),
    ];
    let complete: Vec<HLC> = damaged
        .into_iter()
        .chain([at(1_700_000_000_000_000, 7, 3), at(1_700_000_000_000_000, 70_000, 300)])
        .collect();
    for mask in 0u32..8 {
        let intact = mask == 0;
        let hlcs = if intact { complete.as_slice() } else { damaged.as_slice() };
        let present: Vec<&str> = (0..SPLIT.len()).filter(|&i| mask & (1 << i) == 0).map(|i| SPLIT[i]).collect();
        let db = TempDb::new(&format!("subset_{mask}"));
        let conn = raw(&db.0);
        conn.execute_batch(LEGACY_TABLE).expect("legacy audit table");
        for column in &present {
            conn.execute_batch(&format!(
                r#"ALTER TABLE "_storagekit_audit" ADD COLUMN "{column}" INTEGER NOT NULL DEFAULT 0"#
            ))
            .expect("add a surviving component");
        }
        let mut seeded = Vec::new();
        for &h in hlcs {
            let (event, row) = if intact {
                insert_stored(&conn, Stored::of(h))
            } else {
                let (event, row) = insert_legacy(&conn, Some(packed(h)));
                for column in &present {
                    conn.execute(
                        &format!(r#"UPDATE "_storagekit_audit" SET "{column}" = 9 WHERE "event_id" = ?1"#),
                        params![event.to_string()],
                    )
                    .expect("set a surviving component");
                }
                (event, row)
            };
            seeded.push(Seeded { event, row, hlc: h });
        }
        drop(conn);

        let storage = storage_at(&db.0);
        let repaired = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS);
        let expected_repaired = if intact { 0 } else { hlcs.len() as i64 };
        assert!(
            matches!(&repaired, Ok(r) if r.rows_repaired == expected_repaired),
            "a complete table restores no row, and a table missing a split component restores every row (mask {mask}): {repaired:?}"
        );
        let observer = Observer::open(&db.0);
        let columns = observer.audit_columns();
        for column in SPLIT {
            assert!(columns.iter().any(|c| c == column), "{column} is added (mask {mask})");
        }
        let conn = raw(&db.0);
        for s in &seeded {
            assert_eq!(stored(&conn, s.event), expected_stored(s.hlc), "the whole tuple matches (mask {mask})");
        }
        drop(conn);
        assert_chronology_healthy(&db.0);
        assert_reads_back(&storage, &seeded);
    }
}
