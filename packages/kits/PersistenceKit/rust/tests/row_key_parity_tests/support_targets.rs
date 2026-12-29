//! The backends a check runs on: table shapes, write paths, targets and their per-storage names.

use crate::common::{self, ScratchDir, TestDatabase};
use crate::conformance::Factory;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use uuid::Uuid;

use super::support_factories::*;

/// Where the table comes from. `Declared` is named in the opened schema with
/// `primaryKey: []`. `Undeclared` is a dataset table created outside the schema,
/// which SQL backends expose to the row store.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Shape {
    Undeclared,
    Declared,
}

/// The backend a target runs on. InMemory refuses undeclared tables; the SQL
/// backends accept them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Kind {
    Sqlite,
    InMemory,
    Postgres,
}

/// Whether a write goes through the pooled row store, or through the row store of a
/// transaction that commits that one write. The observer delivers a transactional
/// change after COMMIT.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Path {
    Pooled,
    Transaction,
}

/// One backend under test: its label for failure messages, its kind, the write path
/// it uses, the factory that makes a fresh, unopened storage, and how many storages
/// `storage` has made.
pub(super) struct Target {
    pub(super) label: &'static str,
    pub(super) kind: Kind,
    pub(super) path: Path,
    factory: Factory,
    made: Cell<usize>,
}

impl Target {
    /// A target with its own count of storages made, starting at zero.
    pub(super) fn new(label: &'static str, kind: Kind, path: Path, factory: Factory) -> Target {
        Target { label, kind, path, factory, made: Cell::new(0) }
    }

    /// A fresh, unopened storage, and the names its declared tables and indices take.
    pub(super) fn storage(&self) -> (Box<dyn Storage>, Names) {
        let serial = self.made.get();
        self.made.set(serial + 1);
        ((self.factory)(), Names((self.kind == Kind::Postgres).then_some(serial)))
    }
}

/// The names one storage gives its declared tables and indices. Every storage of a
/// PostgreSQL target opens the target's one database, where `CREATE TABLE IF NOT
/// EXISTS` and `CREATE INDEX IF NOT EXISTS` would keep an earlier storage's table or
/// index of the same name, with its column types. There each name carries the
/// storage's serial number, so no storage meets another's tables. A SQLite or
/// InMemory storage has an estate of its own and keeps the bare names. Undeclared
/// tables need nothing here: each is named from a fresh dataset id.
pub(super) struct Names(Option<usize>);

impl Names {
    /// `base` as this storage names it.
    pub(super) fn of(&self, base: &str) -> String {
        match self.0 {
            Some(serial) => format!("{base}_{serial}"),
            None => base.to_string(),
        }
    }
}

/// The targets a base-named test runs on. SQLite and InMemory always. The PostgreSQL
/// pooled target exists only when PERSISTENCEKIT_PG_URL names a server.
///
/// The factories own their scratch directories and database guards, so the caller
/// drops the returned targets only after every storage they made is closed.
pub(super) fn targets(test: &str) -> Vec<Target> {
    let dirs: Rc<RefCell<Vec<ScratchDir>>> = Default::default();
    let mut targets = vec![
        Target::new("SQLite", Kind::Sqlite, Path::Pooled, sqlite_factory(dirs)),
        Target::new(
            "InMemory",
            Kind::InMemory,
            Path::Pooled,
            Box::new(|| Box::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Box<dyn Storage>),
        ),
    ];
    if let Some(base) = common::pg_base_url(test) {
        targets.push(Target::new(
            "PostgreSQL pooled",
            Kind::Postgres,
            Path::Pooled,
            postgres_factory(TestDatabase::create(&base)),
        ));
    }
    targets
}

/// The one target an `_in_transaction` test runs on: PostgreSQL's transaction write
/// path. Empty when PERSISTENCEKIT_PG_URL names no server, which skips the test;
/// `common::pg_base_url` panics instead when POSTGRES_TEST_REQUIRED is "1".
pub(super) fn transaction_targets(test: &str) -> Vec<Target> {
    match common::pg_base_url(test) {
        Some(base) => vec![Target::new(
            "PostgreSQL transaction",
            Kind::Postgres,
            Path::Transaction,
            postgres_factory(TestDatabase::create(&base)),
        )],
        None => Vec::new(),
    }
}
