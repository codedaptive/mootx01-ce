//! Shared setup for the dataset store suite: the live gate, the storage, columns and rows.

use crate::common;
use common::TestDatabase;
use std::collections::BTreeMap;
use uuid::Uuid;
use persistence_kit::{BackendConfiguration, ColumnDeclaration, EstateConfiguration, PostgresStorage, TypedValue};

// ---------------------------------------------------------------------------
// Live gate
// ---------------------------------------------------------------------------

/// A fresh database on the scratch server for `test`, dereferencing to its
/// URL. `None` after `common::pg_base_url` printed the skip line naming
/// `test`; panics when the URL is missing and POSTGRES_TEST_REQUIRED is "1".
pub(super) fn pg_test_url(test: &str) -> Option<TestDatabase> {
    TestDatabase::from_env(test)
}

pub(super) fn make_storage(cs: &str) -> PostgresStorage {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: cs.to_string(),
            pool_size: 2,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    PostgresStorage::new(config).expect("connect postgres")
}

/// Build a nullable TEXT column declaration.
pub(super) fn text_col(name: &str) -> ColumnDeclaration {
    ColumnDeclaration::text(name).nullable()
}

/// Build a nullable INT (BIGINT) column declaration.
pub(super) fn int_col(name: &str) -> ColumnDeclaration {
    ColumnDeclaration::int(name).nullable()
}

/// Build a nullable FLOAT (DOUBLE PRECISION) column declaration.
pub(super) fn float_col(name: &str) -> ColumnDeclaration {
    ColumnDeclaration::float(name).nullable()
}

/// Row builder: map column name → TypedValue.
pub(super) fn row(pairs: &[(&str, TypedValue)]) -> BTreeMap<String, TypedValue> {
    pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}
