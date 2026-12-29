use super::*;

/// R-76 end to end. A source holding contract vectors 1-8 must digest the same
/// as its export read with the key. The digest folds every rowid, so one
/// renumbered rowid in any covered table makes the two digests differ. The
/// tables are: a keyless table with a rowid gap (1), an INTEGER PRIMARY KEY (2),
/// an indexed table (3), a WITHOUT ROWID table (4), a table with a quoted name
/// (5), a keyless table with a trigger log (6), a table with a column named
/// rowid (7), and a table with a VIRTUAL generated column (8).
#[test]
fn export_rowid_source_digest_equals_copy_digest() {
    let source = TempDb::new("export_rowid_source");
    let copy = TempDb::new("export_rowid_copy");
    {
        let conn = estate_encryption::sqlite_open_v2(&source.path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization succeeds")
            .expect("create the source");
        conn.execute_batch(
            r#"
            CREATE TABLE r(v);
            INSERT INTO r(v) VALUES ('a'), ('b'), ('c'), ('d');
            DELETE FROM r WHERE rowid = 2;
            CREATE TABLE ipk(id INTEGER PRIMARY KEY, v);
            INSERT INTO ipk(id, v) VALUES (1, 'a'), (2, 'b'), (3, 'c'), (4, 'd');
            DELETE FROM ipk WHERE id = 2;
            CREATE TABLE idx(v);
            CREATE INDEX idx_v ON idx(v);
            INSERT INTO idx(v) VALUES ('a'), ('b'), ('c'), ('d');
            DELETE FROM idx WHERE rowid = 2;
            CREATE TABLE wr(k PRIMARY KEY, v) WITHOUT ROWID;
            INSERT INTO wr(k, v) VALUES ('a', 1), ('b', 2), ('c', 3);
            CREATE TABLE "ds_""x y"(v);
            INSERT INTO "ds_""x y"(v) VALUES ('a'), ('b'), ('c'), ('d');
            DELETE FROM "ds_""x y" WHERE rowid = 2;
            CREATE TABLE trg(v);
            CREATE TABLE trglog(id INTEGER PRIMARY KEY, note);
            CREATE TRIGGER trg_ins AFTER INSERT ON trg BEGIN
                INSERT INTO trglog(note) VALUES ('ins:' || NEW.v);
            END;
            CREATE TRIGGER trg_del AFTER DELETE ON trg BEGIN
                INSERT INTO trglog(note) VALUES ('del:' || OLD.v);
            END;
            INSERT INTO trg(v) VALUES ('a'), ('b'), ('c'), ('d');
            DELETE FROM trg WHERE rowid = 2;
            CREATE TABLE shadow(rowid TEXT, v);
            INSERT INTO shadow(rowid, v) VALUES ('x', 'a'), ('y', 'b'), ('z', 'c');
            DELETE FROM shadow WHERE _rowid_ = 2;
            CREATE TABLE gen(a, b AS (a * 2) VIRTUAL);
            INSERT INTO gen(a) VALUES (1), (2), (3);
            DELETE FROM gen WHERE rowid = 2;
            "#,
        )
        .expect("build the source");
    }
    let key = [0x5c_u8; estate_encryption::INSTALL_KEY_BYTE_COUNT];
    estate_encryption::export_encrypted_copy(&source.path, &copy.path, &key)
        .expect("the export must succeed");
    let source_conn =
        estate_encryption::open_raw(&source.path, None).expect("open the source");
    let copy_conn =
        estate_encryption::open_raw(&copy.path, Some(&key)).expect("open the copy with the key");
    let from_source = estate_digest(&source_conn).expect("digest of the source");
    let from_copy = estate_digest(&copy_conn).expect("digest of the copy");
    assert_eq!(
        from_source, from_copy,
        "the export must keep every rowid that the digest folds"
    );
}
