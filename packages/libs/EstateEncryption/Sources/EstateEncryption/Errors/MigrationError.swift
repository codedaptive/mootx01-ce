extension EstateEncryptionMigrator {
    /// Why a migration step refused or failed. Messages never carry key
    /// material: the ATTACH statement embeds the key hex, so raw SQL is
    /// deliberately excluded from every error path.
    public enum MigrationError: Error, CustomStringConvertible, Equatable {
        /// The source file is not a readable plaintext SQLite database.
        /// Migrating anything else is refused outright.
        case sourceNotPlaintext(path: String)
        /// A sqlite3 call failed. `step` names the operation, not the SQL. Both
        /// fields are stored display-safe, so they can carry a table name from
        /// the estate without a raw control character. Raw SQLite text is escaped
        /// once, by `sqliteError`. An integrity finding list is already quoted and
        /// escaped entry by entry by `integrityFindingsDescription` (R-67), so
        /// `sqliteErrorEscapedDetail` stores its detail as given.
        case sqlite(step: String, detail: String)
        /// The encrypted copy's row counts did not match the original's.
        /// The copy has been deleted; the original is untouched.
        case verificationFailed(source: String, copy: String)
        /// The swap could not complete. The plaintext original is back at
        /// (or never left) the canonical path.
        case swapFailed(detail: String)
        /// An install key file exists but is not the required length, or the
        /// key passed to `writeInstallKey` is not. A short or long key file is
        /// treated as tampered rather than regenerated: regenerating would
        /// orphan every database already encrypted under the real key.
        case installKeyMalformed(path: String, count: Int)
        /// The install key file, or its backup location, could not be created
        /// or read for a reason the caller must fix (a permission, a missing
        /// `HOME`, a backup folder other users can reach).
        case installKeyUnavailable(path: String, detail: String)
        /// Something other than a regular file sits at the key path: a symbolic
        /// link, a directory, or another kind of entry (R-12 K-3). Nothing at
        /// the path is ever deleted, replaced or followed, so this is a loud
        /// failure whatever the backup holds. `kind` is `"symbolic link"`,
        /// `"directory"` or `"other"`.
        case installKeyPathOccupied(path: String, kind: String)
        /// Neither the key file nor its backup can be read (R-12 K-7). No key
        /// is made: a new key cannot open estates encrypted with the old one.
        /// `backup` is the backup record's location; `description` is the
        /// fix-it message.
        case installKeyUnrecoverable(path: String, backup: String, detail: String)
        /// The key file and its backup are both readable and hold different
        /// bytes. Nothing is written; which key opens the estates is the
        /// user's call, not the library's.
        case installKeyBackupMismatch(path: String, backup: String)
        /// A first-key create found a key file or a backup record already
        /// present (R-12 K-1), or the harness `writeInstallKey` found a key
        /// file there. `path` names whichever was found; it is never replaced.
        case installKeyExists(path: String)
        /// `removeInstallKey` found an entry other than `db.key` in the key
        /// directory (R-45). A key belongs to its directory, and that
        /// directory may hold other estates, so nothing was removed. `path` is
        /// the key path; `entry` is the bare file name of the lowest such
        /// entry by raw name bytes.
        case installKeyDirectoryInUse(path: String, entry: String)
        /// `createInstallKey` found an encrypted estate in the key directory while
        /// the key and its backup are both missing (R-78). A new key cannot open
        /// estates encrypted with the old one, so none is made and nothing is
        /// written. `path` is the key path, `backup` is the backup record's
        /// location, and `estate` is the bare name of the lowest blocking entry
        /// by raw name bytes: `estate.json` when the manifest records
        /// `encrypted`, or a `*.sqlite` database that classifies `.ciphertext`.
        /// `estate` is not escaped, as R-45's entry name is not.
        case installKeyMissingForEncryptedEstate(path: String, backup: String, estate: String)
        /// The canonical estate file is absent or zero-length, and `<estate>.pre-encryption`
        /// is present beside it (R-93). The aside is the plaintext original that a swap moved aside
        /// and did not bring back. The check refuses, so no new estate is created at the
        /// canonical path and nothing is written. `recovery` is the aside's path text,
        /// not escaped, like the install key paths.
        case preEncryptionOrphan(recovery: String)
        /// A directory sits at `<estate>.encrypting`, `<estate>.encrypting-journal`,
        /// `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or
        /// `<estate>.pre-encryption-shm` (the encrypting-path directory guard). The
        /// first two are where a run's stale regular files go, and `migrate` clears
        /// them before the export. The last three are where the swap sets its files
        /// aside, and the swap clears a regular file there before it moves a sibling
        /// or links the original. A directory at any of the five is never deleted, so
        /// the migration refuses before anything is removed, before the daemon is
        /// queried, and before any copy is made. The refusal names the first directory
        /// found, checking the five names in that order. `path` is the directory's path
        /// text, not escaped, like `recovery` above.
        case encryptingPathIsDirectory(path: String)
        /// The linked SQLite is older than `sqliteVersionFloor`. The check runs first in
        /// `migrate`, `exportEncryptedCopy` and `verifyEncryptedCopy`, so a refusal reads,
        /// writes, moves and removes nothing. Both numbers are `SQLITE_VERSION_NUMBER` values.
        case sqliteVersionBelowFloor(linked: Int32, floor: Int32)
        /// The linked SQLite has no cipher: `PRAGMA cipher_version` returned no row, a NULL,
        /// or an empty value. An estate written by such a build would be plaintext, so the
        /// same three entry points refuse before anything is read or written. A linked
        /// cipher alone does not prove keying activated the codec; `cipherInactive` covers
        /// that separate refusal, including SQLCipher's failed first initialisation.
        case cipherNotLinked
        /// Keying left no active codec on `schema`, including SQLCipher's failed first
        /// initialisation. `PRAGMA cipher_status` did not return exactly "1", so
        /// the keyed open or export is refused before any write to that schema.
        case cipherInactive(schema: String)
        /// SQLite's first `sqlite3_initialize()` in this process did not return `SQLITE_OK`; `rc` is
        /// that recorded result. SQLCipher's extra initialisation can fail after SQLite has marked
        /// itself initialised, so a later call would return `SQLITE_OK` and hide the failure. Every
        /// open routed through `sqliteOpenV2` is refused, before any file is created, until the
        /// process restarts.
        case sqliteInitializeFailed(rc: Int32)

    }
}
