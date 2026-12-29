use crate::inmemory::InMemoryStorage;
use crate::postgres::PostgresStorage;
use crate::sqlite::SqliteStorage;

#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum SchemaLadderBackend<'a> {
    Sqlite(&'a SqliteStorage),
    Postgres(&'a PostgresStorage),
    InMemory(&'a InMemoryStorage),
}
