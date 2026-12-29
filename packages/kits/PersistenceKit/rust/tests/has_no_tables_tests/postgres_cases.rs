// codechi:test zit
//! The PostgreSQL cases, in their `postgres` module. Over 300 lines: the one `mod postgres` is kept whole, so its test paths change only by this folder segment.

use super::*;

// ─────────────────────────────────────────────────────────────────
// PostgreSQL. Mirrors HasNoTablesPostgreSQLTests. Live only when PERSISTENCEKIT_PG_URL
// names a scratch server. Without it each test returns at once and passes, as the other
// PostgreSQL suites do, or fails when POSTGRES_TEST_REQUIRED is "1" (`common::pg_base_url`).
// ─────────────────────────────────────────────────────────────────

mod postgres {
    use super::*;

    /// The count of ordinary, partitioned and foreign tables outside the system and
    /// temporary namespaces. A fixture check, not the code under test.
    const USER_TABLE_COUNT_SQL: &str = "SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE c.relkind IN ('r', 'p', 'f') AND n.nspname NOT IN ('pg_catalog', 'information_schema') \
         AND n.nspname !~ '^pg_(toast|temp)'";

    /// The count of every relation outside the system and temporary namespaces, of any kind.
    const USER_RELATION_COUNT_SQL: &str = "SELECT count(*) FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
         WHERE n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_(toast|temp)'";

    /// One relation the case creates in turn: the schema it lives in, the relkind the catalog
    /// must report for it, and the statements that create and drop it. Its name is always
    /// `pk_probe`.
    struct RelationShape {
        label: &'static str,
        schema: &'static str,
        kind: &'static str,
        create: &'static str,
        drop: &'static str,
    }

    /// The single count `sql` returns.
    fn count(url: &str, sql: &str) -> i64 {
        let mut client = pg_client(url);
        let row = client.query_one(sql, &[]).expect("count read");
        row.get(0)
    }

    /// The relkinds of the `pk_probe` relations in `schema`.
    fn relkinds(client: &mut ::postgres::Client, schema: &str) -> Vec<String> {
        let sql = format!(
            "SELECT c.relkind::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace \
             WHERE n.nspname = '{schema}' AND c.relname = 'pk_probe'"
        );
        let rows = client.query(sql.as_str(), &[]).expect("relkind read");
        let kinds: Vec<String> = rows.iter().map(|row| row.get(0)).collect();
        kinds
    }

    /// A fresh database holds no user table. The call goes through the `Storage`
    /// existential, as a consumer's does.
    #[test]
    fn fresh_storage_has_no_tables() {
        let Some(db) = TestDatabase::from_env("fresh_storage_has_no_tables") else { return };
        assert_eq!(count(&db, USER_TABLE_COUNT_SQL), 0, "the database must start with no user table");
        let storage = storage_at(&db);
        assert_eq!(storage.has_no_tables(), Ok(true));
        storage.close().expect("close");
    }

    /// An open whose schema declares no table still writes the ledger table in the estate
    /// schema, which is a table of the database, so the store has tables.
    // slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
    #[test]
    fn ledger_only_storage_has_tables() {
        let Some(db) = TestDatabase::from_env("ledger_only_storage_has_tables") else { return };
        let storage = storage_at(&db);
        storage.open(&schema(1, vec![])).expect("a kit with no tables opens");
        assert_ne!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "the open must have written the ledger for the check to mean anything"
        );
        assert_eq!(storage.has_no_tables(), Ok(false));
        storage.close().expect("close");
    }

    #[test]
    fn ordinary_table_presence_is_independent_of_rows() {
        let Some(db) = TestDatabase::from_env("ordinary_table_presence_is_independent_of_rows") else {
            return;
        };
        pg_exec(&db, "CREATE SCHEMA IF NOT EXISTS moot; CREATE TABLE moot.pk_probe_empty (id integer)");
        let storage = storage_at(&db);
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "no ledger may be present for this to isolate the table"
        );
        assert_eq!(storage.has_no_tables(), Ok(false), "a table with no rows counts");
        storage.close().expect("close");
    }

    #[test]
    fn foreign_table_without_ledger_has_tables() {
        let Some(db) = TestDatabase::from_env("foreign_table_without_ledger_has_tables") else {
            return;
        };
        pg_exec(&db, "CREATE SCHEMA IF NOT EXISTS moot; CREATE TABLE moot.pk_probe_legacy (id integer)");
        pg_exec(&db, "INSERT INTO moot.pk_probe_legacy VALUES (1)");
        let storage = storage_at(&db);
        assert_eq!(storage.schema_ledger_version_for(KIT), Ok(SchemaLedgerVersion::Absent));
        assert_eq!(storage.has_no_tables(), Ok(false));
        storage.close().expect("close");
    }

    /// A dataset table counts while it exists and stops counting when it is dropped. The
    /// store is never opened, so the dataset table is the only table there is.
    #[test]
    fn dataset_presence_tracks_create_and_drop() {
        let Some(db) = TestDatabase::from_env("dataset_presence_tracks_create_and_drop") else {
            return;
        };
        let storage = storage_at(&db);
        let id = Uuid::new_v4();
        assert_eq!(storage.has_no_tables(), Ok(true));
        let datasets = storage.dataset_store().expect("the PostgreSQL dataset store");
        datasets.create_dataset(id, &dataset_schema("v"), &[]).expect("create the dataset");
        assert_eq!(storage.has_no_tables(), Ok(false), "a dataset table counts");
        datasets.drop_dataset(id).expect("drop the dataset");
        assert_eq!(storage.has_no_tables(), Ok(true), "a dropped dataset table is gone");
        storage.close().expect("close");
    }

    /// A dataset whose column name is invalid is refused before the connection is touched,
    /// so the database holds no table afterwards.
    #[test]
    fn rejected_dataset_creation_does_not_materialize() {
        let Some(db) = TestDatabase::from_env("rejected_dataset_creation_does_not_materialize") else {
            return;
        };
        let storage = storage_at(&db);
        let datasets = storage.dataset_store().expect("the PostgreSQL dataset store");
        assert_eq!(
            datasets.create_dataset(Uuid::new_v4(), &dataset_schema("bad name"), &[]),
            Err(StorageError::InvalidIdentifier { name: "bad name".to_string() })
        );
        assert_eq!(storage.has_no_tables(), Ok(true), "a refused dataset creates no table");
        storage.close().expect("close");
    }

    /// An open refused by identifier validation writes nothing: no table and no ledger.
    // slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
    #[test]
    fn rejected_open_does_not_materialize() {
        let Some(db) = TestDatabase::from_env("rejected_open_does_not_materialize") else { return };
        let storage = storage_at(&db);
        let refused = storage.open(&schema(1, vec![table("a.b")])).err();
        assert!(
            matches!(refused, Some(StorageError::InvalidIdentifier { .. })),
            "an invalid table name refuses the open: {refused:?}"
        );
        assert_eq!(storage.has_no_tables(), Ok(true), "a refused open materializes nothing");
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Absent),
            "a refused open writes no ledger"
        );
        storage.close().expect("close");
    }

    #[test]
    fn postgres_only_estate_table_kinds_count() {
        let Some(db) = TestDatabase::from_env("postgres_only_estate_table_kinds_count") else {
            return;
        };
        let mut client = pg_client(&db);
        for statement in [
            "CREATE SCHEMA IF NOT EXISTS moot_archive",
            "CREATE SCHEMA IF NOT EXISTS historical",
            "CREATE SCHEMA IF NOT EXISTS pk_legacy",
            "CREATE SCHEMA IF NOT EXISTS analytics",
            "CREATE SCHEMA IF NOT EXISTS moot",
            "CREATE FOREIGN DATA WRAPPER pk_probe_fdw",
            "CREATE SERVER pk_probe_server FOREIGN DATA WRAPPER pk_probe_fdw",
        ] {
            client.batch_execute(statement).expect("raw PostgreSQL DDL");
        }
        let storage = storage_at(&db);
        let shapes = [
            RelationShape {
                label: "public ordinary table",
                schema: "public",
                kind: "r",
                create: "CREATE TABLE public.pk_probe (id integer)",
                drop: "DROP TABLE public.pk_probe",
            },
            RelationShape {
                label: "moot_archive ordinary table",
                schema: "moot_archive",
                kind: "r",
                create: "CREATE TABLE moot_archive.pk_probe (id integer)",
                drop: "DROP TABLE moot_archive.pk_probe",
            },
            RelationShape {
                label: "historical ordinary table",
                schema: "historical",
                kind: "r",
                create: "CREATE TABLE historical.pk_probe (id integer)",
                drop: "DROP TABLE historical.pk_probe",
            },
            RelationShape {
                label: "pk_* schema ordinary table",
                schema: "pk_legacy",
                kind: "r",
                create: "CREATE TABLE pk_legacy.pk_probe (id integer)",
                drop: "DROP TABLE pk_legacy.pk_probe",
            },
            RelationShape {
                label: "unrelated user schema ordinary table",
                schema: "analytics",
                kind: "r",
                create: "CREATE TABLE analytics.pk_probe (id integer)",
                drop: "DROP TABLE analytics.pk_probe",
            },
            RelationShape {
                label: "estate schema stray table",
                schema: "moot",
                kind: "r",
                create: "CREATE TABLE moot.pk_probe (id integer)",
                drop: "DROP TABLE moot.pk_probe",
            },
            RelationShape {
                label: "partitioned table",
                schema: "moot",
                kind: "p",
                create: "CREATE TABLE moot.pk_probe (id integer) PARTITION BY RANGE (id)",
                drop: "DROP TABLE moot.pk_probe",
            },
            RelationShape {
                label: "foreign table",
                schema: "moot",
                kind: "f",
                create: "CREATE FOREIGN TABLE moot.pk_probe (id integer) SERVER pk_probe_server",
                drop: "DROP FOREIGN TABLE moot.pk_probe",
            },
        ];
        for shape in shapes {
            client.batch_execute(shape.create).expect("raw PostgreSQL DDL");
            assert_eq!(
                relkinds(&mut client, shape.schema),
                vec![shape.kind.to_string()],
                "{}: the relation must exist for the check to mean anything",
                shape.label
            );
            assert_eq!(storage.has_no_tables(), Ok(shape.schema != "moot"), "{}", shape.label);
            client.batch_execute(shape.drop).expect("raw PostgreSQL DDL");
            assert_eq!(
                storage.has_no_tables(),
                Ok(true),
                "{} dropped: the database is empty again",
                shape.label
            );
        }
        storage.close().expect("close");
    }

    /// Views, a materialized view, an index on that materialized view, a sequence and a
    /// temporary table of another session do not count. The fixtures accumulate, with the
    /// fact checked after each addition.
    // slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
    #[test]
    fn postgres_excluded_relations_do_not_count() {
        let Some(db) = TestDatabase::from_env("postgres_excluded_relations_do_not_count") else {
            return;
        };
        let storage = storage_at(&db);
        assert_eq!(storage.has_no_tables(), Ok(true));
        let mut client = pg_client(&db);
        client.batch_execute("CREATE VIEW public.pk_probe_view AS SELECT 1 AS x").expect("raw PostgreSQL DDL");
        assert_eq!(storage.has_no_tables(), Ok(true), "a view is not a table");
        client.batch_execute("CREATE MATERIALIZED VIEW public.pk_probe_matview AS SELECT 1 AS x").expect("raw PostgreSQL DDL");
        assert_eq!(storage.has_no_tables(), Ok(true), "a materialized view is not a table");
        client.batch_execute("CREATE INDEX pk_probe_matview_x ON public.pk_probe_matview (x)").expect("raw PostgreSQL DDL");
        assert_eq!(storage.has_no_tables(), Ok(true), "an index on a materialized view is not a table");
        client.batch_execute("CREATE SEQUENCE public.pk_probe_seq").expect("raw PostgreSQL DDL");
        assert_eq!(storage.has_no_tables(), Ok(true), "a sequence is not a table");
        assert_eq!(
            client.query_one(
                "SELECT count(*) FROM pg_class WHERE relnamespace = 'public'::regnamespace \
                 AND relname LIKE 'pk_probe%' AND relkind IN ('v', 'm', 'i', 'S')",
                &[],
            ).expect("count read").get::<_, i64>(0),
            4,
            "the view, materialized view, index and sequence must exist for the check to mean anything"
        );

        let mut other = client;
        other
            .batch_execute("CREATE TEMP TABLE pk_probe_temp (id integer)")
            .expect("another session's temp table");
        assert_eq!(
            storage.has_no_tables(),
            Ok(true),
            "a temporary table of another session is not counted"
        );
        drop(other);
        storage.close().expect("close");
    }

    /// A closed pool throws `BackendUnavailable`, never an empty database. This
    /// exercises connection failure, not a failed catalog statement; no statement
    /// fault seam is exposed.
    #[test]
    fn catalog_failure_propagates() {
        let Some(db) = TestDatabase::from_env("catalog_failure_propagates") else { return };
        let storage = storage_at(&db);
        storage.open(&schema(1, vec![])).expect("kit opens");
        storage.close().expect("close");
        let closed = storage.has_no_tables();
        assert!(
            matches!(closed, Err(StorageError::BackendUnavailable { .. })),
            "a closed pool must not answer a fact: {closed:?}"
        );
    }

    /// The fact writes no relation. A second call gives the same answer, and the database
    /// keeps exactly the relations it had.
    // slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
    #[test]
    fn fact_does_not_write() {
        let Some(db) = TestDatabase::from_env("fact_does_not_write") else { return };
        let storage = storage_at(&db);
        let before = count(&db, USER_RELATION_COUNT_SQL);
        assert_eq!(storage.has_no_tables(), Ok(true));
        assert_eq!(storage.has_no_tables(), Ok(true), "a second call must give the same answer");
        assert_eq!(count(&db, USER_RELATION_COUNT_SQL), before, "the fact creates no relation");
        storage.close().expect("close");
    }
}
