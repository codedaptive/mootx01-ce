//! `EstateCall`: one call `FakeTransferEstate` received.

use std::path::PathBuf;

use vault_kit::VaultExportScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EstateCall {
    Occupied,
    Scope(VaultExportScope),
    Import(PathBuf, i64),
    Export(PathBuf, VaultExportScope, i64),
}
