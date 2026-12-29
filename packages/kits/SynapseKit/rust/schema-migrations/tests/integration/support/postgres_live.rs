//! The live PostgreSQL migration tests' setup: VectorStore's schema v5
//! declaration and a v5 `vectors` row, a `PostgresStorage` over one URL, the
//! catalog query both ports compare, the `psql` runner, the database-URL
//! rewrite and `FreshDatabase`, the throwaway database each case opens (one
//! PostgreSQL database is one estate). The cases themselves are in
//! tests/integration/vector_store_postgres_live_migration_tests.rs. The pieces are
//! this module's children, re-exported here: `v5_fixture`, `catalog` and `database`.

mod v5_fixture;
mod catalog;
mod database;

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IndexDeclaration,
    PostgresStorage, SchemaDeclaration, TableDeclaration, TypedValue, ESTATE_SCHEMA_NAME,
};
use std::collections::BTreeMap;
use std::process::{Command, Stdio};
use synapsekit::VectorStore;
use uuid::Uuid;

pub(crate) use v5_fixture::*;
pub(crate) use catalog::*;
pub(crate) use database::*;
