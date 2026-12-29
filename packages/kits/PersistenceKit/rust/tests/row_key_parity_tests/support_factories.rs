//! The SQLite and PostgreSQL storage factories the targets use.

use crate::common::{ScratchDir, TestDatabase};
use crate::conformance::Factory;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, PostgresStorage, SqliteStorage, Storage,
};
use std::cell::RefCell;
use std::rc::Rc;
use uuid::Uuid;

/// A factory of fresh SQLite estates, each in its own scratch directory. The
/// directories live as long as the factory, so a storage never loses its file.
pub(super) fn sqlite_factory(dirs: Rc<RefCell<Vec<ScratchDir>>>) -> Factory {
    Box::new(move || {
        let scratch = ScratchDir::new("pk_row_key_parity");
        let path = scratch.path().join("estate.sqlite");
        dirs.borrow_mut().push(scratch);
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string_lossy().into_owned(),
                busy_timeout_secs: 5.0,
            },
        );
        Box::new(SqliteStorage::new(config).expect("open sqlite storage")) as Box<dyn Storage>
    })
}

/// A factory of PostgreSQL storages, all on `database`. On PostgreSQL one database
/// is one estate, so every storage reaches the tables earlier ones created; the
/// checks keep apart by the names `Target::storage` gives each storage. The
/// factory owns the database guard, so the database outlives every storage made.
pub(super) fn postgres_factory(database: TestDatabase) -> Factory {
    Box::new(move || {
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Postgresql {
                connection_string: database.url().to_string(),
                pool_size: 1,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        );
        Box::new(PostgresStorage::new(config).expect("connect postgres")) as Box<dyn Storage>
    })
}
