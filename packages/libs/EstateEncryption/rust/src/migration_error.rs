//! The error every migration step returns.

/// Why a migration step refused or failed. The rule is that messages carry no
/// key material (ER-1). The ATTACH statement embeds the key hex. `exec` reports
/// SQLite's own message, never the SQL, and the ATTACH runs through it. A syntax
/// error's message quotes the token SQLite stopped at. The key follows the
/// destination path in the ATTACH, so a parse failure stops inside the path
/// literal (an embedded NUL truncates the statement there), before the key. No
/// key token reaches an error, by its input and not by filtering the message.
/// SPEC § 12 carries this residual.
///
/// `SqliteVersionBelowFloor` and `CipherNotLinked` are the engine refusals. The
/// three entry points (`migrate`, `export_encrypted_copy`, `verify_encrypted_copy`)
/// run `check_linked_engine` first, so these return before any file is read,
/// created or removed, and before the daemon is queried. Neither carries a path
/// or a key byte: one is fixed text, the other is two version numbers.
/// `CipherInactive` is the per-schema refusal after keying: a linked cipher can
/// leave a connection without a codec when its first initialization fails.
/// That connection is refused before any write, even if keying succeeded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationError {
    /// The source file is not a readable plaintext SQLite database.
    SourceNotPlaintext { path: String },
    /// A sqlite call failed. `step` names the operation, not the SQL. Both
    /// fields are stored already escaped for display (`escaped_for_display`):
    /// the step can name a table from the file being checked, and the detail
    /// can echo SQLite's text for it. Build this variant only through
    /// `sqlite_error`, which escapes both fields, or `sqlite_error_escaped_detail`,
    /// which escapes the step and takes a detail that is already display-safe:
    /// the integrity findings, quoted per entry by `integrity_findings_description`
    /// (R-67). Either way the escape is applied once; `Display` writes the stored
    /// text unchanged.
    Sqlite { step: String, detail: String },
    /// The encrypted copy's row counts did not match the original's. The copy
    /// has been deleted; the original is untouched.
    VerificationFailed { source: String, copy: String },
    /// The swap could not complete. The plaintext original is back at (or
    /// never left) the canonical path. When the unwind did not finish, the
    /// detail also names each step that failed and each plaintext path the
    /// unwind left on disk.
    SwapFailed { detail: String },
    /// An install key file exists but is not the required length, or the key
    /// passed to `write_install_key` is not. A short or long key file is
    /// treated as tampered rather than regenerated: regenerating would orphan
    /// every database already encrypted under the real key.
    InstallKeyMalformed { path: String, count: usize },
    /// The install key file could not be created or read, or the key backup
    /// cannot be used (no `HOME`, a backup folder other users can reach, an
    /// unreadable record beside a good key file).
    InstallKeyUnavailable { path: String, detail: String },
    /// A symbolic link, directory or other non-regular entry sits at the key
    /// path (R-12 K-3). It is never deleted, replaced or followed (K-2),
    /// whatever the backup holds. `kind` is `"symbolic link"`, `"directory"`
    /// or `"other"`.
    InstallKeyPathOccupied { path: String, kind: String },
    /// Neither the key file nor its backup can be used (K-7). No key is made:
    /// a new key cannot open estates encrypted with the old one. The Display
    /// text is the fix-it message.
    InstallKeyUnrecoverable { path: String, backup: String, detail: String },
    /// The key file and its backup record are both good and hold different
    /// keys. Nothing is written: only the user can tell which one opens the
    /// estates.
    InstallKeyBackupMismatch { path: String, backup: String },
    /// A first-key create found a key file or a backup record already present
    /// (K-1), or the harness `write_install_key` found a key file there.
    /// `path` names whichever was found; it is never replaced.
    InstallKeyExists { path: String },
    /// `remove_install_key` found an entry other than `db.key` in the key
    /// directory (R-45). A key belongs to its directory, and that directory
    /// may hold other estates, so nothing was removed. `path` is the key path;
    /// `entry` is the bare file name of the lowest such entry by raw name bytes.
    InstallKeyDirectoryInUse { path: String, entry: String },
    /// A create found no key file and no backup record, but the key directory
    /// holds an encrypted estate (R-78, SPEC § 8.6 step 3). A new key cannot
    /// open that estate, so nothing is written. `path` is the key path, `backup`
    /// the backup record's location, and `estate` the bare name of the lowest
    /// blocking entry by raw name bytes, in lossy UTF-8: `estate.json` when the
    /// manifest records `encrypted`, or a `*.sqlite` database that classifies
    /// `Ciphertext`. `estate` is not escaped, as for `InstallKeyDirectoryInUse`.
    InstallKeyMissingForEncryptedEstate { path: String, backup: String, estate: String },
    /// R-93: the canonical estate file is absent and an entry named
    /// `<estate>.pre-encryption` sits beside it, so the aside is the only copy of
    /// the estate. Nothing is written, and no new estate is created at the
    /// canonical path. `recovery` is the aside's path text, as `Path::display`
    /// gives it, not escaped, the same as the install key paths. The Display text
    /// is the fix-it message.
    PreEncryptionOrphan { recovery: String },
    /// The encrypting-path directory guard: one of `<estate>.encrypting`,
    /// `<estate>.encrypting-journal`, `<estate>.pre-encryption`,
    /// `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` exists as a
    /// directory, not as the regular file or symlink that the export and the swap
    /// leave at those names. `migrate` refuses before it queries or stops the
    /// daemon, and removes nothing. `path` is the directory's path text, as
    /// `Path::display` gives it, not escaped, the same as `recovery`.
    EncryptingPathIsDirectory { path: String },
    /// The linked SQLite is older than `SQLITE_VERSION_FLOOR`, so the engine is one
    /// the gate did not run against. `linked` is `rusqlite::version_number()` and
    /// `floor` is `SQLITE_VERSION_FLOOR`, both in `SQLITE_VERSION_NUMBER` form; the
    /// Display text prints each one dotted as well. Nothing is read or written.
    SqliteVersionBelowFloor { linked: i32, floor: i32 },
    /// The linked SQLite has no cipher: `PRAGMA cipher_version` returned no row, a
    /// NULL, or an empty value. Without a cipher `PRAGMA key` is accepted and
    /// writes plaintext, so an estate written now would not be encrypted. The
    /// vendored SQLCipher 4.16.0 reports a non-empty version, so this refusal does
    /// not fire on the shipped build. Nothing is read or written.
    CipherNotLinked,
    /// Keying left no active codec on `schema`, including SQLCipher's failed
    /// first initialization. Refused before any write; no key is carried.
    CipherInactive { schema: String },
    /// The first SQLite initialization failed. Every open routed through
    /// `sqlite_open_v2` is refused until the process restarts, without opening a connection.
    SqliteInitializeFailed { rc: i32 },
}

mod display;
mod error;
