//! `ExportReport`: the counts an export run returns.

use crate::vault_export_scope::VaultExportScope;

/// Counts returned by an export run, including the per-tier exclusion counts
/// the bulk-channel privacy-tier rules produced. Drawer exclusions are reported,
/// never silent (zero-loss reporting symmetry with C-13).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportReport {
    /// Notes written to the vault.
    pub notes_exported: usize,

    /// Secret-tier drawers the scope filters admitted but the bulk channel
    /// excluded. Secret never rides bulk export, under any scope.
    pub excluded_secret_tier: usize,

    /// Private-tier (`Restricted`) drawers excluded because the scope did
    /// not carry the explicit private-tier opt-in
    /// (`VaultExportScope::includes_private_tier`).
    pub excluded_private_tier: usize,

    /// The scope the export ran under.
    pub scope: VaultExportScope,

    /// Vault-relative paths of the notes this export wrote
    /// (`"Wing/Room/Slug.md"` form — `stable_source_key + ".md"`, the exact
    /// path `ObsidianAdapter::from_ir` writes each note at; an adapter of
    /// another format, such as `ExchangeAdapter`'s one JSON export, writes its
    /// own layout, so there the list names the notes exported). This is the
    /// export's certification receipt: the only notes whose disk content is
    /// known to agree with the estate's record at export time. The tool layer
    /// stamps its drift manifest from THIS list rather than re-enumerating
    /// the vault — stamping a note the export did not write would certify
    /// vault↔estate agreement nobody verified, which is how changed notes
    /// went silent after a manifest reset.
    pub note_paths: Vec<String>,
}
