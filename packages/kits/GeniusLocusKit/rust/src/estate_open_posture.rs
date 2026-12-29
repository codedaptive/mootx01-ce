
// estate_open_posture.rs — the at-rest posture of an estate about to be
// opened, decided once beside the catalog.
//
// Key custody is the key file `db.key` beside the database
// (`persistence_kit::INSTALL_KEY_FILE`) and its backup record (EstateEncryption
// § 8.3), held through EstateEncryption's custody as PersistenceKit re-exports
// it. The file's header decides the posture, never the key's
// presence (R-32), and the decision here is which key call may run:
//
// - A plaintext or off declaration over ciphertext refuses before key access.
// - A transient record has no key custody. A registered estate with no file
//   loads or restores a key before minting unless plaintext or off is declared.
//   An encrypted declaration without a key or backup refuses the mint.
// - Ciphertext needs an existing or restored key. A plaintext file stays plaintext.
// - Record forms and file forms without a supplied declaration gate `estate.json`
//   through the catalog. A supplied declaration sets posture, but an off manifest
//   in the database directory still blocks key calls.
// - A zero-length estate file that another name also links to is refused with
//   `EstateFileHasOtherLinks` before any key call, for every record kind and
//   in harness builds too (R-55, EstateEncryption Caller duty 9).
//   EstateEncryption classifies that file `Ciphertext` and carries no reason,
//   so this module checks the link count itself to word the refusal. Opening
//   it would load the key and let SQLite create a keyed estate in an inode
//   another name reaches. Unix only: Windows std has no stable link count, so
//   there the classifier calls the file `Empty` and it opens as a new estate.
// - An estate file that is absent or zero-length, with its
//   `<estate>.pre-encryption` aside sitting beside it, is refused with
//   `PreEncryptionOrphan` before any key call, for every record kind and in
//   harness builds too (R-93 and T13, EstateEncryption Caller duty 12). The
//   aside is then the only copy of the estate, and a new estate minted at the
//   canonical path would bury it. Nothing is written. The refusal text is
//   EstateEncryption's, carried as given.
//
// HARNESS BUILDS (`--features harness-keyfile`) consult the key path beside
// the database before the record's kind, except for a file form whose given
// declaration meets an off `estate.json`: the benchmark harness serves scratch
// estates it converted moments earlier. Off in every shipping build; this
// crate's Cargo.toml declares the feature and no product crate enables it.
//
// The key-origin forms report whether the key was minted, loaded or recovered
// from backup. Plaintext and off return no origin.
//
// DECLARATION CHECKS. Two calls run beside the decision and return no posture.
// `clear_plaintext_declaration` deletes a registered estate's stale plaintext
// `estate.json`, through the catalog. `require_legacy_posture` checks a legacy
// database before anything is resolved or relocated, and only reads.
//
// The decision table is pinned by `Tests/Conformance/estate_open_posture_fixture.json`.
//
// Never prompts and never migrates: serve runs as a service with no TTY.

#[cfg(test)]
use persistence_kit::InstallKeyBackup;

mod accessors;
mod clear_plaintext_declaration;
mod directory_declares_off;
mod directory_manifest_encryption;
mod directory_record;
mod encryption_pending;
mod encryption_pending_notice;
mod estate_declaration_clear_error;
mod estate_declaration_clear_error_display;
mod estate_open_posture_error;
mod estate_open_posture_key_origin;
mod estate_open_posture_kind;
mod estate_posture_mismatch;
mod estate_posture_mismatch_display;
mod estate_posture_mismatch_error;
mod key_custody;
mod manifest_encryption_of;
mod provide_new_estate_key;
mod refresh_encryption;
mod require_legacy_posture;
mod require_posture_for_file;
mod require_requested_posture;
mod resolve;
mod resolve_file;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod refusal_test_support;
#[cfg(test)]
mod posture_fixture_tests;
#[cfg(test)]
mod orphan_tests;
#[cfg(test)]
mod key_custody_tests;
#[cfg(test)]
mod encryption_pending_tests;
#[cfg(test)]
mod encryption_off_tests;
#[cfg(test)]
mod record_kind_tests;
#[cfg(test)]
mod key_origin_tests;
#[cfg(test)]
mod mint_refusal_tests;
#[cfg(test)]
mod backup_record_path_tests;
#[cfg(test)]
mod own_manifest_tests;
#[cfg(test)]
mod zero_length_manifest_tests;
#[cfg(test)]
mod under_tree_tests;
#[cfg(test)]
mod resolve_config_tests;
#[cfg(test)]
mod require_requested_posture_tests;
#[cfg(test)]
mod refresh_encryption_tests;
#[cfg(test)]
mod resolve_file_tests;
#[cfg(test)]
mod clear_plaintext_declaration_tests;
#[cfg(test)]
mod require_legacy_posture_tests;

pub use estate_declaration_clear_error::EstateDeclarationClearError;
pub use estate_open_posture_kind::EstateOpenPostureKind;
pub use estate_open_posture_key_origin::EstateOpenPostureKeyOrigin;
pub use encryption_pending_notice::ENCRYPTION_PENDING_NOTICE;
pub use estate_open_posture_error::EstateOpenPostureError;
pub use estate_posture_mismatch::EstatePostureMismatch;

#[cfg(test)]
thread_local! {
    /// Unit-test seam only, absent from every other build: the backup location
    /// `resolve_with_key_origin` passes for the thread that set it, read by
    /// `record_form_backup`. Per thread, so tests the harness runs in parallel
    /// each keep their own scratch folder. `None` is the shipping behaviour,
    /// the platform default.
    static RECORD_FORM_BACKUP: std::cell::RefCell<Option<InstallKeyBackup>> = const { std::cell::RefCell::new(None) };
}

/// The decision: the posture taken and whether the open is plaintext.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstateOpenPosture {
    pub kind: EstateOpenPostureKind,
    pub encryption_pending: bool,
}
