// codechi:test zit

use super::*;

#[test]
fn every_sqlite_open_turns_double_quoted_strings_off() {
    let dir = ScratchDir::new("pk_dqs_open");

    let mut failures: Vec<String> = Vec::new();

    let plain_path = dir.file("plain.sqlite");
    let plain = SqliteStorage::new(sqlite_config(&plain_path)).expect("open plain storage");
    plain.open(&items_schema("pk-dqs-plain")).expect("open plain schema");
    drop_probe_column(&plain_path, None);
    failures.extend(probe_failure("plain storage", &plain));

    let key = [0x5au8; 32];
    let keyed_path = dir.file("keyed.sqlite");
    let mut keyed_config = sqlite_config(&keyed_path);
    keyed_config.encryption_config = EstateEncryptionConfig::full_database_with_key(key.to_vec());
    let keyed = SqliteStorage::new(keyed_config).expect("open keyed storage");
    keyed.open(&items_schema("pk-dqs-keyed")).expect("open keyed schema");
    drop_probe_column(&keyed_path, Some(&key));
    failures.extend(probe_failure("keyed storage", &keyed));

    let ddl_probe = format!(r#"CREATE TABLE "dqs_ddl_probe" ("x" TEXT CHECK ("x" = "{PROBE}"))"#);
    let ddl_schema = SchemaDeclaration::new("pk-dqs-ddl-probe", 1, vec![])
        .with_migrations(vec![Migration {
            from_version: 0,
            to_version: 1,
            operations: vec![SchemaOperation::Custom { sqlite: Some(ddl_probe.clone()), postgresql: None }],
        }]);
    for (label, storage) in [("plain storage", &plain), ("keyed storage", &keyed)] {
        storage.open(&SchemaDeclaration::new("pk-dqs-ddl-probe", 0, vec![])).expect("the probe kit records version 0");
        match crate::admitted::sqlite(storage, &ddl_schema) {
            Err(StorageError::MigrationFailed { reason, .. }) if reason.contains("no such column") => {}
            other => failures.push(format!("{label} DDL: an unresolved CHECK name must fail: {other:?}")),
        }
    }

    let shard = SqliteShard::create(&dir.file("estate.shard.sqlite"), plain.configuration())
        .expect("create shard");
    shard
        .exec(r#"CREATE TABLE "items" ("id" TEXT PRIMARY KEY NOT NULL, "a" TEXT)"#)
        .expect("shard table");
    if shard.exec(&format!(r#"INSERT INTO "items" ("id") VALUES ("{PROBE}")"#)).is_ok() {
        failures.push("shard INSERT: a double-quoted value was read as a string literal (DQS is on)".to_owned());
    }
    if shard.exec(&ddl_probe).is_ok() {
        failures.push("shard DDL: an unresolved CHECK name was read as a string literal (DQS_DDL is on)".to_owned());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
