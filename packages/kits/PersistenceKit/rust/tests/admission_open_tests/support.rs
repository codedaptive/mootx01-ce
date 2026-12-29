use super::*;

pub(super) const KIT: &str = "admission";

pub(super) const KIT_VERSION: i32 = 3;

pub(super) const ITEMS: &str = "items";

pub(super) const PLAINTEXT_MAGIC: &[u8; 16] = b"SQLite format 3\0";

pub(super) const ROLLBACK_HEADER: [u8; 2] = [1, 1];

pub(super) const WAL_HEADER: [u8; 2] = [2, 2];

pub(super) const BUSY_TIMEOUT_SECS: f64 = 5.0;



pub(super) fn items_table() -> TableDeclaration {
    TableDeclaration::new(
        ITEMS,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
        vec!["id".to_string()],
    )
}

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, KIT_VERSION, vec![items_table()])
}

pub(super) fn schema_next() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, KIT_VERSION + 1, vec![items_table()]).with_migrations(vec![Migration {
        from_version: KIT_VERSION,
        to_version: KIT_VERSION + 1,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some(r#"CREATE TABLE "extra" ("id" TEXT)"#.to_string()),
            postgresql: None,
        }],
    }])
}

pub(super) fn other_kit() -> SchemaDeclaration {
    SchemaDeclaration::new("admission_other", 1, vec![])
}

pub(super) fn foreign_key_probe() -> SchemaDeclaration {
    SchemaDeclaration::new("admission_fk_probe", 1, vec![]).with_migrations(vec![Migration {
        from_version: 0,
        to_version: 1,
        operations: vec![SchemaOperation::Custom {
            sqlite: Some(
                r#"CREATE TABLE "fk_parent" ("id" INTEGER PRIMARY KEY);
                   CREATE TABLE "fk_child" ("id" INTEGER PRIMARY KEY,
                       "parent_id" INTEGER REFERENCES "fk_parent"("id"));
                   INSERT INTO "fk_child" ("id", "parent_id") VALUES (1, 99)"#
                    .to_string(),
            ),
            postgresql: None,
        }],
    }])
}

pub(super) fn backup_in(scratch: &ScratchDir) -> InstallKeyBackup {
    InstallKeyBackup::Directory(backup_dir(scratch))
}

pub(super) fn backup_dir(scratch: &ScratchDir) -> PathBuf {
    scratch.path().join("backup")
}

pub(super) fn estates_in(scratch: &ScratchDir) -> PathBuf {
    let dir = scratch.path().join("estates");
    std::fs::create_dir_all(&dir).expect("create estates dir");
    dir
}

pub(super) fn config(path: &Path, backup: &InstallKeyBackup, encryption: EstateEncryptionConfig) -> EstateConfiguration {
    let mut config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: BUSY_TIMEOUT_SECS,
        },
    )
    .with_install_key_backup(backup.clone());
    config.encryption_config = encryption;
    config
}

pub(super) fn configured_key() -> Vec<u8> {
    (0u8..32).map(|b| b.wrapping_mul(11).wrapping_add(5)).collect()
}

pub(super) fn key_pragma(key: &[u8]) -> String {
    let hex: String = key.iter().map(|b| format!("{b:02x}")).collect();
    format!("PRAGMA key = \"x'{hex}'\";")
}
