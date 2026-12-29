//! `CommunityTransferEstate`: what the transfer endpoints read from and write
//! to the served estate.
//!
//! No test file of its own: a trait with no behaviour. The coordinator's tests
//! drive it through `FakeTransferEstate` (test_support/community/transfer/);
//! `GlkTransferEstate` is the
//! production form and needs a real estate.

use std::collections::HashSet;
use std::path::Path;

use locus_kit::provenance::Sensitivity;
use uuid::Uuid;
use vault_kit::VaultExportScope;

use super::export_failure::ExportFailure;

/// The reads and the import fail with the estate's own text; the export fails
/// with an `ExportFailure`: `TargetExists` for an entry of any kind at the
/// target, a symbolic link included (answered `destination-exists`), else
/// `Estate`. The
/// coordinator answers each other error with `unexpected-failure` (or, for
/// the scope count, no scopes).
pub trait CommunityTransferEstate: Send + Sync {
    /// The lineages a plan's fingerprint covers, as Swift's
    /// `occupiedLineageSet`: currently believed (trustworthy or requiring
    /// confirmation, with `SensitivityAtMost(Secret)`, which admits every
    /// tier), used to believe, and erased. The recalls run at `now_ms`
    /// (epoch milliseconds).
    fn occupied_lineage_ids(&self, now_ms: i64) -> Result<HashSet<Uuid>, String>;

    /// The sensitivity of each drawer `scope` recalls, one per drawer, with
    /// `SensitivityAtMost(Secret)` added to the scope's filters. That filter
    /// admits every tier; VaultKit's export partition is what excludes secret.
    /// The recall runs at `now_ms` (epoch milliseconds).
    fn scope_sensitivities(&self, scope: VaultExportScope, now_ms: i64) -> Result<Vec<Sensitivity>, String>;

    /// Imports the MOOT JSON seed file at `path`: (drawers written, drawers
    /// already present).
    fn import_seed(&self, path: &Path, now_ms: i64) -> Result<(usize, usize), String>;

    /// Exports `scope` as MOOT JSON to `file`: (notes exported, excluded as
    /// secret, excluded as private). An entry of any kind already at `file`, a
    /// symbolic link included, is `ExportFailure::TargetExists` and stays as
    /// it was.
    fn export(&self, file: &Path, scope: VaultExportScope, now_ms: i64)
        -> Result<(usize, usize, usize), ExportFailure>;
}
