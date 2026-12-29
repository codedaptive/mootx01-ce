use persistence_kit::AuditEvent;

pub(crate) const ESTATE: &str = "00000000-0000-0000-0000-000000000001";
pub(crate) const ROW: &str = "00000000-0000-0000-0000-000000000002";

pub(crate) fn legacy_file(path: &str, version: u8) {
    let db = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    let qids = if version >= 3 { "\"before_lattice_qid\" INTEGER, \"after_lattice_qid\" INTEGER NOT NULL DEFAULT 0," } else { "" };
    let reason = if version >= 2 { "\"reason\" TEXT," } else { "" };
    db.execute_batch(&format!(r#"
CREATE TABLE IF NOT EXISTS "_storagekit_audit" (
  "event_id" TEXT NOT NULL, "hlc" INTEGER NOT NULL,
  "physical_time" INTEGER NOT NULL, "logical_count" INTEGER NOT NULL, "node_id" INTEGER NOT NULL,
  "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL, "verb" TEXT NOT NULL,
  "before_adjective" INTEGER, "before_operational" INTEGER, "before_provenance" INTEGER,
  "after_adjective" INTEGER NOT NULL, "after_operational" INTEGER NOT NULL,
  "after_provenance" INTEGER NOT NULL, "before_lattice_anchor" INTEGER,
  "after_lattice_anchor" INTEGER NOT NULL, {qids} "actor" TEXT NOT NULL, {reason}
  PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
"#)).unwrap();
    db.execute_batch(r#"
INSERT INTO _storagekit_audit (event_id,hlc,physical_time,logical_count,node_id,estate_uuid,row_id,verb,
 before_adjective,before_operational,before_provenance,after_adjective,after_operational,after_provenance,
 before_lattice_anchor,after_lattice_anchor,actor) VALUES
 ('00000000-0000-0000-0000-000000000011',(1<<56)|(1<<40)|100,100,1,1,
 '00000000-0000-0000-0000-000000000001','00000000-0000-0000-0000-000000000002',
 'create',NULL,NULL,NULL,11,12,13,NULL,14,'alice'),
 ('00000000-0000-0000-0000-000000000012',(2<<56)|(2<<40)|200,200,2,2,
 '00000000-0000-0000-0000-000000000001','00000000-0000-0000-0000-000000000002',
 'update',21,22,23,24,25,26,27,28,'bob');
"#).unwrap();
    if version >= 2 { db.execute_batch("UPDATE _storagekit_audit SET reason='because' WHERE verb='update'").unwrap(); }
    if version >= 3 {
        db.execute_batch("UPDATE _storagekit_audit SET after_lattice_qid=31 WHERE verb='create';\
                          UPDATE _storagekit_audit SET before_lattice_qid=32, after_lattice_qid=33 WHERE verb='update';").unwrap();
    }
}

pub(crate) fn assert_event(actual: &AuditEvent, expected: &AuditEvent) {
    assert_eq!((actual.event_id, actual.estate_uuid, actual.row_id), (expected.event_id, expected.estate_uuid, expected.row_id));
    assert_eq!((actual.hlc.physical_time, actual.hlc.logical_count, actual.hlc.node_id),
               (expected.hlc.physical_time, expected.hlc.logical_count, expected.hlc.node_id));
    assert_eq!((&actual.verb, &actual.actor, &actual.reason), (&expected.verb, &expected.actor, &expected.reason));
    assert_eq!((actual.before_adjective, actual.before_operational, actual.before_provenance),
               (expected.before_adjective, expected.before_operational, expected.before_provenance));
    assert_eq!((actual.after_adjective, actual.after_operational, actual.after_provenance),
               (expected.after_adjective, expected.after_operational, expected.after_provenance));
    assert_eq!((actual.before_lattice_anchor, actual.after_lattice_anchor, actual.before_lattice_qid, actual.after_lattice_qid),
               (expected.before_lattice_anchor, expected.after_lattice_anchor, expected.before_lattice_qid, expected.after_lattice_qid));
}
