extern crate sqlcipher;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{EstateBackend, EstateCatalog, EstateRecord};
use mootx01_cli::commands::adopt_reused_estate::adopt_reused_estate;
use mootx01_cli::commands::install::TrashPath;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage};
use uuid::Uuid;

fn trash_recorder() -> (TrashPath, Arc<Mutex<Vec<PathBuf>>>) {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&paths);
    let trash: TrashPath = Box::new(move |path| {
        recorded.lock().unwrap().push(path.to_path_buf());
        Ok(())
    });
    (trash, paths)
}

struct Scratch {
    root: tempfile::TempDir,
    catalog: EstateCatalog,
    record: EstateRecord,
}

impl Scratch {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        EstateCatalog::set_configuration_directory_override(Some(root.path().to_path_buf()));
        let mut catalog = EstateCatalog::create().unwrap();
        catalog.register("reused", &root.path().join("reused"), EstateBackend::Sqlite).unwrap();
        let record = catalog.record_named("reused").unwrap().clone();
        std::fs::create_dir_all(&record.directory).unwrap();
        Self { root, catalog, record }
    }

    fn manager_history(&self) -> PathBuf {
        let path = self.root.path().join("moot-mgr/history.sqlite");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, b"manager history").unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        EstateCatalog::set_configuration_directory_override(None);
    }
}

fn long_names(qids: bool) -> String {
    let extra = if qids {
        "before_lattice_qid INTEGER, after_lattice_qid INTEGER NOT NULL DEFAULT 0, actor TEXT NOT NULL, reason TEXT,"
    } else {
        "actor TEXT NOT NULL,"
    };
    let mut sql = format!(r#"
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL, "hlc" INTEGER NOT NULL,
  "physical_time" INTEGER NOT NULL, "logical_count" INTEGER NOT NULL, "node_id" INTEGER NOT NULL,
  "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL, "verb" TEXT NOT NULL,
  "before_adjective" INTEGER, "before_operational" INTEGER, "before_provenance" INTEGER,
  "after_adjective" INTEGER NOT NULL, "after_operational" INTEGER NOT NULL,
  "after_provenance" INTEGER NOT NULL, "before_lattice_anchor" INTEGER,
  "after_lattice_anchor" INTEGER NOT NULL, {extra} PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_hlc" ON "_storagekit_audit" ("row_id", "hlc");
INSERT INTO _storagekit_audit (event_id,hlc,physical_time,logical_count,node_id,estate_uuid,row_id,verb,
 before_adjective,before_operational,before_provenance,after_adjective,after_operational,after_provenance,
 before_lattice_anchor,after_lattice_anchor,actor) VALUES
 ('00000000-0000-0000-0000-000000000011',(1<<56)|(1<<40)|100,100,1,1,
 '00000000-0000-0000-0000-000000000001','00000000-0000-0000-0000-000000000002',
 'create',NULL,NULL,NULL,11,12,13,NULL,14,'alice'),
 ('00000000-0000-0000-0000-000000000012',(2<<56)|(2<<40)|200,200,2,2,
 '00000000-0000-0000-0000-000000000001','00000000-0000-0000-0000-000000000002',
 'update',21,22,23,24,25,26,27,28,'bob');
"#);
    if qids {
        sql.push_str("UPDATE _storagekit_audit SET after_lattice_qid=31 WHERE verb='create';\
            UPDATE _storagekit_audit SET before_lattice_qid=32, after_lattice_qid=33, reason='because' WHERE verb='update';");
    }
    sql
}

const SHORT_NAMES: &str = r#"
CREATE TABLE "_storagekit_audit" (
  "event_id" TEXT NOT NULL, "hlc" INTEGER NOT NULL,
  "physical_time" INTEGER NOT NULL, "logical_count" INTEGER NOT NULL, "node_id" INTEGER NOT NULL,
  "estate_uuid" TEXT NOT NULL, "row_id" TEXT NOT NULL, "verb" TEXT NOT NULL,
  "before_adj" INTEGER, "before_op" INTEGER, "before_pv" INTEGER,
  "after_adj" INTEGER NOT NULL, "after_op" INTEGER NOT NULL, "after_pv" INTEGER NOT NULL,
  "before_udc" INTEGER, "after_udc" INTEGER NOT NULL,
  "before_qid" INTEGER, "after_qid" INTEGER NOT NULL DEFAULT 0,
  "actor" TEXT NOT NULL, "reason" TEXT, PRIMARY KEY ("event_id", "hlc")
);
CREATE INDEX "_storagekit_audit_row_chrono" ON "_storagekit_audit" ("row_id", "physical_time", "logical_count", "node_id");
INSERT INTO _storagekit_audit (event_id,hlc,physical_time,logical_count,node_id,estate_uuid,row_id,verb,
 before_adj,before_op,before_pv,after_adj,after_op,after_pv,before_udc,after_udc,before_qid,after_qid,actor,reason) VALUES
 ('00000000-0000-0000-0000-000000000011',(1<<56)|(1<<40)|100,100,1,1,
 '00000000-0000-0000-0000-000000000001','00000000-0000-0000-0000-000000000002',
 'create',NULL,NULL,NULL,11,12,13,NULL,14,NULL,31,'alice',NULL),
 ('00000000-0000-0000-0000-000000000012',(2<<56)|(2<<40)|200,200,2,2,
 '00000000-0000-0000-0000-000000000001','00000000-0000-0000-0000-000000000002',
 'update',21,22,23,24,25,26,27,28,32,33,'bob','because');
"#;

#[test]
fn reuse_of_a_historical_layout_is_refused_until_upgrade() {
    for (case, sql) in [
        ("long names without qids", long_names(false)),
        ("1eac1ab6d464 long names with qids", long_names(true)),
        ("ff6fad83c9 short names", SHORT_NAMES.to_owned()),
    ] {
        let mut s = Scratch::new();
        let path = s.record.database_path();
        persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap()
            .execute_batch(&format!("PRAGMA journal_mode=WAL;{sql}")).unwrap();
        let history = s.manager_history();
        let before = std::fs::read(&path).unwrap();
        let (trash, paths) = trash_recorder();
        assert_eq!(
            adopt_reused_estate(&mut s.catalog, &s.record, s.root.path(), &trash),
            Err(format!("cannot upgrade reused estate {}: storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade", path.display())),
            "{case}"
        );
        assert!(paths.lock().unwrap().is_empty(), "{case}");
        assert_eq!(std::fs::read(&path).expect(case), before, "{case}");
        assert_eq!(std::fs::read(history).expect(case), b"manager history", "{case}");
        assert_eq!(s.catalog.active().name, "default", "{case}");
        assert_eq!(EstateCatalog::load().expect(case).active().name, "default", "{case}");
    }
}

#[test]
fn reuse_of_a_current_layout_store_activates_it() {
    let mut s = Scratch::new();
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: s.record.database_path().to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    )).unwrap();
    storage.open(&SchemaDeclaration::new("adoption-test", 1, vec![])).unwrap();
    storage.close().unwrap();
    drop(storage);
    s.manager_history();
    let (trash, paths) = trash_recorder();
    assert_eq!(adopt_reused_estate(&mut s.catalog, &s.record, s.root.path(), &trash), Ok(()));
    assert_eq!(s.catalog.active(), &s.record);
    assert_eq!(EstateCatalog::load().unwrap().active(), &s.record);
    assert_eq!(*paths.lock().unwrap(), vec![s.root.path().join("moot-mgr")]);
}

#[test]
fn zero_length_estate_with_pre_encryption_aside_preserves_everything() {
    let mut s = Scratch::new();
    let path = s.record.database_path();
    let aside = path.with_file_name("estate.sqlite.pre-encryption");
    std::fs::write(&path, b"").unwrap();
    std::fs::write(&aside, b"the estate before encryption").unwrap();
    let history = s.manager_history();
    let (trash, paths) = trash_recorder();
    let error = adopt_reused_estate(&mut s.catalog, &s.record, s.root.path(), &trash).unwrap_err();
    assert!(paths.lock().unwrap().is_empty());
    let guard = persistence_kit::estate_migration::MigrationError::PreEncryptionOrphan {
        recovery: aside.display().to_string(),
    }.to_string();
    assert_eq!(error, format!("cannot inspect reused estate {}: {guard}", path.display()));
    assert_eq!(std::fs::read(&aside).unwrap(), b"the estate before encryption");
    assert_eq!(std::fs::metadata(path).unwrap().len(), 0);
    assert_eq!(s.catalog.active().name, "default");
    assert_eq!(EstateCatalog::load().unwrap().active().name, "default");
    assert_eq!(std::fs::read(history).unwrap(), b"manager history");
}
