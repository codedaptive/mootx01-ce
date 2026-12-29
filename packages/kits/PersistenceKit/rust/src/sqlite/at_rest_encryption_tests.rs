//! Unit tests: at-rest encryption on the SQLite backend.

use super::*;
use crate::{
    AesGcmAeadProvider, BackendConfiguration, ColumnDeclaration,
    EstateConfiguration, EstateEncryptionConfig, SchemaDeclaration, Storage,
    StoragePredicate, TableDeclaration, TypedValue,
};
use uuid::Uuid;

mod envelope_format;
mod full_database;
mod hex_support;
mod row_encryption;
mod support;

use hex_support::*;
use support::*;
