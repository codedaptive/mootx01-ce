// codechi:test zit

use super::*;


#[test]
fn sqlite_declared_index_is_created_after_the_hop_that_adds_its_column() {
    let dir = ScratchDir::new("pk_index_after_ladder");
    let path = dir.file("estate.db");
    {
        let storage = open_sqlite(&path, &v1());
        storage.row_store().insert(TABLE, row("c1", "p")).expect("insert under v1");
        storage.close().expect("close v1");
    }
    upgrade_sqlite(&path, &v2_probed()).close().expect("close v2");

    let conn = read_only(&path);
    let probed: i64 = conn
        .query_row(&format!(r#"SELECT "n" FROM "{PROBE_TABLE}""#), [], |r| r.get(0))
        .expect("the 1->2 hop wrote the probe table");
    assert_eq!(
        probed, 0,
        "{INDEX} existed while the 1->2 hop ran: declared indices must be created after the ladder"
    );
    let ddl = sqlite_index_sql(&conn).expect("the declared index exists after open v2");
    assert!(ddl.contains("operational_bitmap"), "index DDL does not name the added column: {ddl}");
    assert!(sqlite_has_column(&conn, "operational_bitmap"), "the 1->2 hop did not add operational_bitmap");
}
