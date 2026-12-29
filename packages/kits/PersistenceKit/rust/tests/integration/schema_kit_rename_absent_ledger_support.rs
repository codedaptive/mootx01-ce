use crate::common::sqlite_at::sqlite_at;
use crate::common::{ScratchDir, TestDatabase};
use persistence_kit::{BackendConfiguration, EstateConfiguration, PostgresStorage, SqliteStorage, Storage};
use postgres::{Client, NoTls};
use uuid::Uuid;

const PG_TABLES: &str = "SELECT n.nspname || '.' || c.relname FROM pg_class c \
    JOIN pg_namespace n ON n.oid = c.relnamespace WHERE c.relkind IN ('r', 'p') \
    AND n.nspname NOT IN ('pg_catalog', 'information_schema') AND n.nspname !~ '^pg_' ORDER BY 1";

pub(crate) enum AbsentLedgerStore {
    Sqlite { storage: SqliteStorage, raw: rusqlite::Connection, _dir: ScratchDir },
    Postgres { storage: PostgresStorage, raw: Client, _db: TestDatabase },
}

impl AbsentLedgerStore {
    pub(crate) fn sqlite() -> Option<Self> {
        let dir = ScratchDir::new("pk-rename-absent-ledger");
        let path = dir.file("estate.sqlite");
        let storage = sqlite_at(&path);
        let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
            .expect("raw open")
            .expect("raw connection");
        raw.execute_batch("CREATE TABLE items (id INTEGER PRIMARY KEY); INSERT INTO items VALUES (1);")
            .expect("one user table");
        Some(Self::Sqlite { storage, raw, _dir: dir })
    }

    pub(crate) fn postgres() -> Option<Self> {
        let db = TestDatabase::from_env("rename_on_absent_ledger_returns_no_row")?;
        let mut raw = Client::connect(db.url(), NoTls).expect("raw connect");
        raw.batch_execute(
            "CREATE SCHEMA IF NOT EXISTS moot; CREATE TABLE moot.items (id integer); INSERT INTO moot.items VALUES (1);",
        )
        .expect("one user table");
        let storage = PostgresStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Postgresql {
                connection_string: db.url().to_string(),
                pool_size: 1,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        ))
        .expect("connect postgres");
        Some(Self::Postgres { storage, raw, _db: db })
    }

    pub(crate) fn storage(&self) -> &dyn Storage {
        match self {
            Self::Sqlite { storage, .. } => storage,
            Self::Postgres { storage, .. } => storage,
        }
    }

    pub(crate) fn tables(&mut self) -> Vec<String> {
        match self {
            Self::Sqlite { raw, .. } => sqlite_strings(raw, "SELECT type || ':' || name FROM sqlite_master ORDER BY name"),
            Self::Postgres { raw, .. } => pg_strings(raw, PG_TABLES),
        }
    }

    pub(crate) fn item_ids(&mut self) -> Vec<String> {
        match self {
            Self::Sqlite { raw, .. } => sqlite_strings(raw, "SELECT CAST(id AS TEXT) FROM items"),
            Self::Postgres { raw, .. } => pg_strings(raw, "SELECT id::text FROM moot.items"),
        }
    }
}

fn sqlite_strings(raw: &rusqlite::Connection, sql: &str) -> Vec<String> {
    let mut statement = raw.prepare(sql).expect("raw prepare");
    statement
        .query_map([], |row| row.get::<_, String>(0))
        .expect("raw query")
        .collect::<Result<_, _>>()
        .expect("raw rows")
}

fn pg_strings(raw: &mut Client, sql: &str) -> Vec<String> {
    raw.query(sql, &[]).expect("raw query").iter().map(|row| row.get::<_, String>(0)).collect()
}
