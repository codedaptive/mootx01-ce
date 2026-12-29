//! Shared helpers for the integration tests: the scratch directory guard
//! (`ScratchDir`, `Scratched`) the SQLite tests keep their files in, the
//! `uncached_sqlite_storage!` macro, and `in_list`.
//!
//! The live PostgreSQL helpers live in `persistence_kit::pg_test_support`
//! (R-259 item 4, S-168), and common re-exports them so the suites name them
//! as `common::...`: the required switch (`pg_base_url`,
//! `required_switch_decision`, `RequiredSwitchDecision`, `PG_URL_ENV`) and the
//! fresh-database guard `TestDatabase`, which gives each live test a database
//! of its own and drops it afterwards. A non-empty `PERSISTENCEKIT_PG_URL`
//! runs the test; without one, `POSTGRES_TEST_REQUIRED` set to exactly "1"
//! fails it (`make pg-up` writes that flag into the env it exports). Any other
//! flag value prints a skip line and the test returns without asserting; cargo
//! counts that return as passed.

#![allow(dead_code)] // shared suites and feature selections use subsets of these helpers

pub mod add_ghost_column;
pub mod fixture_sql;
pub mod in_list;
pub mod items_schema;
pub mod pairs;
pub mod postgres_storage;
pub mod raw_sqlite;
pub mod rows;
pub mod sqlite_at;
pub mod sqlite_estate;

// Each suite, and the lib unit test that includes this file by path, uses a
// different subset of these re-exports.
#[allow(unused_imports)]
pub use persistence_kit::pg_test_support::{
    pg_base_url, required_switch_decision, RequiredSwitchDecision, TestDatabase, PG_URL_ENV,
};

/// A uniquely named scratch directory under the system temp directory,
/// removed with everything in it (the database, its `-wal`/`-shm` sidecars,
/// any key or shard files) when dropped. `Drop` runs when a test passes and
/// when it panics, so a failing test leaves nothing behind either.
pub struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
    /// Create `<temp>/<tag>-<32 hex>`.
    pub fn new(tag: &str) -> ScratchDir {
        let dir = std::env::temp_dir().join(format!("{tag}-{}", uuid::Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create scratch dir {dir:?}: {e}"));
        ScratchDir(dir)
    }

    /// The directory.
    pub fn path(&self) -> &std::path::Path {
        &self.0
    }

    /// The path of `name` inside the directory, as a string.
    pub fn file(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A value that owns the scratch directory its files live in. It derefs to
/// the value, and drops the value (closing its connections) before removing
/// the directory.
pub struct Scratched<T> {
    value: T,
    _dir: ScratchDir,
}

impl<T> Scratched<T> {
    /// Tie `value` to `dir`.
    pub fn new(value: T, dir: ScratchDir) -> Scratched<T> {
        Scratched { value, _dir: dir }
    }

    /// The scratch directory, for a test that opens the value's files itself.
    pub fn scratch(&self) -> &ScratchDir {
        &self._dir
    }
}

impl<T> std::ops::Deref for Scratched<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> std::ops::DerefMut for Scratched<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}

/// Construct an uncached SQLite estate whose reads use registered declarations.
/// This macro resolves the public crate at the integration-test call site:
/// this helper file is also included inside the library's unit-test modules,
/// where the external `persistence_kit` crate is a separate build from `crate`, so its types differ.
// The lib unit test includes this helper but only the integration suites use the macro.
#[allow(unused_macros)]
macro_rules! uncached_sqlite_storage {
    () => {{
        let scratch = $crate::common::ScratchDir::new("pk_uncached");
        let mut config = persistence_kit::EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            persistence_kit::BackendConfiguration::Sqlite {
                path: scratch.file("estate.sqlite"),
                busy_timeout_secs: 5.0,
            },
        );
        config.cache_config = persistence_kit::EstateCacheConfig::disabled();
        let storage = persistence_kit::SqliteStorage::new(config).expect("uncached sqlite storage");
        $crate::common::Scratched::new(storage, scratch)
    }};
}
// The lib unit test includes this helper but only the integration suites import the macro.
#[allow(unused_imports)]
pub(crate) use uncached_sqlite_storage;

/// A scratched path passes wherever a path is taken (`fs::metadata(&path)`,
/// `Connection::open(&path)`).
impl<T: AsRef<std::path::Path>> AsRef<std::path::Path> for Scratched<T> {
    fn as_ref(&self) -> &std::path::Path {
        self.value.as_ref()
    }
}
