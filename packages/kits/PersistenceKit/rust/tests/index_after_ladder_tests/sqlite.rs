// codechi:test zit

use super::*;


#[test]
fn sqlite_fresh_estate_opened_at_v2_has_the_column_and_the_index() {
    let dir = ScratchDir::new("pk_index_after_ladder");
    let path = dir.file("estate.db");
    open_sqlite(&path, &v2(true)).close().expect("close fresh v2");

    let conn = read_only(&path);
    assert!(sqlite_has_column(&conn, "operational_bitmap"), "fresh v2 estate lacks operational_bitmap");
    let ddl = sqlite_index_sql(&conn).expect("fresh v2 estate has the declared index");
    assert!(ddl.contains("operational_bitmap"), "index DDL does not name the column: {ddl}");
}
