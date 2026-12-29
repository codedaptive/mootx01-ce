---
title: EstateEncryption Interface
version: 5.0.2
status: active
date: 2026-12-28
description: The public API of the EstateEncryption library in Swift (EstateEncryptionMigrator) and Rust (estate-encryption), including the encrypted-estate scan, install key custody, the non-writing install key read (`readInstallKey` and `read_install_key`, ruling R-266), removal and explicit backup-key repair (ruling R-79, ruling R-200 and ruling R-237), the pre-encryption orphan guard (R-93), the refusal of a directory at an encrypting path or a swap name in migrate (SPEC § 5 M-4) and the swap's removal rule (SPEC § 5.3), the per-port SQLite floor and the linked-cipher check that run first in migrate, export and verify (SPEC § 5.0), the keyed-open cipher check of `openRaw` and the export, public as `requireCipherActive` and `require_cipher_active` (SPEC § 5.0, ruling R-245), the SQLite initialisation entry points `sqliteOpenV2` (Swift) and `sqlite_open_v2` (Rust), which refuse an SQLite open routed through them in a process whose first `sqlite3_initialize()` failed (SPEC § 5.0, § 7; K-294), which disable double-quoted string literals for DML and DDL on each connection they return (SPEC § 5.0, § 7; S-74, K-595), the Rust-only dev feature `test-init-seam`, which makes the init seam public API (SPEC § 9 P-10, § 10; S-84), the Rust-only test feature `test-seams`, which makes the key custody seams public at the crate root for the crate's own tests (SPEC § 10), the Rust-only `OwnerOnlyTargetError` (every target) and Windows-only `OwnerOnlyTarget`, which opens and checks an existing entry, then gives it an owner-only access list through the same handle, the Windows-only `current_user_key_owned_by_current_user` and `restrict_current_user_key_to_owner`, which check a current-user registry key's owner and give it an owner-only access list (S-590), with the port concordance and caller duties.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - ESTATEENCRYPTION_SPEC.md (behaviour, order of operations, invariants)
---

# EstateEncryption Interface

Behaviour, order of operations and guarantees are in
ESTATEENCRYPTION_SPEC.md. This document lists the API.

- Swift: product `EstateEncryption`; every member is `static` on
  `public enum EstateEncryptionMigrator`. Platforms: macOS 27, iOS 27.
- Rust: crate `estate-encryption` (`estate_encryption`); every member is
  at the crate root. Features: `harness-keyfile`, the dev-only
  `test-init-seam` (`[dev-dependencies]` only; S-84), and the test-only
  `test-seams` (the crate's own test build only; no consumer enables it).
- Compile conditions for the key custody: Swift `MOOTX01_HARNESS_KEYFILE`
  (set by the opt-in package trait `HarnessKeyfile`) and Rust feature `harness-keyfile`.
  The Rust feature `test-init-seam` makes the SQLite init seam public API
  and fails a release build at compile time; the test-only Rust feature
  `test-seams` makes the key custody seams public at the crate root for the
  crate's own integration tests and fails a release build the same way (see
  the Rust section and "Compile conditions" below). Which symbols each one fences is marked at
  each declaration and summarised in "Compile conditions" below.

---

## Swift

### Classification

```swift
public enum EstateFileState: Equatable, Sendable {
    case absent
    case empty         // a zero-length regular file with one link at the path itself, whose -wal and -journal are each absent or a zero-length regular file with one link: a new database (SPEC C-3); a link is never empty
    case plaintext
    case ciphertext
}

/// ASCII "SQLite format 3" + 0x00, 16 bytes.
public static let plaintextSQLiteMagic: [UInt8]

public static func detectEstateFileState(at url: URL) -> EstateFileState
```

The header open is `estateHeaderOpenFlags`, internal to the module:
`O_RDONLY | O_NONBLOCK | O_NOCTTY | O_CLOEXEC`. `O_NOCTTY` (R-67) keeps a link
to a terminal from making that terminal the controlling terminal of the process
(Darwin value 0x0002_0000). The flags are not a caller parameter (SPEC § 4,
C-4 step 4).

`detectEstateFileState` reports `absent` for a path whose `lstat` fails with
`ENOENT`, and only for that failure. Any other `lstat` failure is `ciphertext`
(SPEC § 4, C-4 step 1).

### Pre-encryption orphan guard

```swift
/// R-93 (SPEC § 4.1). Throws `MigrationError.preEncryptionOrphan(recovery:)`
/// when the canonical path is missing, resolves to a zero-length regular file
/// (directly or through a symbolic link), or is a dangling symbolic link, and
/// `<path>.pre-encryption` exists. Read-only.
public static func checkPreEncryptionOrphan(at url: URL) throws

/// SPEC § 4.1 (ADR 0102). The aside the guard probes for `path`; nil when the
/// path names no file.
public static func preEncryptionAsidePath(for path: String) -> String?

/// SPEC § 4.1 (ADR 0116). The aside with its `-wal` and `-shm` siblings, each
/// sibling the aside's text with the suffix appended; nil exactly when
/// `preEncryptionAsidePath(for:)` is nil.
public static func preEncryptionAsideFiles(for path: String) -> PreEncryptionAsideFiles?

public struct PreEncryptionAsideFiles: Equatable, Sendable {
    public let aside: String
    public let wal: String
    public let shm: String
    public init(aside: String, wal: String, shm: String)
}
```

Not fenced. The canonical probe is a followed `stat` of the path text as given
(SPEC § 4.1 step 1). The aside probe is an `lstat` of the aside: the last
component of the canonical path with `.pre-encryption` appended, in the same
directory, built by `preEncryptionAsidePath(for:)` from the path text as given
(SPEC § 4.1, P-7). The builder is public, so a caller that names an estate's
aside names the one the guard probes; its rules and vectors are SPEC § 4.1's. The builder joins a relative path to
the current directory first, so the aside is absolute; if the current directory
cannot be read, the path is used as given. A canonical path that is missing, is a
dangling symbolic link, or resolves to a zero-length regular file (directly or
through a link), is treated as missing (T6, T13, T15). Any other entry at the
canonical path passes, including a link to a non-empty regular file, a directory,
and a symbolic loop (`ELOOP` passes). Beyond the two probes, the `-wal`, `-shm`
and `-journal` siblings and the `.encrypting` copy are never looked at. The check
creates, opens, renames and removes nothing. `EstateFileState` and
`detectEstateFileState` are unchanged.

### Errors

```swift
public enum MigrationError: Error, CustomStringConvertible, Equatable {
    case sourceNotPlaintext(path: String)
    case sqlite(step: String, detail: String)
    case verificationFailed(source: String, copy: String)
    case swapFailed(detail: String)   // the cause alone when the unwind completed; otherwise the form in SPEC S-1; a directory at `<estate>.pre-encryption-wal` or `-shm` gives the cause `could not clear {sidelined}: it is a directory` (SPEC § 5.3 step 1)
    case installKeyMalformed(path: String, count: Int)
    case installKeyUnavailable(path: String, detail: String)
    case installKeyPathOccupied(path: String, kind: String)   // kind: "symbolic link" | "directory" | "other"
    case installKeyUnrecoverable(path: String, backup: String, detail: String)
    case installKeyBackupMismatch(path: String, backup: String)
    case installKeyExists(path: String)
    case installKeyMissingForEncryptedEstate(path: String, backup: String, estate: String)   // create refused: the key directory holds an encrypted estate (R-78); `estate` is not escaped (SPEC § 12)
    case installKeyDirectoryInUse(path: String, entry: String)   // removal refused: the key directory holds `entry` (R-45); `entry` is not escaped (SPEC § 12)
    case preEncryptionOrphan(recovery: String)   // the canonical estate file is missing and the aside exists (R-93); `recovery` is the aside path, not escaped (SPEC § 4.1, § 12)
    case encryptingPathIsDirectory(path: String)   // migrate refused: a directory is at `<estate>.encrypting`, `<estate>.encrypting-journal`, `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` (SPEC § 5 M-4); `path` is the directory's path, not escaped (SPEC ER-3)
    case sqliteVersionBelowFloor(linked: Int32, floor: Int32)   // migrate, exportEncryptedCopy or verifyEncryptedCopy refused: the linked SQLite version number is below sqliteVersionFloor (SPEC § 5.0)
    case cipherNotLinked   // the same three entry points refused: the linked SQLite has no cipher, so PRAGMA cipher_version is empty (SPEC § 5.0)
    case cipherInactive(schema: String)   // openRaw, requireCipherActive or exportEncryptedCopy refused after keying: PRAGMA <schema>.cipher_status did not return exactly "1", so a write would be plaintext; schema is the name the caller passed, escaped in the message (SPEC § 5.0, § 6, K-333, R-245)
    case sqliteInitializeFailed(rc: Int32)   // Rust twin: SqliteInitializeFailed { rc: i32 }; sqliteOpenV2 refused, because the process's sqlite3_initialize() did not return SQLITE_OK; nothing was opened and no handle was made (SPEC § 5.0, § 6, § 7, K-294)
    public var description: String { get }
}
```

`installKeyPathOccupied`, `installKeyUnrecoverable`, `installKeyBackupMismatch`,
`installKeyExists`, `installKeyMissingForEncryptedEstate` and
`installKeyDirectoryInUse` carry the messages quoted in
SPEC § 8.7. The `installKeyExists` message does not contradict repair:
`repairInstallKey` never replaces a valid key, never replaces a key file it
cannot read, and replaces only a regular `db.key` of the wrong length, under
ruling R-79, ruling R-200 and ruling R-237 (SPEC § 8.6b).

`preEncryptionOrphan` carries the message pinned in SPEC § 4.1 (vector T10).

`encryptingPathIsDirectory` carries the message pinned in SPEC § 5 M-4 (vector T4 of the encrypting path guard, SPEC § 10).

The `step` and `detail` of `sqlite` hold text escaped for display, once, when
the library builds the error (SPEC § 7.1, ER-3). `description` prints them
unchanged. The `detail` of an `integrity_check` error holds the findings, each
quoted for display and joined by `; ` (R-67, SPEC § 7.1); an empty result reads
`no result rows`.

`sqliteVersionBelowFloor` and `cipherNotLinked` carry the messages pinned in
SPEC § 5.0, identical in both ports. For a linked 3.39.4 against a floor of
3.53.1 (the pinned vector of test F3; no port links 3.39.4), the first reads
`the linked SQLite is 3.39.4 (3039004), below 3.53.1
(3053001), the lowest version this build supports; nothing was read or
written`. The second reads `the linked SQLite has no cipher: PRAGMA
cipher_version returned nothing, so an estate written now would be plaintext;
nothing was read or written`.

`cipherInactive` (Swift) and `CipherInactive` (Rust) carry the pinned text of SPEC § 5.0, the same in both ports, with the schema escaped for display. For `main` it reads `the cipher is not active on schema main after keying: PRAGMA cipher_status did not return 1, so a write would be plaintext; the open was refused before any write`.

`sqliteInitializeFailed(rc:)` (Swift) and `MigrationError::SqliteInitializeFailed { rc: i32 }` (Rust) carry the pinned text of SPEC § 6, one line, with `rc` the recorded return code: `SQLite failed to initialise in this process (rc=<rc>); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened`. The pinned text names the Swift entry point in both ports, byte-identical by rule; Rust's routed entry point is `sqlite_open_v2`. The error carries no key material and no SQL. Both entry points refuse after a failed initialisation before opening anything, and the error propagates unchanged (SPEC § 5.0, § 7, § 9 P-10).

### Engine floor

```swift
extension EstateEncryptionMigrator {
    /// The lowest SQLite this port supports, SQLITE_VERSION_NUMBER form
    /// (X*1_000_000 + Y*1_000 + Z). SPEC § 5.0.
    public static let sqliteVersionFloor: Int32 = 3_053_001
}
```

The check is internal to the module. Tests reach it through `@testable import`:

```swift
// internal (SPEC § 5.0)
static func checkSQLiteVersion(linked: Int32, floor: Int32) throws   // linked < floor throws sqliteVersionBelowFloor(linked:floor:)
static func checkCipherLinked(cipherVersion: String?) throws        // nil or "" throws cipherNotLinked
static func checkLinkedEngine() throws                              // the live check: version first, then cipher
struct LinkedEngine: Sendable, Equatable { let versionNumber: Int32; let cipherVersion: String? }
@TaskLocal static var linkedEngineOverride: LinkedEngine? = nil     // test seam; read instead of the live values when set
static func checkCipherStatus(_ status: String?, schema: String) throws   // status must be exactly "1"; any other value, nil included, throws cipherInactive(schema:)
@TaskLocal static var cipherStatusOverride: CipherStatusOverride? = nil   // test seam; read instead of the live query when set
struct CipherStatusOverride: Sendable, Equatable { let status: String? }
```

`checkLinkedEngine()` reads `sqlite3_libversion_number()`, then runs `PRAGMA
cipher_version` on a private `:memory:` connection that it closes at once. It
opens no file. A failure to open or query that connection throws
`sqlite(step: "cipher check", detail:)`, except a refusal of the open by `sqliteOpenV2`
(`sqliteInitializeFailed(rc:)`; Rust `SqliteInitializeFailed { rc }` from
`sqlite_open_v2`), which propagates unchanged in both ports and is not wrapped as
a cipher-check error (SPEC § 5.0). The three entry points call it first,
before any other work (SPEC § 5.0). The floor is the linked version: a
change of Swift's linked engine changes this constant and the Swift row of
SPEC § 5.0 in one edit.

### Encrypted estate scan

Not fenced. The R-78 scan of the key directory (SPEC § 8.6 step 3). It lists the
direct entries only. Its blocking rules and its errors are in SPEC § 8.6 step 3.

```swift
public static func encryptedEstate(in directory: URL) throws -> String?
// nil: nothing in `directory` blocks a first key. A name: the lowest blocking
// direct entry by raw bytes. A directory that does not exist holds nothing. An
// empty path scans the current directory. Throws installKeyUnavailable at
// `directory` (as given) when the directory exists but cannot be listed, or a
// manifest cannot be read. `sqliteInitializeFailed(rc:)` met while the manifest
// is read propagates unchanged, not as installKeyUnavailable; Rust does the same
// with SqliteInitializeFailed { rc } (SPEC § 5.0).
```

### Install key custody

Not fenced:

```swift
public static let installKeyByteCount: Int          // 32
public static let installKeyFileName: String        // "db.key"
public static func installKeyURL(inDirectory directory: URL) -> URL
```

Fenced by `#if MOOTX01_HARNESS_KEYFILE`:

```swift
public struct InstallKeyBackupProduct: Equatable, Sendable {
    public let folderName: String
    public let registrySegment: String
    public init(folderName: String, registrySegment: String)
}

public enum InstallKeyBackup: Equatable, Sendable {
    case directory(URL)                      // one 0600 record per key directory, in a 0700 folder
    public static func platformDefault() throws -> InstallKeyBackup
        // platformDefault(home:product:) with HOME from the environment and moot's product (.mootx01-key-backup, MOOTx01):
        // $HOME/.mootx01-key-backup; throws installKeyUnavailable when HOME is unset, empty or not an absolute path;
        // the detail quotes HOME with each scalar of the display escape set written \u{lowercase hex} (SPEC § 8.7)
    public static func platformDefault(home: String?) throws -> InstallKeyBackup
        // platformDefault(home:folderName:) with .mootx01-key-backup
    public static func platformDefault(home: String?, folderName: String) throws -> InstallKeyBackup
        // $HOME/<folderName>; folderName is checked before HOME: throws installKeyUnavailable at $HOME/<folderName, escaped as in the detail> when it is empty,
        // ".", ".." or has "/", "\" or a scalar of the display escape set (SPEC § 8.3, § 8.7)
    public static func platformDefault(home: String?, product: InstallKeyBackupProduct) throws -> InstallKeyBackup
        // registrySegment is checked first, by the folder name's rule: throws installKeyUnavailable at
        // Software\<segment, escaped as in the detail>\InstallKeyBackup; then platformDefault(home:folderName:)
}

public enum InstallKeySource: Equatable, Sendable {
    case keyFile
    case restoredFromBackup      // key file unreadable or wrong length; backup used; file untouched
    case recreatedFromBackup     // key file absent; recreated from the backup
}

public enum InstallKeyRepair: Equatable, Sendable {
    case replaced, recreated, unchanged
}

public struct LoadedInstallKey: Equatable, Sendable,
    CustomStringConvertible, CustomDebugStringConvertible, CustomReflectable {
    public let key: Data         // 32 bytes; description, debugDescription and reflection redact it
    public let source: InstallKeySource
    public init(key: Data, source: InstallKeySource)
}

public static func loadInstallKey(
    inDirectory directory: URL, backup: InstallKeyBackup
) throws -> LoadedInstallKey                     // never creates a key

public static func readInstallKey(
    inDirectory directory: URL
) throws -> Data                                 // reads db.key only: no backup argument, never creates, mints or restores a key,
                                                 // never reads, writes or creates a backup folder or record, never creates a directory,
                                                 // never follows a link; a good key returns its 32 bytes whatever the backup holds (SPEC § 8.5, ruling R-266)

public static func repairInstallKey(
    _ key: Data, inDirectory directory: URL, backup: InstallKeyBackup
) throws -> InstallKeyRepair                     // explicit restore of this directory's backup key; no new errors;
                                                 // wrong-length regular file replaced at 0600 by renaming a staged temp over it,
                                                 // absent recreated, equal unchanged, valid differing key refused,
                                                 // unreadable regular file refused with installKeyUnavailable (SPEC § 8.6b)

@discardableResult
public static func createInstallKey(
    inDirectory directory: URL, backup: InstallKeyBackup
) throws -> Data                                 // the first key only; returns it; refused when the directory holds an encrypted estate (R-78);
                                                 // the backup record is published by a hard link, or by a no-replace rename
                                                 // where the link is unsupported, and is never overwritten or written in place;
                                                 // a folder that supports neither is refused with installKeyUnavailable (SPEC § 8.3)

public static func removeInstallKey(
    inDirectory directory: URL, backup: InstallKeyBackup
) throws                                         // the key file, then its record, then this directory's staging temps; only when
                                                 // the estate is removed and the directory holds nothing else (else installKeyDirectoryInUse);
                                                 // a staging-temp name holding anything but a regular file refuses with installKeyUnavailable
                                                 // at that temp, and nothing is deleted (SPEC § 8.6a)

public static func removeInstallKeyBackup(
    inDirectory directory: URL, backup: InstallKeyBackup
) throws                                         // removes only this directory's backup record and its staging temps

public static func moveInstallKeyBackup(
    fromDirectory from: URL, toDirectory to: URL, backup: InstallKeyBackup
) throws                                         // carries `from`'s record to `to` with the same key

public static func loadOrCreateInstallKey(inDirectory directory: URL) throws -> Data   // harness
public static func writeInstallKey(_ key: Data, inDirectory directory: URL) throws     // harness
```

Behaviour: SPEC § 8.5 (load and non-writing read), § 8.6 (create), § 8.6a (remove), § 8.6b
(repair), § 8.8 (harness pair). Load still leaves an unusable regular file
as found; explicit repair is the second K-2 exception beside removal
(ruling R-79 and ruling R-200). It validates the key path first, then this
directory's backup record and its equality with the supplied key, then the
key file. An absent or unusable record is `installKeyUnavailable` at the
record location (absent: `the backup record is absent`); unequal backup
bytes, including a supplied length mismatch, are `installKeyBackupMismatch`.
A valid differing `db.key` also refuses with that mismatch, unchanged. A
regular `db.key` that the read cannot open or read refuses with
`installKeyUnavailable` at the key path, detail the key-file phrase
`the key file cannot be read: <os>` (SPEC § 8.7), and writes nothing: the
file's bytes, mode and inode are unchanged, because it may hold a valid
differing key (ruling R-237). Only a regular file of the wrong length is
replaced. Observed links, directories and other entries are
`installKeyPathOccupied` and untouched (K-3). No new error case is added. The
replacement renames a staged `0600` temp (in the Rust port on Windows, one
created with an owner-only access list; `repair: owner-only access list: <cause>`
when a step other than its folder's open cannot give it; `repair: <os>` when its folder cannot be opened) over `db.key`: atomic on POSIX by
construction, and no test proves it. Its final-`lstat`/rename race, and the
crash-left `.db.key.repair-*` temp that removal reports as
`installKeyDirectoryInUse` (ruling R-45), are SPEC § 8.6b, which also states the
platform rule and the best-effort temp cleanup. Every key-file create (create,
load's recreate, repair's Recreated row and the harness pair) stages a `0600`
temp `.db.key.create-<16 lowercase hex>` (in the Rust port on Windows, a temp
created with an access list naming only the process's user) and publishes it with no replace, by a
hard link that fails on an existing entry (SPEC § 8.2). A crash or failure
never writes a partial key file at the key path: it holds what it held before
or the complete key, with no exception. A key directory that cannot hold a
hard link (on unix a link failing with `EPERM`, `EXDEV`, `ENOTSUP` or
`EOPNOTSUPP`; in the Rust port on Windows, a hard link reported unsupported) is
refused: there is no in-place fallback, the temp is removed and nothing is
written at the key path. The error cases are the existing ones:
`installKeyUnavailable` (`create dir: <os>`, `create: <os>`; in the Rust port
on Windows, `create: owner-only access list: <cause>` when a step before the
temp's create other than the containing folder's open, or its pin, cannot give that list, with no fallback to the folder's
list (the containing folder's open or the temp's own create failing is `create: <os>`); or for a key
directory that cannot hold a hard link the pinned phrase
`the key directory cannot hold a hard link, which the atomic key write needs: <os>`),
`installKeyExists` and `installKeyPathOccupied`; SPEC § 8.2 maps each step to
its case. Removal of the temp on failure is best effort, and
a `.db.key.create-*` left by a crash or a failed unlink is reported by removal
as `installKeyDirectoryInUse` in the same way.

The backup record (create's step 7 and load's backup write) is staged in a
`0600` temp and published by a hard link or, where the folder cannot hold
one, by a no-replace rename; it is never written in place (SPEC § 8.3). A
backup folder that can hold neither is refused with the existing
`installKeyUnavailable` at the record path and the pinned phrase
`the key backup folder can hold neither a hard link nor a no-replace rename, which the atomic backup write needs: <os>`.
In create the refusal comes after the key file is written: the key file
stays, and each later load retries the record write and reports the same
refusal until the folder can hold the record. Any other record-write failure
before the publish that leaves the record name absent is retried by later
loads in the same way. A link or rename that finds an entry at the record
name (another writer's record) keeps it untouched and is `installKeyExists`
naming it in create (load reports it as `installKeyUnavailable`, SPEC § 8.5);
a later load reads that entry like any record. A record write that fails after
the record is published (the temp's unlink or the folder fsync) returns its
error with the complete record in place, and a later load reads that record
and returns the key file. Load passes the refusal through. Repair writes no
record. Every staging temp on a write path (the key
create, the backup record and repair) reports a `close(2)` error as that
step's failure in both ports, with the step's existing detail (`create: <os>`,
`write the key backup: <os>`, `repair: <os>`); the first error wins, so a
failed write or fsync is reported over a close error that follows it. SPEC
§ 8.2 states the rule. A backup record write that finds all eight of its temp
names taken is `installKeyExists` naming the record, in both ports, as an
entry at the record name is; nothing is published and the entries at those
names are kept (SPEC § 8.3).

Swift product custody is PersistenceKit's `KeychainKeyStore` in the Keychain,
which has no unusable-file state. `repairInstallKey` and `InstallKeyRepair`
therefore share the existing file-custody fence, just like load, create and
remove (SPEC K-8, H-1, H-2). The Rust repair is unfenced; the fenced Swift
file repair has the same semantics on Apple, the only platform Swift targets
(ruling R-79 and ruling R-200).

### Raw helpers

```swift
public static func keyHex(_ key: Data) -> String                 // lowercase hex; never log
public static func escapedForDisplay(_ text: String) -> String   // SPEC § 7.1: backslash doubled; controls, U+2028/2029 and bidi controls as \u{XXXX}
public static func quotedForDisplay(_ text: String) -> String    // SPEC § 7.1, R-67: escapedForDisplay, each " written \", wrapped in "; one list entry
public static func isEscapedInDisplay(_ scalar: Unicode.Scalar) -> Bool // SPEC § 7.1: membership in the display escape set; a backslash is not a member (ADR 0267)
public static func sqlQuoted(_ path: String) -> String           // '…' with '' escaping, per scalar
public static func sqlIdentifierQuoted(_ name: String) -> String // "…" with "" escaping, per scalar
public static func openRaw(path: String, keyHex: String? = nil) throws -> OpaquePointer
public static func sqliteOpenV2(_ filename: String, _ handle: inout OpaquePointer?, _ flags: Int32, _ vfs: UnsafePointer<CChar>?) throws -> Int32   // SPEC § 7: the route every production Swift open in EstateEncryption takes; refuses after a failed sqlite3_initialize(); after a successful open, disables DQS for DML and DDL before returning (SPEC § 5.0)
public static func requireCipherActive(_ db: OpaquePointer, schema: String) throws   // SPEC § 5.0: runs PRAGMA <quoted schema>.cipher_status and passes only the exact text "1"; public for callers that key their own connections
public static func exec(_ db: OpaquePointer, sql: String, step: String) throws
public static func removeDatabase(at url: URL)                   // the entry at the path and its -wal, -shm and -journal siblings, best effort; removes only entries that are not directories, unlinks a symlink without following it, and leaves a directory with its contents (SPEC § 5 step 1, § 7)
```

`exec` reports the message SQLite gives for a failed statement, not the statement: the `detail` of the `sqlite` error is that message, escaped once (SPEC § 6, ER-1, ER-3). When SQLite gives none, it reads `unknown sqlite error`.

`quotedForDisplay` is the form of one entry in a list joined into display text
(R-67; Rust `quoted_for_display`, the same in both ports). It applies
`escapedForDisplay`, writes each `"` as `\"`, and wraps the entry in `"`. The
lists the library prints are these, and nothing else is joined:

- `tableCountsDescription` / `table_counts_description`: `<n> tables; differing:`
  followed by one space-joined `"name"=<count>` or `"name"=absent` per table, or
  `<n> tables, all matching`.
- The schema-object mismatch lists of `verifyEncryptedCopy` /
  `verify_encrypted_copy`: `<n> schema objects; missing from copy:` and
  `<n> schema objects; not in source:`, each followed by space-joined `"type:name"`
  entries in source order.
- The `integrity_check` findings in the `sqlite` detail: one `"finding"` per
  finding, joined by `; `, or `no result rows` for an empty result.

Outside the library, `quotedForDisplay` / `quoted_for_display` is also the one
form for an estate path written into an open-refusal line. AriaMcpKit (both
ports) and Mootx01-App (Swift) call it directly for each such path, and keep no
quoting of their own (SPEC § 3 consumers, ADR 0277, ADR 0299).

`openRaw` returns a sqlite3 handle opened
`READWRITE | CREATE | FULLMUTEX`. The caller closes it with
`sqlite3_close_v2`.

`openRaw` refuses a `keyHex` that is not exactly 64 ASCII hex digits, in either
case, before the open. The check is on the UTF-8 bytes, so a fullwidth digit or a
digit followed by a combining mark is refused. It throws
`sqlite(step: "keying", detail: "the key is not a 32-byte raw key")`, creates
nothing at `path`, and runs no SQL. `keyHex(_:)` gives 64 hex digits for a
32-byte key, so only other text is refused. The detail is fixed and never carries
the key. The `PRAGMA key` statement carries only the literal that the internal
key-hex helper builds from an accepted `keyHex` (SPEC § 6, ER-1).

A `PRAGMA key` that SQLite refuses throws `sqlite(step: "keying", detail: "<sqlite3_errmsg>; rc=<primary> extended=<extended>")`, where the extended code is SQLite's full result code and the primary is `extended & 0xff` (SPEC § 6, ER-1, K-334). The detail carries no SQL and no key hex. After a successful `PRAGMA key`, `openRaw` runs `requireCipherActive(db, schema: "main")` before any other statement. If that refuses, `openRaw` closes the handle and throws the error, so no page is written (SPEC § 5.0, R-245). A status query that fails throws `sqlite(step: "cipher status")` with the same detail form.

`sqliteOpenV2(_:_:_:_:)` reads the recorded first `sqlite3_initialize()` return code before every open, as its Rust twin `sqlite_open_v2` does. If it is not `SQLITE_OK`, the Swift call sets the handle to nil, opens nothing and throws `sqliteInitializeFailed(rc:)`; Rust returns `Err(MigrationError::SqliteInitializeFailed { rc })` without opening anything. Otherwise, after a successful `sqlite3_open_v2`, both ports turn off `SQLITE_DBCONFIG_DQS_DML` and `SQLITE_DBCONFIG_DQS_DDL` on the new connection before it is returned (SPEC § 5.0, § 7). Swift makes both calls through the package-private C shim `ee_sqlite_disable_dqs`, because it cannot call the variadic `sqlite3_db_config`; Rust calls rusqlite's `set_db_config`. Each leg reads back the effective value. If a configuration call fails, or a setting is still enabled, the connection is closed and the call returns no handle: Swift returns the failed configuration call's non-OK code, or `SQLITE_ERROR` when the call succeeds but a setting still reads enabled, with the handle nil, and Rust returns the inner `rusqlite::Error::SqliteFailure` in outer `Ok`, not the outer init error. An ordinary open failure keeps its current result: Swift returns `sqlite3_open_v2`'s return code unchanged, and Rust returns the rusqlite open result inside outer `Ok`: a failed open's `SqliteFailure` keeps its message, with its extended code reduced to the primary code (`code & 0xff`), so it matches Swift; a failure from the DQS configuration step after a successful open is returned unchanged. A configuration failure can happen after the open created the file, so a refused open may leave a file at the path. On an init refusal the caller has no handle or connection to close and propagates the error unchanged without retrying: every later routed open is refused until the process restarts, because a later `sqlite3_initialize()` can return `SQLITE_OK` after a failed one (SPEC § 5.0). `sqliteOpenV2` is the only call of `sqlite3_open_v2` in EstateEncryption's production Swift sources; every Rust connection open in the zone, including tests and `rust/examples/digest.rs`, routes through `sqlite_open_v2`. Every first-party Swift `sqlite3_open*` or Rust rusqlite open must route through its port's entry point; the remaining non-zone sites are listed in SPEC § 12.

### Clone

```swift
public static func exportEncryptedCopy(from source: URL, to destination: URL, key: Data) throws
```

The checks run in this order. The first that fails ends the call, and each runs before the export opens the source or creates anything (SPEC § 5.1):

0. The engine check of SPEC § 5.0 runs first, before anything in this list. It refuses with `sqliteVersionBelowFloor(linked:floor:)` when the linked SQLite is below `sqliteVersionFloor`, or with `cipherNotLinked` when the linked build has no cipher. Nothing is read, created or removed.
1. The source must classify as `plaintext`, else `sourceNotPlaintext`.
2. The key must be 32 bytes, else `MigrationError.sqlite(step: "keying", detail: "the key is not a 32-byte raw key")`, the error `openRaw` gives for a bad key. No key bytes reach the error.
3. The destination's `path(percentEncoded: false)` must be non-empty and hold no NUL, else `MigrationError.sqlite(step: "attach", detail: "unrecognized token: \"'<path up to the NUL>\"")`, each single quote in that path doubled. That is the detail Rust gives for the same path: its ATTACH error for a NUL, its step 3 refusal for an empty path. Foundation gives a URL built with a NUL an empty `path` (`appendingPathComponent`) or one that reads `%00` (`URL(fileURLWithPath:)`); both are refused, nothing is created, and no key text reaches the error (SPEC § 12, ER-1).
4. The destination must not be the source database. It is refused if its resolved path equals the source's resolved path or one of the source's `-wal`, `-shm` or `-journal` siblings, or if it shares a device and inode with the source after symbolic links are followed; either way the error is `sqlite(step: "attach", detail: "the destination is the source database")`. A resolved path is `realpath(3)` of the path or, when that fails, the resolved parent joined with the file name, so a destination that does not exist yet is compared by its parent and name. A destination with no file name (`.`, `..` or an empty name), or whose parent does not resolve, is compared by device and inode only.
5. Nothing may exist in the destination family: the destination and its `-wal`, `-shm` and `-journal` siblings, checked in that order with `lstat`, which does not follow links (a dangling symbolic link counts). An entry found is refused with `sqlite(step: "attach", detail: "the destination already exists")`. An `lstat` that fails with any error other than `ENOENT` is refused with `sqlite(step: "attach", detail: "the destination could not be checked")`. Nothing is created before the family is checked.

The export then opens the source (step 6), creates the destination exclusively with `open(O_CREAT | O_EXCL | O_WRONLY | O_NOFOLLOW, 0o644)` (step 7), compares the new file's device and inode with the source's and those of its `-wal`, `-shm` and `-journal` (links followed), records which of `-wal`, `-shm` and `-journal` were absent right after that create, and runs the checkpoint, ATTACH, export, the ROWID PASS and DETACH (step 8). A match in that comparison, such as a case variant of an absent source `-wal` on a case-insensitive volume, removes the file just created and is refused with `sqlite(step: "attach", detail: "the destination is the source database")`; a comparison that cannot run is refused with `the destination could not be checked`. A create that gets `EEXIST`, which a file that appeared after step 5 produces, is refused with `sqlite(step: "attach", detail: "the destination already exists")`, and that file is never removed. Any other create failure is refused with `sqlite(step: "attach", detail: "the destination could not be created")`. On a later failure step 9 removes the destination it created and each of `-wal`, `-shm` and `-journal` that was absent at the create (SPEC § 5.1 steps 7 to 9).

The ROWID PASS runs after `sqlcipher_export()` and before the DETACH, on the same connection, under the step name `rowid`. It rewrites each keyless, index-less rowid table of the copy with its source rowids, so those tables keep the rowids of the source (SPEC § 5.1 step 8, § 10.1). A failure there is `sqlite(step: "rowid", detail:)`, and step 9 removes the destination as for any later failure. The detail is one of two kinds: SQLite's message for a constraint error the rewrite raises (A3), or, when a rewritten table's rows differ from the source's (A2), `the rewritten rows of <name> differ from the source`, with `<name>` quoted for display, as in `sqlite(step: "rowid", detail: "the rewritten rows of \"af\" differ from the source")`. The pass sets `ignore_check_constraints` ON for its duration and restores the prior value on every path (A1; SPEC § 5.1 step 8, § 6). The pass stays on this connection and runs before the DETACH: a pass after a DETACH and a re-ATTACH would fire the triggers that the export copied (SPEC § 10.1).

### Verification

The four helpers below open the estate with the key, so each inherits the
`openRaw` refusal: a `keyHex` that is not 64 ASCII hex digits throws
`sqlite(step: "keying", ...)` at its first keyed open, before any SQL runs (SPEC § 7). `verifyEncryptedCopy`
inherits it through them.

Only the three entry points run the engine check of SPEC § 5.0: `migrate`,
`exportEncryptedCopy` and `verifyEncryptedCopy`. The four helpers below do not
run it, so a helper called directly on a file reports what it reads. In
`verifyEncryptedCopy` the check runs before either file is opened. Its refusal
is the step 0 refusal of § 5.0, not a verification layer, so it removes nothing:
an existing copy survives it byte for byte (SPEC § 5.2, V-3).

```swift
public struct VerificationCounts: Equatable, Sendable, CustomStringConvertible {
    public let drawers: Int
    public let kgFacts: Int
    public let tunnels: Int
    public let recallTraces: Int
    public var description: String { get }   // "drawers=… kg_facts=… tunnels=… recall_trace=…"
}

public static func verificationCounts(atPath path: String, keyHex: String? = nil) throws -> VerificationCounts
public static func schemaObjects(atPath path: String, keyHex: String? = nil) throws -> [String]   // "type:name", sorted
public static func allTableCounts(atPath path: String, keyHex: String? = nil) throws -> [TableName: Int]
public static func assertIntegrity(atPath path: String, keyHex: String? = nil) throws
public static func countRows(_ db: OpaquePointer, table: String) throws -> Int   // table is quoted with sqlIdentifierQuoted
public static func verifyEncryptedCopy(original: URL, encryptedCopy: URL, key: Data) throws -> VerificationCounts
public static func tableCountsDescription(_ counts: [TableName: Int], versus other: [TableName: Int]) -> String   // names sorted by raw bytes, then each quoted for display (SPEC § 7.1, R-67)

/// A table name read from sqlite_master. Equal, hashed and ordered by its UTF-8 bytes.
public struct TableName: Hashable, Comparable, Sendable, CustomStringConvertible, ExpressibleByStringLiteral {
    public let text: String                         // the name as read
    public init(_ text: String)
    public init(stringLiteral value: String)
    public static func == (lhs: TableName, rhs: TableName) -> Bool   // UTF-8 byte equality
    public func hash(into hasher: inout Hasher)                       // hashes the UTF-8 bytes
    public static func < (lhs: TableName, rhs: TableName) -> Bool    // byte-wise lexicographic
    public var description: String { get }                           // text
}
```

`TableName` exists because Swift `String` equality is Unicode canonical
equivalence. NFC `\u{E9}` and NFD `e\u{301}` are two tables to SQLite but one
`String` key, so a `[String: Int]` count map would merge them and leave one
uncounted. The byte order matches the Rust `BTreeMap<String, _>` order.
`verifyEncryptedCopy` compares `schemaObjects` results as UTF-8 byte arrays
for the same reason (SPEC V-4).

### Seams

```swift
public struct DaemonControl: Sendable {
    public var isRunning: @Sendable () -> Bool
    public var stop: @Sendable () -> Bool       // true when stopped
    public var start: @Sendable () -> Bool      // true when started
    public init(isRunning: @escaping @Sendable () -> Bool,
                stop: @escaping @Sendable () -> Bool,
                start: @escaping @Sendable () -> Bool)
    public static let none: DaemonControl       // not running; stop and start succeed
}

public typealias TrashItem = @Sendable (URL) throws -> URL   // returns where the item ended up

#if os(macOS)
public static func systemTrash(_ url: URL) throws -> URL      // FileManager.trashItem
#endif
public static func retainOriginal(_ url: URL) throws -> URL   // returns url unchanged
public static var defaultTrash: TrashItem { get }             // systemTrash on macOS, else retainOriginal
```

`MootInstallerCore` adds the production daemon seam
`DaemonControl.launchd(homeDirectory:)`. It is not part of this library.

### Swap and migration

```swift
public struct SwapOutcome: Sendable, Equatable {
    public let daemonWasRunning: Bool
    public let daemonRestarted: Bool
    public let trashedOriginalURL: URL?
    public let untrashedOriginalPath: String?
    public let siblings: [SiblingOutcome]        // one per moved -wal / -shm (SPEC S-2a)
}

// Nested in EstateEncryptionMigrator, next to SwapOutcome.
public struct SiblingOutcome: Sendable, Equatable {
    public let suffix: String                    // "-wal" or "-shm"
    public let trashedURL: URL?
    public let untrashedPath: String?
}

// Nested in EstateEncryptionMigrator. The outcome of the reporting form.
public struct SwapFiles: Sendable, Equatable {
    public let trashedOriginalURL: URL?
    public let untrashedOriginalPath: String?
    public let siblings: [SiblingOutcome]
}

// Outcome-returning form (SPEC § 5.3 step 4). migrate calls this one.
public static func swapInEncryptedCopyReporting(
    original: URL,
    encryptedCopy: URL,
    trash: TrashItem = defaultTrash
) throws -> SwapFiles

public static func migrate(
    estateURL: URL,
    key: Data,
    daemon: DaemonControl,
    trash: TrashItem = defaultTrash
) throws -> (counts: VerificationCounts, swap: SwapOutcome)
```

`swapInEncryptedCopyReporting` does not run the M-4 check, so a directory at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` reaches the swap itself. A directory at `<estate>.pre-encryption` makes the step 2 link fail. A directory at `<estate>.pre-encryption-wal` or `-shm` is refused by step 1 whether or not the original has that sibling, before anything there is removed or moved, with the cause `could not clear {sidelined}: it is a directory` (SPEC § 5.3 step 1, R-243). Either way the call throws `swapFailed` with the original at the canonical path and the directory and its contents kept (SPEC § 5.3, S-1). A regular file or symbolic link at a sidelined name is unlinked, never followed, and the swap goes on. A directory at the original's own `-wal` or `-shm` is a sibling: it is moved to the sidelined name and handed to the trash seam, `siblings` reports it, and neither the swap nor either default seam removes it (SPEC § 5.3 step 1).

`migrate` runs the engine check of SPEC § 5.0 first, and refuses there with `sqliteVersionBelowFloor` or `cipherNotLinked`. Its next refusal, before it removes or stops anything, is a directory at `<estate>.encrypting`, then one at `<estate>.encrypting-journal`, then one at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm`, the first found in that order. Each is refused with `MigrationError.encryptingPathIsDirectory(path:)` (SPEC § 5 M-4). On either refusal nothing is removed or created, the daemon is not queried, stopped or started, and the estate file's bytes are unchanged. `migrate` calls the export and the verification, so the engine check runs three times in one call; the result is the same each time.

---

## Rust

### Classification

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateFileState {
    Absent,
    Empty,        // a zero-length regular file with one link (unix; Windows checks type and length only) at the path itself, whose -wal and -journal are each absent or a zero-length regular file with one link (unix): a new database (SPEC C-3); a link is never Empty
    Plaintext,
    Ciphertext,
}

pub const PLAINTEXT_SQLITE_MAGIC: [u8; 16] = *b"SQLite format 3\0";

pub fn detect_estate_file_state(path: &Path) -> EstateFileState
```

The header open is `ESTATE_HEADER_OPEN_FLAGS`, a private constant of the
crate: `O_NONBLOCK | O_NOCTTY` on unix, with std adding `O_CLOEXEC` to every
open (SPEC § 4, C-4 step 4). `O_NOCTTY` (R-67) keeps a link to a terminal from
making that terminal the controlling terminal of the process. The values are
0x0002_0000 on Darwin and iOS, and 0o400 on Linux x86_64 and aarch64. The
key-file opens take no `O_NOCTTY`. The flags are not a caller parameter.

`detect_estate_file_state` reports `Absent` for a path whose `lstat` fails with
`io::ErrorKind::NotFound`, and only for that failure. Any other `lstat` failure
is `Ciphertext` (SPEC § 4, C-4 step 1).

### Pre-encryption orphan guard

```rust
/// R-93 (SPEC § 4.1). `Err(MigrationError::PreEncryptionOrphan { recovery })` when the
/// canonical path is missing, resolves to a zero-length regular file (directly or
/// through a symbolic link), or is a dangling symbolic link, and
/// `<path>.pre-encryption` exists. Read-only.
pub fn check_pre_encryption_orphan(path: &Path) -> MigrationResult<()>

/// SPEC § 4.1 (ADR 0102). The aside the guard probes for `path`; `None` when the
/// path names no file.
pub fn pre_encryption_aside(path: &Path) -> Option<PathBuf>

/// SPEC § 4.1 (ADR 0116). The aside with its `-wal` and `-shm` siblings, each
/// sibling the aside's bytes with the suffix appended; `None` exactly when
/// `pre_encryption_aside` is `None`. Both re-exported at the crate root.
pub fn pre_encryption_aside_files(path: &Path) -> Option<PreEncryptionAsideFiles>

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreEncryptionAsideFiles {
    pub aside: PathBuf,
    pub wal: PathBuf,
    pub shm: PathBuf,
}
```

Not fenced. The canonical probe is a followed `std::fs::metadata` of the path as
given (SPEC § 4.1 step 1). The aside probe is a `symlink_metadata` of the aside,
built by `pre_encryption_aside(path)`, re-exported at the crate root (SPEC
§ 4.1). The builder is public, so a caller that names an estate's aside names the
one the guard probes; its rules and vectors are SPEC § 4.1's. The builder joins a relative path to `std::env::current_dir()` first, so
the aside is absolute; if that call fails, the path is used as given. A canonical
path that is missing, is a dangling symbolic link, or resolves to a zero-length
regular file (directly or through a link), is treated as missing (T6, T13, T15).
Any other entry at the canonical path passes, including a link to a non-empty
regular file, a directory, and a symbolic loop (`ELOOP` passes). Beyond the two
probes, the `-wal`, `-shm` and `-journal` siblings and the `.encrypting` copy are
never looked at. The check creates, opens, renames and removes nothing.
`EstateFileState` and `detect_estate_file_state` are unchanged.

### Errors

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MigrationError {
    SourceNotPlaintext { path: String },
    Sqlite { step: String, detail: String },
    VerificationFailed { source: String, copy: String },
    SwapFailed { detail: String },   // the cause alone when the unwind completed; otherwise the form in SPEC S-1, which names the kept paths; a directory at `<estate>.pre-encryption-wal` or `-shm` gives the cause `could not clear {sidelined}: it is a directory` (SPEC § 5.3 step 1)
    InstallKeyMalformed { path: String, count: usize },
    InstallKeyUnavailable { path: String, detail: String },
    InstallKeyPathOccupied { path: String, kind: String },   // kind: "symbolic link" | "directory" | "other"
    InstallKeyUnrecoverable { path: String, backup: String, detail: String },
    InstallKeyBackupMismatch { path: String, backup: String },
    InstallKeyExists { path: String },
    InstallKeyMissingForEncryptedEstate { path: String, backup: String, estate: String },   // create refused: the key directory holds an encrypted estate (R-78)
    InstallKeyDirectoryInUse { path: String, entry: String },   // removal refused: the key directory holds `entry` (R-45)
    PreEncryptionOrphan { recovery: String },   // the canonical estate file is missing and the aside exists (R-93); `recovery` is the aside path, not escaped (SPEC § 4.1, § 12)
    EncryptingPathIsDirectory { path: String },   // migrate refused: a directory is at `<estate>.encrypting`, `<estate>.encrypting-journal`, `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` (SPEC § 5 M-4); `path` is the directory's path, not escaped (SPEC ER-3)
    SqliteVersionBelowFloor { linked: i32, floor: i32 },   // migrate, export_encrypted_copy or verify_encrypted_copy refused: the linked SQLite version number is below SQLITE_VERSION_FLOOR (SPEC § 5.0)
    CipherNotLinked,   // the same three entry points refused: the linked SQLite has no cipher, so PRAGMA cipher_version is empty (SPEC § 5.0)
    CipherInactive { schema: String },   // openRaw, require_cipher_active or export_encrypted_copy refused after keying: PRAGMA <schema>.cipher_status did not return exactly "1", so a write would be plaintext; schema is the name the caller passed, escaped in the message (SPEC § 5.0, § 6, K-333, R-245)
    SqliteInitializeFailed { rc: i32 },   // sqlite_open_v2 refused after the recorded sqlite3_initialize() failed; nothing was opened (SPEC § 5.0, § 6, § 7, K-294)
}
impl fmt::Display for MigrationError
impl std::error::Error for MigrationError

pub type MigrationResult<T> = Result<T, MigrationError>;
```

`CipherInactive` displays the pinned text of SPEC § 5.0, the same as Swift's `description`, with the schema escaped for display (SPEC § 7.1).

`SqliteInitializeFailed { rc }` displays the pinned text of SPEC § 6,
byte-identical to Swift's `sqliteInitializeFailed(rc:)`, including the Swift name
`sqliteOpenV2`. It refuses before any connection is made and propagates unchanged
from `sqlite_open_v2`, `open_raw`, `check_linked_engine` and `encrypted_estate_in`.

`SqliteVersionBelowFloor` and `CipherNotLinked` display the messages pinned in
SPEC § 5.0, the same text as Swift's `description`. For a linked 3.39.4 against
a floor of 3.53.1 (the pinned vector of test F3), the first reads `the linked
SQLite is 3.39.4 (3039004), below 3.53.1 (3053001), the lowest version this
build supports; nothing was read or written`.

### Engine floor

```rust
/// The lowest SQLite this port supports, in SQLITE_VERSION_NUMBER form
/// (X*1_000_000 + Y*1_000 + Z). It is the version of the vendored SQLCipher
/// 4.16.0 that the `sqlcipher` crate links, SQLite 3.53.1 (SPEC § 5.0). It
/// equals Swift's `sqliteVersionFloor` and is a separate constant.
pub const SQLITE_VERSION_FLOOR: i32 = 3_053_001;
```

Not fenced. The internal checks are `pub(crate)`:

```rust
pub(crate) fn check_sqlite_version(linked: i32, floor: i32) -> MigrationResult<()>      // linked < floor: SqliteVersionBelowFloor
pub(crate) fn check_cipher_linked(cipher_version: Option<&str>) -> MigrationResult<()>  // None or "": CipherNotLinked
pub(crate) fn check_linked_engine() -> MigrationResult<()>
pub(crate) fn check_cipher_status(status: Option<&str>, schema: &str) -> MigrationResult<()>   // Some("1") only; any other value, None included, is CipherInactive
#[cfg(test)] pub(crate) fn with_cipher_status_override<T>(status: Option<String>, body: impl FnOnce() -> T) -> T   // test seam; read instead of the live query when set
// rusqlite::version_number(), then PRAGMA cipher_version on a private :memory: connection through sqlite_open_v2, closed at once
// #[cfg(test)] only: a thread_local override of LinkedEngine { version_number, cipher_version },
// set through with_linked_engine_override and read by check_linked_engine in place of the live values
```

`check_linked_engine` returns `sqlite(step: "cipher check", detail:)` when the
private connection cannot be opened or queried, except an initialisation refusal
from `sqlite_open_v2`: `MigrationError::SqliteInitializeFailed { rc }` propagates
unchanged and is not wrapped as a cipher-check error. A NULL or absent row from
`PRAGMA cipher_version` counts as nil. The three entry points call it first,
before any other work (SPEC § 5.0). The floor is the linked version. Both ports
link the vendored SQLCipher 4.16.0 (R-100, R-101), so the two floors are equal,
3_053_001, and each port keeps its own constant, one named place per port. A
change of the linked engine changes the constant and that port's row of
SPEC § 5.0 together, in one edit.

### Encrypted estate scan

Not fenced. The R-78 scan of the key directory (SPEC § 8.6 step 3). It lists the
direct entries only. Its blocking rules and its errors are in SPEC § 8.6 step 3.

```rust
pub fn encrypted_estate_in(directory: &Path) -> MigrationResult<Option<String>>
// None: nothing in `directory` blocks a first key. Some(name): the lowest
// blocking direct entry by raw bytes. A directory that does not exist holds
// nothing. An empty path scans the current directory. Err(MigrationError::InstallKeyUnavailable)
// at `directory` (as given) when the directory exists but cannot be listed, or a
// manifest cannot be read. A manifest SQLite initialisation refusal propagates
// unchanged as MigrationError::SqliteInitializeFailed { rc }, not as
// InstallKeyUnavailable (SPEC § 5.0).
```

### Install key custody

Not fenced (the product path):

```rust
pub const INSTALL_KEY_BYTE_COUNT: usize = 32;
pub const INSTALL_KEY_FILE_NAME: &str = "db.key";
pub const INSTALL_KEY_BACKUP_DIRECTORY_NAME: &str = ".mootx01-key-backup";
pub fn install_key_path(directory: &Path) -> PathBuf

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallKeyBackup {
    Directory(PathBuf),                       // one 0600 record per key directory, in a 0700 folder
                                              // on Windows, owner-only access lists in place of the modes (SPEC § 8.7)
    #[cfg(windows)]
    Registry { subkey: String },              // HKEY_CURRENT_USER\<subkey>, one REG_BINARY value per key directory;
                                              // a subkey created here gets, at creation, an access list naming only the process's
                                              // user; an existing subkey keeps its list (SPEC § 8.7)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallKeyBackupProduct<'a> {
    pub folder_name: &'a str,
    pub registry_segment: &'a str,
}
pub fn install_key_backup_registry_subkey_for(registry_segment: &str) -> MigrationResult<String>
        // All targets: Software\<registry_segment>\InstallKeyBackup. InstallKeyUnavailable at Software\<registry_segment, escaped as in the detail>\InstallKeyBackup when the segment is empty,
        // ".", "..", or has "/", "\" or a scalar of the display escape set; detail: the install key backup registry segment
        // "<segment>" is not a single key name; use a name that is not empty, "." or ".." and has no "/", "\", control or bidi characters
impl InstallKeyBackup {
    pub fn platform_default_for(product: InstallKeyBackupProduct<'_>) -> MigrationResult<InstallKeyBackup>
        // Checks registry_segment, then folder_name. Windows: Registry { subkey: Software\<registry_segment>\InstallKeyBackup }.
        // Elsewhere: platform_default_from_home_in_folder($HOME, folder_name).
    pub fn platform_default() -> MigrationResult<InstallKeyBackup>
        // platform_default_for with moot's product (".mootx01-key-backup", "MOOTx01"); locations unchanged byte for byte
        // ($HOME/.mootx01-key-backup and Software\MOOTx01\InstallKeyBackup).
        // Windows: Registry at Software\MOOTx01\InstallKeyBackup.
        // Elsewhere: Directory($HOME/.mootx01-key-backup); InstallKeyUnavailable when HOME is unset, empty or not an absolute path;
        // the detail quotes HOME with each scalar of the display escape set written \u{lowercase hex} (SPEC § 8.7).
}
#[cfg(not(windows))]
pub fn platform_default_from_home(home: Option<OsString>) -> MigrationResult<InstallKeyBackup>
        // platform_default_from_home_in_folder with INSTALL_KEY_BACKUP_DIRECTORY_NAME
#[cfg(not(windows))]
pub fn platform_default_from_home_in_folder(home: Option<OsString>, folder_name: &str) -> MigrationResult<InstallKeyBackup>
        // Directory($HOME/<folder_name>); folder_name is checked before HOME: InstallKeyUnavailable at $HOME/<folder_name, escaped as in the detail> when it is empty,
        // ".", ".." or has "/", "\" or a scalar of the display escape set (SPEC § 8.3, § 8.7)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKeySource { KeyFile, RestoredFromBackup, RecreatedFromBackup }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKeyRepair { Replaced, Recreated, Unchanged }

#[derive(Clone, PartialEq, Eq)]
pub struct LoadedInstallKey {
    pub key: Vec<u8>,                         // 32 bytes; Debug prints "<32 bytes redacted>"
    pub source: InstallKeySource,
}
impl fmt::Debug for LoadedInstallKey          // redacts the key

pub fn fnv1a64_hex(bytes: &[u8]) -> String   // 16 lowercase hex digits; names backup records

pub fn load_install_key(
    directory: &Path,
    backup: &InstallKeyBackup,
) -> MigrationResult<LoadedInstallKey>        // never creates a key

pub fn read_install_key(directory: &Path) -> MigrationResult<Vec<u8>>
                                             // reads db.key only: no backup argument, never creates, mints or restores a key,
                                             // never reads, writes or creates a backup folder or record, never creates a directory,
                                             // never follows a link; a good key returns its 32 bytes whatever the backup holds (SPEC § 8.5, ruling R-266)

pub fn repair_install_key(
    directory: &Path,
    backup: &InstallKeyBackup,
    key: &[u8],
) -> MigrationResult<InstallKeyRepair>        // explicit restore of this directory's backup key; no new errors;
                                             // wrong-length regular file replaced at 0600 by renaming a staged temp over it,
                                             // absent recreated, equal unchanged, valid differing key refused,
                                             // unreadable regular file refused with InstallKeyUnavailable (SPEC § 8.6b)

pub fn create_install_key(
    directory: &Path,
    backup: &InstallKeyBackup,
) -> MigrationResult<Vec<u8>>                 // the first key only; returns it; refused when the directory holds an encrypted estate (R-78);
                                              // the backup record is published by a hard link, or on unix by a no-replace rename
                                              // where the link is unsupported, and is never overwritten or written in place;
                                              // a folder that supports neither is refused with InstallKeyUnavailable (SPEC § 8.3)

pub fn remove_install_key(
    directory: &Path,
    backup: &InstallKeyBackup,
) -> MigrationResult<()>                      // the key file, then its record, then this directory's staging temps; only when
                                              // the estate is removed and the directory holds nothing else (else InstallKeyDirectoryInUse);
                                              // a staging-temp name holding anything but a regular file refuses with InstallKeyUnavailable
                                              // at that temp, and nothing is deleted (SPEC § 8.6a)

pub fn remove_install_key_backup(
    directory: &Path,
    backup: &InstallKeyBackup,
) -> MigrationResult<()>                      // removes only this directory's backup record and its staging temps

pub fn move_install_key_backup(
    from: &Path,
    to: &Path,
    backup: &InstallKeyBackup,
) -> MigrationResult<()>                      // carries `from`'s record to `to` with the same key

pub fn create_new_owner_only(path: &Path) -> std::io::Result<std::fs::File>
                                              // crate root (estate_encryption::create_new_owner_only); a new file, open for
                                              // writing, that only this process's user can reach from creation. Any entry at
                                              // path fails with AlreadyExists, untouched; a link is never followed.
                                              // unix: O_CREAT|O_EXCL|O_NOFOLLOW at 0600, then fchmod 0600.
                                              // Windows: an access list given at creation naming only this user, inheritance
                                              // off; the folder's volume is checked before the create and the file's after;
                                              // a volume without access lists is Unsupported, "owner-only access list: the
                                              // volume keeps no access lists"; the containing folder's open failing is the OS
                                              // error as is, its raw_os_error kept (2 when the folder itself is missing, 3 when a
                                              // folder above it is missing); another call before the create failing is "owner-only
                                              // access list: <call> failed: <os>"; the create's own error is unprefixed.
                                              // Type-checked only (make check-windows), never run.
                                              // Other targets: Unsupported, "owner-only access list: no owner-only form for
                                              // this platform", nothing created.
                                              // A failure after the create removes the file and returns that error.

pub enum OwnerOnlyTargetError {               // crate root (estate_encryption::OwnerOnlyTargetError), on EVERY
    Missing,                                  // target, so callers unit-test their mapping on any host;
    Redirected,                               // Display and std::error::Error. Display texts:
    NotOwnedByCurrentUser,                    //   Missing: "owner-only access list: the entry does not exist"
    NoAccessLists,                            //   Redirected: "owner-only access list: the path is a link, a
    Io(std::io::Error),                       //     placeholder or a redirected path"
}                                             //   NotOwnedByCurrentUser: "owner-only access list: the entry
                                              //     belongs to another account"
                                              //   NoAccessLists: "owner-only access list: the volume keeps no
                                              //     access lists" (the refusal create_new_owner_only gives on
                                              //     such a volume)
                                              //   Io: the inner error's text, which for a call
                                              //     failure names the call and the OS error; the
                                              //     raw OS code is not kept.
impl From<OwnerOnlyTargetError> for std::io::Error
                                              // kinds: Missing NotFound, Redirected Other, NotOwnedByCurrentUser
                                              // PermissionDenied, NoAccessLists Unsupported, Io its own kind.

#[cfg(windows)]
pub struct OwnerOnlyTarget                    // crate root (estate_encryption::OwnerOnlyTarget), Windows only;
                                              // an EXISTING file or folder, opened and checked (phase 1), then
                                              // given an owner-only access list (phase 2).
impl OwnerOnlyTarget {
    pub fn open(path: &Path) -> Result<OwnerOnlyTarget, OwnerOnlyTargetError>
                                              // path must be absolute (else Io, InvalidInput). Opens the entry
                                              // ONCE without following links (FILE_FLAG_OPEN_REPARSE_POINT |
                                              // FILE_FLAG_BACKUP_SEMANTICS), with READ_CONTROL, WRITE_DAC and
                                              // FILE_READ_ATTRIBUTES, never WRITE_OWNER. A missing entry or folder
                                              // is Missing. Any other failed open is Io, keeping the OS error's
                                              // kind, its text "owner-only access list: CreateFileW failed:
                                              // <os>".
                                              // On that handle it refuses, the first failing check
                                              // winning, in this order:
                                              //   a reparse point: Redirected;
                                              //   a final path (GetFinalPathNameByHandleW) that differs from the
                                              //     named path: Redirected (this catches a junction in a middle
                                              //     component);
                                              //   more than one hard link (nNumberOfLinks, read with
                                              //     GetFileInformationByHandle on the same handle): Redirected
                                              //     (restricting a second name would narrow the file the user
                                              //     keeps elsewhere);
                                              //   a volume that keeps no access lists: NoAccessLists (before the
                                              //     owner: FAT and exFAT keep no owners, so the volume is the
                                              //     refusal that names the cause there);
                                              //   an owner other than the user the process runs as:
                                              //     NotOwnedByCurrentUser.
                                              // A denied open (the rights are checked at open, so another
                                              // account's entry fails here) takes a second, read-only open of the
                                              // same path (READ_CONTROL | FILE_READ_ATTRIBUTES, no-follow, nothing
                                              // written; FILE_READ_ATTRIBUTES alone if READ_CONTROL is denied
                                              // too), which reads what it can (the attributes with the link
                                              // count, the final path, the volume flags and the owner) and refuses with the same checks
                                              // in the same order: a link, placeholder or junction whose own list
                                              // denies the user is Redirected, not an owner refusal. When every
                                              // readable check passes, or the facts cannot be read, the result is
                                              // the denied open's Io (PermissionDenied); an entry gone by the
                                              // second open is Missing.
                                              // Then it builds the owner-only list: a protected list with one
                                              // full-access entry for the token user, inherited by children for a
                                              // folder. It sets no owner.
                                              // Path compare: first the named path is brought to the form
                                              // GetFinalPathNameByHandleW returns, through long_path_form, the
                                              // same prefix the creates use: C:\a\b becomes \\?\C:\a\b,
                                              // \\server\share\a becomes \\?\UNC\server\share\a, and a path
                                              // already starting \\?\ or \\.\ is kept. Then ASCII
                                              // case-insensitive, one trailing backslash ignored except at the
                                              // drive root. Callers pass absolute long-name paths with
                                              // backslashes and no `..`.
    pub fn restrict(self) -> Result<(), OwnerOnlyTargetError>
                                              // on the SAME handle, re-reads the owner just before it writes; an
                                              // owner that is no longer the process user is NotOwnedByCurrentUser
                                              // and nothing is set: it never takes ownership back (S-568 item 1).
                                              // Otherwise writes the list open built with SetSecurityInfo,
                                              // DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION
                                              // only: the access list, never the owner. Open has already proved
                                              // on this handle that the owner is the token user, and an owner
                                              // holds READ_CONTROL and WRITE_DAC by default, so writing the owner
                                              // would add nothing. An OWNER RIGHTS entry that denies the owner
                                              // those rights still refuses, Io (PermissionDenied). A call failure
                                              // is Io, "owner-only access list: <call> failed: <os>".
                                              // A window stays between the re-read and the write, usable only by
                                              // an account the user's own list granted WRITE_OWNER on the entry;
                                              // restrict writes no owner, so it hands the entry to no one.
}
                                              // Callers open and check EVERY target first, then restrict them, so
                                              // a refusal anywhere changes nothing; a link swapped in after open
                                              // changes nothing, because restrict uses the opened handle.
                                              // Ordinary absolute paths compare equal. Fail-closed false
                                              // refusals, reported as Redirected: OneDrive and dedup placeholders
                                              // (reparse points); mapped and subst drives (the final path comes
                                              // back in its UNC or real form); 8.3 short names; `..` segments; a
                                              // non-ASCII case difference between the named and the final path.
                                              // Redirected is a refusal the caller reports with its path and
                                              // reason, never a printed skip, and it includes an entry with more
                                              // than one hard link. A caller may meet one: a key file left with
                                              // two links when a crash stopped the create before it removed its
                                              // `.db.key.create-*` temp is refused until the extra link is
                                              // removed.
                                              // Type-checked only (make check-windows), never run on Windows; the
                                              // check order and long_path_form are unit-tested on every platform
                                              // through pure facts and fake path strings.

#[cfg(windows)]
pub fn current_user_key_owned_by_current_user(subkey: &str) -> std::io::Result<Option<bool>>
                                              // crate root, Windows only. Some(true) when HKEY_CURRENT_USER\subkey's
                                              // owner is the user the process runs as; Some(false) when it is another
                                              // account or the key has no owner; None when the key does not exist.
                                              // Opens the key with READ_CONTROL only and never creates it. A registry
                                              // open failure is its status code; a failure to read the token user or
                                              // the key's owner reads "owner-only access list: <call> failed: <os>"
                                              // (kind Other, no raw OS code).

#[cfg(windows)]
pub fn restrict_current_user_key_to_owner(subkey: &str) -> std::io::Result<()>
                                              // crate root, Windows only. Sets HKEY_CURRENT_USER\subkey's owner to
                                              // the user the process runs as and replaces its access list with one
                                              // entry, KEY_ALL_ACCESS for that user, protected (nothing inherited):
                                              // the owner-only descriptor (`KA`) the backup subkey gets at
                                              // creation, built before the key is opened. Only the owner and the
                                              // access list change; the key's values stay. The key is never created.
                                              // One handle (S-591): the key is opened once, by RegOpenKeyExW with
                                              // REG_OPTION_OPEN_LINK (the key at the final name itself, never the key
                                              // a registry link there names) for READ_CONTROL | WRITE_DAC |
                                              // WRITE_OWNER | KEY_QUERY_VALUE, and every step runs on that key, in
                                              // order: RegQueryValueExW of "SymbolicLinkValue" (a REG_LINK value
                                              // means the key is a link, refused); GetSecurityInfo (SE_REGISTRY_KEY)
                                              // for the owner (another account's key, or one with no owner, refused);
                                              // RegSetKeySecurity (owner, list, protected list). RegCloseKey closes
                                              // the key once, on every path. A refusal, or a failed check, changes
                                              // nothing. A link above the final name is still followed by the open;
                                              // the owner check on the opened key is what refuses another account's
                                              // key reached that way. After the call a process of the same user can
                                              // still change the key (S-547 item 8).
                                              // Errors:
                                              // - descriptor build fails (before the open): kind Other, no raw OS
                                              //   code, "owner-only access list: <call> failed: <os>";
                                              // - RegOpenKeyExW fails: its status as a raw OS error; a missing key
                                              //   is NotFound, raw 2;
                                              // - RegQueryValueExW returns a status other than 0 (value read) or 2
                                              //   (no such value): that status as a raw OS error;
                                              // - the key is a registry link: kind Other, "owner-only access list:
                                              //   HKEY_CURRENT_USER\<subkey> is a registry link";
                                              // - reading the token user or the owner (GetSecurityInfo) fails: kind
                                              //   Other, no raw OS code, "owner-only access list: <call> failed:
                                              //   <os>";
                                              // - another account owns the key, or it has no owner: kind
                                              //   PermissionDenied, "owner-only access list:
                                              //   HKEY_CURRENT_USER\<subkey> belongs to another account";
                                              // - RegSetKeySecurity fails: its status as a raw OS error.
                                              // For a caller moving from an earlier copy (S-590): the entry's rights
                                              // are KEY_ALL_ACCESS, and the descriptor-build and owner-read failures
                                              // carry message text, not a raw OS code. mootx01 reaches both through
                                              // PersistenceKit (R-34). Type-checked only (make check-windows), never
                                              // run; the step order (restrict_open_key) and the link mapping (0 with
                                              // REG_LINK a link, 0 with another type or 2 not a link, else the raw
                                              // error) are unit-tested on every platform.
```

Fenced by the feature `harness-keyfile`:

```rust
#[cfg(feature = "harness-keyfile")]
pub fn load_or_create_install_key(directory: &Path) -> MigrationResult<Vec<u8>>
#[cfg(feature = "harness-keyfile")]
pub fn write_install_key(key: &[u8], directory: &Path) -> MigrationResult<()>
```

Key bytes come from `/dev/urandom` on unix and from `SystemFunction036`
(RtlGenRandom, advapi32) on Windows, through a declaration in the crate. The
crate takes no random-number dependency. Behaviour: SPEC § 8.5 (load and non-writing read), § 8.6
(create), § 8.6a (remove), § 8.6b (repair), § 8.8 (harness pair). Repair
checks the path, then reads and validates this directory's backup exactly
as load does, then checks the key file. Backup absence or unusability is
`InstallKeyUnavailable` at the record (absent detail:
`the backup record is absent`); supplied-key inequality, including length,
is `InstallKeyBackupMismatch`. With a matching backup, a readable regular
file of the wrong length is Replaced at `0600` by renaming a staged temp over
`db.key`, an absent file is Recreated by the same staged, no-replace create as
load's K-6 path (SPEC § 8.2), and an equal file is Unchanged with no write. A readable differing
32-byte file refuses as `InstallKeyBackupMismatch`. A regular file that cannot
be read refuses as `InstallKeyUnavailable` at the key path, detail the key-file
phrase `the key file cannot be read: <os>` (SPEC § 8.7), and writes nothing: its
bytes, mode and inode are unchanged, because it may hold a valid differing key
(ruling R-237). A link, directory or other entry is `InstallKeyPathOccupied`
and untouched (K-3). No new error variant is added.
The rename is atomic on POSIX by construction; no test proves it. The key
directory is fsynced after a successful rename on unix only. On Windows the
temp is created with an owner-only access list (SPEC § 8.6b), and the
publish is `std::fs::rename`, which replaces the existing file and fails if the
destination is a directory; no test exercises that branch. A failed publish
removes the staged temp on a best-effort basis: the error returned is the one
that stopped repair, and a temp whose removal fails is a crash residual that
removal refuses under ruling R-45. The final-`lstat`/rename race and the
platform rule are SPEC § 8.6b (ruling R-79, ruling R-200 and ruling R-237).
Rust repair is unfenced; Swift file repair is fenced by the existing K-8 / H-1 / H-2
custody split.
On Windows the record is
removed with `RegDeleteValueW`; that code has never been compiled (SPEC § 12).

### Raw helpers

```rust
pub fn key_hex(key: &[u8]) -> String
pub fn escaped_for_display(text: &str) -> String     // SPEC § 7.1: backslash doubled; controls, U+2028/2029 and bidi controls as \u{XXXX}
pub fn quoted_for_display(text: &str) -> String      // SPEC § 7.1, R-67: escaped_for_display, each " written \", wrapped in "; one list entry
pub fn is_escaped_scalar(c: char) -> bool            // SPEC § 7.1: membership in the display escape set (U+0000-001F, U+007F-009F, U+061C, U+200E, U+200F, U+2028-2029, U+202A-202E, U+2066-2069); a backslash is not a member (ADR 0267)
pub fn sql_quoted(path: &str) -> String              // '…' with '' escaping; takes &str
pub fn sql_identifier_quoted(name: &str) -> String   // "…" with "" escaping
pub fn open_raw(path: &Path, key: Option<&[u8]>) -> MigrationResult<Connection>   // rusqlite::Connection
pub fn sqlite_open_v2<P: AsRef<Path>>(path: P, flags: rusqlite::OpenFlags) -> MigrationResult<rusqlite::Result<Connection>>   // SPEC § 7: the route every Rust connection open in the zone takes; refuses after a failed first sqlite3_initialize(); after a successful open, disables DQS for DML and DDL before returning (SPEC § 5.0)
pub fn require_cipher_active(conn: &Connection, schema: &str) -> MigrationResult<()>   // SPEC § 5.0: runs PRAGMA <quoted schema>.cipher_status and passes only the exact text "1"; public for callers that key their own connections
pub fn exec(conn: &Connection, sql: &str, step: &str) -> MigrationResult<()>
pub fn remove_database(path: &Path)   // the entry at the path and its -wal, -shm and -journal siblings, best effort; removes only entries that are not directories, unlinks a symlink without following it, and leaves a directory with its contents; the Rust name of removeDatabase(at:)
```

`exec` and the ATTACH of `export_encrypted_copy` report SQLite's message through `sqlite_message`, not the statement: the SQL and the offset are dropped (SPEC § 6, ER-1). When SQLite gives no message, the detail is `unknown sqlite error`.

`sqlite_open_v2` reads the process's first `sqlite3_initialize()` return code,
recorded once in `OnceLock<i32>` through the crate-internal
`sqlite_initialize_result()`, before every open. If the code is not `SQLITE_OK`, it
returns `Err(MigrationError::SqliteInitializeFailed { rc })` and opens nothing.
Otherwise, after the rusqlite open succeeds, it turns off `SQLITE_DBCONFIG_DQS_DML`
and `SQLITE_DBCONFIG_DQS_DDL` on the new connection with rusqlite's `set_db_config`
(`false` for each), reads back the effective value, and fails closed on a setting
still enabled (SPEC § 5.0, § 7). If a configuration call fails, or a setting is still
enabled, it drops the connection and returns the inner `rusqlite::Error::SqliteFailure`
inside outer `Ok`; the outer error stays the initialisation refusal. An ordinary
open failure returns the rusqlite open result unchanged inside outer `Ok`, for
the caller to map. On an outer refusal the caller propagates the error unchanged,
has no connection to close, and does not retry: every later routed open is
refused until the process restarts (SPEC § 5.0, § 7). The pinned Display text
names `sqliteOpenV2` in both ports, byte-identical by rule (SPEC § 6). rusqlite
0.31 does not assert the initialisation rc on SQLite 3.7.0 and later
(`inner_connection.rs:429-461`), which is why this Rust entry point exists
(SPEC § 9 P-10).

Every Rust connection open in EstateEncryption, including `rust/src` tests,
`rust/tests` and `rust/examples/digest.rs`, routes through `sqlite_open_v2`.
Refusals propagate unchanged from `check_linked_engine`, `open_raw` and
`encrypted_estate_in`. The seam is `SqliteInitializeOverride` with
`with_sqlite_initialize_override`, the twin of Swift's
`SQLiteInitializeOverride` / `sqliteInitializeOverride`. In Rust it is
`cfg(test)` in the unit tests. Under the dev-only feature `test-init-seam`
(SPEC § 10, S-84) it is public API at the crate root, with this signature:

```rust
// feature `test-init-seam` only; absent in a default build
pub struct SqliteInitializeOverride
impl SqliteInitializeOverride {
    pub fn new(initialiser: impl Fn() -> i32 + Send + Sync + 'static) -> Self   // the rc the seam reports in place of the recorded one
    pub fn result(&self) -> i32          // runs the initialiser on first read only and caches its return
    pub fn initialiser_runs(&self) -> usize
}
pub fn with_sqlite_initialize_override<T>(seam: std::sync::Arc<SqliteInitializeOverride>, body: impl FnOnce() -> T) -> T
```

`sqlite_open_v2` still reads the production recorded result first. The seam's
result replaces only the refusal decision: a non-`SQLITE_OK` result returns
`Err(MigrationError::SqliteInitializeFailed { rc })` before any open, so
`open_raw` and every open routed through `sqlite_open_v2` refuse typed. The
override is thread-local to the calling thread and is not inherited by spawned
threads. Swift's `@TaskLocal` is inherited by child tasks; that is the port
difference. A drop guard restores the previous override on return, on panic
unwind and on nesting; the process record is never reset. Without the feature,
no override name exists and `sqlite_open_v2` reads no override. The DQS
configuration override stays unit-test-only and is not exposed. Consumers enable
`test-init-seam` only from `[dev-dependencies]`. A build with the feature and
debug assertions off fails to compile with a `compile_error!` naming the feature
(keyed on debug assertions, not on a profile named release). The production
recorded result is read before the override in both ports (SPEC § 10).

`open_raw` takes the raw key bytes, not hex.

`open_raw` refuses a key that is not 32 bytes before the open, with the same step
and detail as Swift: `sqlite` with step `keying` and detail `the key is not a
32-byte raw key`. It creates nothing and runs no SQL. `key_hex` emits only hex,
and the `PRAGMA key` statement carries only the literal that the internal
key-hex helper builds from it, so the statement cannot carry caller text (SPEC
§ 6, ER-1).

A `PRAGMA key` that SQLite refuses throws `sqlite` with step `keying` and detail `<message>; rc=<primary> extended=<extended>`, where the primary is `extended & 0xff`. A non-SQLite error gives `keying failed; rc=unavailable extended=unavailable` (SPEC § 6, ER-1, K-334). After a successful `PRAGMA key`, `open_raw` runs `require_cipher_active(&conn, "main")` before any other statement. If that refuses, the connection is dropped and the error returned, so no page is written (SPEC § 5.0, R-245). A status query that fails throws `sqlite` with step `cipher status`, with the same detail form.

`sql_quoted` takes `&str`. The persistence-kit re-export keeps the
name (`estate_migration`; PERSISTENCEKIT_INTERFACE.md:1760). That document is
outside this zone. It names the re-export without a
signature, so it is not edited here.

### Clone

```rust
pub fn export_encrypted_copy(source: &Path, destination: &Path, key: &[u8]) -> MigrationResult<()>
```

The checks run in this order. The first that fails ends the call, and each runs before the export opens the source or creates or removes anything (SPEC § 5.1):

0. The engine check of SPEC § 5.0 runs first, before anything in this list. It refuses with `MigrationError::SqliteVersionBelowFloor { linked, floor }` when the linked SQLite is below `SQLITE_VERSION_FLOOR`, or with `MigrationError::CipherNotLinked` when the linked build has no cipher. Nothing is read, created or removed.
1. The source must classify as plaintext, else `MigrationError::SourceNotPlaintext`.
2. The key must be 32 bytes, else `MigrationError::Sqlite { step: "keying", detail: "the key is not a 32-byte raw key" }`, the error `open_raw` gives for a bad key. No key bytes reach the error.
3. The destination path must be valid UTF-8, else `MigrationError::Sqlite { step: "attach", detail: "the destination path is not valid UTF-8" }` (Swift paths are `String`s and have no such case); then it must be non-empty, else `MigrationError::Sqlite { step: "attach", detail: "unrecognized token: \"'\"" }`, the text Swift gives for an empty path. An empty name would ATTACH a private temporary database.
4. The destination must not be the source database. It is refused if its resolved path equals the source's resolved path or one of the source's `-wal`, `-shm` or `-journal` siblings, or (on unix) if it shares a device and inode with the source after symbolic links are followed; either way the error is `MigrationError::Sqlite { step: "attach", detail: "the destination is the source database" }`. A resolved path is `std::fs::canonicalize`, or, when that fails, the canonical parent joined with the file name, so a destination that does not exist yet is compared by its parent and name. A destination with no file name (such as `..`), or whose parent does not resolve, is compared by device and inode only.
5. Nothing may exist in the destination family: the destination and its `-wal`, `-shm` and `-journal` siblings, checked in that order without following links (a dangling symbolic link counts). An entry found is refused with `MigrationError::Sqlite { step: "attach", detail: "the destination already exists" }`. A check that fails for any reason other than NotFound is refused with `MigrationError::Sqlite { step: "attach", detail: "the destination could not be checked" }`, except InvalidInput for a path holding a NUL, which counts as absent so that step 8 reports the ATTACH failure (see below).

The export then opens the source (step 6), creates the destination with `create_new` and mode 0644 (step 7), on unix compares the new file's device and inode with the source's and those of its `-wal`, `-shm` and `-journal` (links followed), records which of `-wal`, `-shm` and `-journal` were absent right after that create, and runs the checkpoint, ATTACH, export, the ROWID PASS and DETACH (step 8). A match in that comparison, such as a case variant of an absent source `-wal` on a case-insensitive volume, removes the file just created and is refused with `attach` and `the destination is the source database`; a comparison that cannot run is refused with `the destination could not be checked`; on Windows the comparison passes, as the hard-link comparison of step 4 does. A create that finds an entry, which a file that appeared after step 5 produces, is refused with `attach` and `the destination already exists`, and that file is never removed. Any other create failure is refused with `attach` and `the destination could not be created`. On a later failure step 9 removes the destination it created and each of `-wal`, `-shm` and `-journal` that was absent at the create (SPEC § 5.1 steps 7 to 9).

A destination path holding a NUL is not refused before the source is opened, and step 7 does not create it. SQLite stops at the NUL, so the ATTACH fails at `attach` after the source is opened (step 6) and checkpointed (step 8), with the path up to the NUL quoted in the detail and no key text (SPEC § 5.1, § 12, ER-1). A failed ATTACH otherwise reports SQLite's message, as `exec` does (SPEC § 6, ER-1).

The ROWID PASS runs after `sqlcipher_export()` and before the DETACH, on the same connection, under the step name `rowid`. It rewrites each keyless, index-less rowid table of the copy with its source rowids, so those tables keep the rowids of the source (SPEC § 5.1 step 8, § 10.1). A failure there is `MigrationError::Sqlite { step: "rowid", detail }`, and step 9 removes the destination as for any later failure. The detail is one of the two kinds of the Swift section: SQLite's message for a constraint error the rewrite raises (A3), or `the rewritten rows of <name> differ from the source` with `<name>` quoted for display, as in `MigrationError::Sqlite { step: "rowid", detail: "the rewritten rows of \"af\" differ from the source" }` (A2). The pass sets `ignore_check_constraints` ON for its duration and restores the prior value on every path (A1; SPEC § 5.1 step 8, § 6). The pass stays on this connection and runs before the DETACH: a pass after a DETACH and a re-ATTACH would fire the triggers that the export copied (SPEC § 10.1).

### Verification

Only the three entry points run the engine check of SPEC § 5.0: `migrate`,
`export_encrypted_copy` and `verify_encrypted_copy`. The helpers below do not
run it, so a helper called directly on a file reports what it reads. In
`verify_encrypted_copy` the check runs before either file is opened. Its refusal
is the step 0 refusal of § 5.0, not a verification layer, so it removes nothing:
an existing copy survives it byte for byte (SPEC § 5.2, V-3).

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerificationCounts {
    pub drawers: i64,
    pub kg_facts: i64,
    pub tunnels: i64,
    pub recall_traces: i64,
}
impl fmt::Display for VerificationCounts   // "drawers=… kg_facts=… tunnels=… recall_trace=…"

pub fn verification_counts(path: &Path, key: Option<&[u8]>) -> MigrationResult<VerificationCounts>
pub fn schema_objects(path: &Path, key: Option<&[u8]>) -> MigrationResult<Vec<String>>
pub fn all_table_counts(path: &Path, key: Option<&[u8]>) -> MigrationResult<BTreeMap<String, i64>>
pub fn assert_integrity(path: &Path, key: Option<&[u8]>) -> MigrationResult<()>
pub fn count_rows(conn: &Connection, table: &str) -> MigrationResult<i64>   // table is quoted with sql_identifier_quoted
pub fn verify_encrypted_copy(original: &Path, encrypted_copy: &Path, key: &[u8]) -> MigrationResult<VerificationCounts>
pub fn table_counts_description(counts: &BTreeMap<String, i64>, other: &BTreeMap<String, i64>) -> String   // names sorted by raw bytes, then each quoted for display (SPEC § 7.1, R-67)
```

### Seams

```rust
pub struct DaemonControl {
    pub is_running: Box<dyn Fn() -> bool + Send + Sync>,
    pub stop: Box<dyn Fn() -> bool + Send + Sync>,
    pub start: Box<dyn Fn() -> bool + Send + Sync>,
}
impl DaemonControl {
    pub fn new(is_running: Box<dyn Fn() -> bool + Send + Sync>,
               stop: Box<dyn Fn() -> bool + Send + Sync>,
               start: Box<dyn Fn() -> bool + Send + Sync>) -> Self
    pub fn none() -> Self
}

pub type TrashItem = Box<dyn Fn(&Path) -> std::io::Result<PathBuf> + Send + Sync>;
pub fn retain_original(url: &Path) -> std::io::Result<PathBuf>   // returns url unchanged
pub fn default_trash() -> TrashItem                              // retain_original, every platform
```

The caller supplies the production daemon seam (systemd, launchd or Task
Scheduler). This crate has none.

The SQLite init seam (`SqliteInitializeOverride`, `with_sqlite_initialize_override`)
is not a production seam. It is public only under the dev-only feature
`test-init-seam`, and its signature is under "Raw helpers" above.

The key custody seams below are not production seams either. They are
crate-private in a default build and public at the crate root only under
the test-only feature `test-seams`, for the crate's own integration tests in
`tests/integration/` (SPEC § 10); `write_backup_record_file` and
`create_backup_temp_with`, which no production path calls, are absent from a
default build. Each function but `pin_owner_only`, `stage_temp`,
`close_observed`, `rename_no_replace` and `backup_links_unsupported` takes
the steps a production call does itself as arguments, so a test can make one
fail; those five are the production pieces themselves, so a test can run
them on a real file or pass them as a step:

```rust
pub fn create_new_owner_only_with(
    path: &Path,
    pin: impl FnOnce(&File) -> io::Result<()>,
) -> io::Result<File>
pub fn create_key_file_seamed(
    directory: &Path,
    key: &[u8],
    open_temp: impl FnOnce(&Path) -> io::Result<(PathBuf, File)>,
    pin: impl FnOnce(&File) -> io::Result<()>,
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<()>
pub fn repair_install_key_seamed(
    directory: &Path,
    backup: &InstallKeyBackup,
    key: &[u8],
    pin: impl FnOnce(&File) -> io::Result<()>,
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<InstallKeyRepair>
pub fn ensure_backup_folder_with<'p>(
    folder: &'p Path,
    create_dir: impl FnOnce(&'p Path) -> io::Result<()>,
) -> MigrationResult<()>
pub fn check_backup_folder_with(
    folder: &Path,
    access: impl FnOnce(&Path, &Metadata) -> Result<(), String>,
) -> MigrationResult<bool>
pub fn write_backup_record_seamed(
    backup: &InstallKeyBackup,
    record_name: &str,
    directory_path: &str,
    key: &[u8],
    create_temp: impl FnMut(&Path) -> io::Result<File>,
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<()>
pub fn write_backup_record_with(           // write_backup_record_seamed with the production temp create
    backup: &InstallKeyBackup,
    record_name: &str,
    directory_path: &str,
    key: &[u8],
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<()>
pub fn write_backup_record_file(           // the record's file write, production temp create
    folder: &Path,
    record_name: &str,
    bytes: &[u8],
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
    rename: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> Result<(), BackupFileError>
pub fn create_backup_temp_with(            // the backup temp's create, suffix source injected
    folder: &Path,
    record_name: &str,
    fill_suffix: impl FnMut(&mut [u8; 8]) -> io::Result<()>,
) -> Result<(PathBuf, File), BackupFileError>
pub fn repair_install_key_with(            // repair with the production pin
    directory: &Path,
    backup: &InstallKeyBackup,
    key: &[u8],
    stage: impl FnOnce(File, &[u8]) -> io::Result<()>,
    publish: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> MigrationResult<InstallKeyRepair>
pub fn stage_temp_with(                    // write, fsync, then `close`; the first error wins
    file: File,
    bytes: &[u8],
    close: impl FnOnce(File) -> io::Result<()>,
) -> io::Result<()>
pub fn stage_temp(file: File, bytes: &[u8]) -> io::Result<()>   // stage_temp_with with close_observed
pub fn close_observed(file: File) -> io::Result<()>              // close(2)'s result; Ok off unix
pub fn rename_no_replace(from: &Path, to: &Path) -> io::Result<()>   // off unix: Unsupported, touches nothing
pub fn backup_links_unsupported(os: impl Display) -> String      // unix only: the NoAtomicPublish phrase (SPEC § 8.3)
pub fn pin_owner_only(file: &File) -> io::Result<()>
pub const BACKUP_TEMP_ATTEMPTS: u32 = 8;   // attempts at a free backup-record temp name

// unix only: the platform ABI errno values the link-unsupported and
// rename-unsupported refusals compare, for tests to inject
pub const EPERM: i32;        // 1
pub const EXDEV: i32;        // 18
pub const ENOTSUP: i32;      // 45 on Darwin, 95 on Linux
pub const EOPNOTSUPP: i32;   // 102 on Darwin, 95 on Linux
pub const EINVAL: i32;       // 22
pub const ENOSYS: i32;       // 78 on Darwin, 38 on Linux

#[derive(Debug)]
pub enum BackupFileError {
    Exists,                         // an entry at the record name, or every temp name taken
    NoAtomicPublish(io::Error),     // unix only: neither a hard link nor a no-replace rename; the rename's error.
                                    // The no-replace rename route runs only on unix; Windows never builds this variant
    Io(io::Error),
}
```

### Swap and migration

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapOutcome {
    pub daemon_was_running: bool,
    pub daemon_restarted: bool,
    pub trashed_original_url: Option<PathBuf>,
    pub untrashed_original_path: Option<String>,
    pub siblings: Vec<SiblingOutcome>,           // one per moved -wal / -shm (SPEC S-2a)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiblingOutcome {
    pub suffix: String,                          // "-wal" or "-shm"
    pub trashed_url: Option<PathBuf>,
    pub untrashed_path: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwapFiles {
    pub trashed_original_url: Option<PathBuf>,
    pub untrashed_original_path: Option<String>,
    pub siblings: Vec<SiblingOutcome>,
}

// Outcome-returning form (SPEC § 5.3 step 4). migrate calls this one.
pub fn swap_in_encrypted_copy_reporting(
    original: &Path,
    encrypted_copy: &Path,
    trash: &TrashItem,
) -> MigrationResult<SwapFiles>

pub fn migrate(
    estate_path: &Path,
    key: &[u8],
    daemon: &DaemonControl,
    trash: &TrashItem,
) -> MigrationResult<(VerificationCounts, SwapOutcome)>
```

`migrate` runs the engine check of SPEC § 5.0 first, and refuses there with `MigrationError::SqliteVersionBelowFloor { linked, floor }` or `MigrationError::CipherNotLinked`. Its next refusal, before it removes or stops anything, is a directory at `<estate>.encrypting`, then one at `<estate>.encrypting-journal`, then one at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm`, the first found in that order. Each returns `Err(MigrationError::EncryptingPathIsDirectory { path })` (SPEC § 5 M-4). On either refusal nothing is removed or created, the daemon is not queried, stopped or started, and the estate file's bytes are unchanged. `migrate` calls the export and the verification, so the engine check runs three times in one call; the result is the same each time.

`swap_in_encrypted_copy_reporting` does not run that check, so a directory at a swap name reaches the swap. A directory at `<estate>.pre-encryption` makes the step 2 link fail. A directory at `<estate>.pre-encryption-wal` or `-shm` is refused at step 1 whether or not the original has that sibling, before anything there is removed or moved, with the cause `could not clear {sidelined}: it is a directory` (SPEC § 5.3 step 1, R-243). Either way the call returns `Err(MigrationError::SwapFailed { detail })` with the original at the canonical path and the directory and its contents kept (SPEC § 5.3, S-1). A regular file or symbolic link at a sidelined name is unlinked, never followed, and the swap goes on. A directory at the original's own `-wal` or `-shm` is a sibling: it is moved to the sidelined name and handed to the trash seam, `siblings` reports it, and neither the swap nor either default seam removes it (SPEC § 5.3 step 1).

### Examples (conformance tools)

| Example | Usage | Output |
|---|---|---|
| `convert` (Rust example) | `convert <source> <dest> <key-hex>` | Runs `export_encrypted_copy`, then prints the destination's `VerificationCounts`. The key is exactly 64 ASCII hex digits, either case. A malformed key is refused before the source is opened or the destination created: exit 2, with a fixed stderr line that does not repeat the argument. Exit 2 also on a usage error. Exit 1 when the export fails, or when the count after a successful export fails; the error's text goes to stderr. When the count fails after a successful export, the destination that the export created is removed with `remove_database`: the destination and its `-wal`, `-shm` and `-journal`, never a directory, and never through a link. The source is not touched, and an export failure is unchanged. |
| `EstateEncryptionConvert` (Swift executable, `Examples/EstateEncryptionConvert`) | `convert <source> <dest> <key-hex>` and `convert --verify <db> <key-hex>` | The first form runs `exportEncryptedCopy`, then prints `verificationCounts` of the destination, as the Rust `convert` does. The key is checked first in both forms, with the same fixed stderr line and exit 2, before any file is touched. Exit 2 on a usage error (any argument count other than three). Exit 1 when the export or the count fails; the error's text goes to stderr. When the count fails after a successful export, the destination that the export created is removed with `removeDatabase(at:)`: the destination and its `-wal`, `-shm` and `-journal`, never a directory, and never through a link. The source is not touched. `--verify` checks that `<db>` is an existing regular file before any open, because SQLite would create a missing file: a path that is not one exits 1 with the fixed line `convert: --verify needs an existing database file`, and nothing is created. Otherwise it opens the estate with the key and prints the counts (exit 0); a wrong key or a plaintext file exits 1. Verify does not change the database's content. The target is an executable only: no product exports it. |
| `digest` | `digest <db> [key-hex]` | Four kinds of line, in order: `SCHEMA objects=<n> digest=<16 hex>`; one `<table> rows=<n> digest=<16 hex>` per table, where `<table>` is the name escaped for display (SPEC § 7.1); `SEQUENCE entries=<n> digest=<16 hex>` or `SEQUENCE absent digest=<16 hex>`; then `TOTAL tables=<n> digest=<16 hex>`. The digest is the 64-bit FNV-1a digest defined in SPEC § 10.1 (R-76). Each value folds a tag for its SQLite storage class (INTEGER, REAL, TEXT, BLOB or NULL) and its payload; a rowid folds before its columns, with 0x1d after it, then 0x1f after each column and 0x1e after each row. Rows are read with `ORDER BY` the rowid, or for a WITHOUT ROWID table the key columns of its primary-key index with that index's collation and direction, so the order does not depend on SQLite's scan. The schema digest folds each `sqlite_master` definition and the sequence digest folds `sqlite_sequence`. Tables are listed by name with the known internal reserved tables removed, not by a `LIKE` pattern, so a user table such as `sqlite1` is folded. A known internal table is `sqlite_sequence`, `sqlite_stat1` or `sqlite_stat4` whose `tbl_name` is its name and whose sql is exactly the text SQLite writes for it (SPEC § 10.1 Canonical definitions). Any other object whose name begins `sqlite_` (ASCII case-insensitive) fails the digest, except an `sqlite_autoindex_` index with NULL sql; so does one of those three tables declared any other way, and `sqlite_stat2` and `sqlite_stat3`. The rows of a canonical `sqlite_stat1` or `sqlite_stat4` are not folded. Every statement reads the `main` schema. TOTAL folds each table's raw name, not its escaped form. The digest is Rust-only by design. Missing arguments print usage and exit 2. Key hex that is not exactly 64 ASCII hex digits (either case) prints a fixed message that does not repeat the argument and exits 2. An open or query error, a `sqlite_master` row whose type or name is not stored as TEXT or whose type is not exactly `table`, `index`, `view` or `trigger`, a reserved-name object that is not a known internal object, a table whose name is not valid UTF-8, or a table with no usable rowid alias panics. |

---

## Swift/Rust concordance

| Swift | Rust | Note |
|---|---|---|
| `EstateEncryptionMigrator.<member>` | crate-root `<member>` | namespace vs module |
| `throws` | `MigrationResult<T>` | |
| `MigrationError.sqlite(step:detail:)` | `MigrationError::Sqlite { step, detail }` | same for every case; `sqlite` text is display-escaped in both ports (SPEC § 7.1) |
| `plaintextSQLiteMagic` | `PLAINTEXT_SQLITE_MAGIC` | |
| `sqlIdentifierQuoted(_:)` | `sql_identifier_quoted` | |
| `escapedForDisplay(_:)` | `escaped_for_display` | the same escape set and `\u{XXXX}` form, applied once when an error is built or a name is formatted (SPEC § 7.1) |
| `quotedForDisplay(_:)` | `quoted_for_display` | one list entry: `escapedForDisplay`, each `"` written `\"`, wrapped in `"` (SPEC § 7.1, R-67) |
| `isEscapedInDisplay(_:)` | `is_escaped_scalar` | membership in the display escape set (SPEC § 7.1, ADR 0267); Swift takes a `Unicode.Scalar`, Rust a `char` |
| `sqlQuoted(_:)` | `sql_quoted(&str)` | Swift takes a `String`; Rust takes `&str`. The Rust export refuses a non-UTF-8 or empty destination (SPEC § 5.1) |
| `detectEstateFileState(at:)` | `detect_estate_file_state` | |
| `EstateFileState.empty` | `EstateFileState::Empty` | zero-length regular file with one link at the path itself (SPEC C-3; the link count is checked on unix only); same for every case |
| `installKeyByteCount` / `installKeyFileName` | `INSTALL_KEY_BYTE_COUNT` / `INSTALL_KEY_FILE_NAME` | |
| `installKeyURL(inDirectory:)` | `install_key_path` | |
| `encryptedEstate(in:)` | `encrypted_estate_in` | the R-78 directory scan (SPEC § 8.6 step 3): `throws` / `MigrationResult<Option<String>>`; Swift takes a `URL`, Rust a `&Path`; both scan an empty path as the current directory and treat a missing directory as holding nothing |
| `MigrationError.installKeyPathOccupied(path:kind:)` | `MigrationError::InstallKeyPathOccupied { path, kind }` | same for the other install key cases |
| `MigrationError.installKeyDirectoryInUse(path:entry:)` | `MigrationError::InstallKeyDirectoryInUse { path, entry }` | `entry` is a bare file name, the lowest by the raw bytes of the names in both ports; Rust reports it lossily from the OS name; not escaped for display in either port (SPEC § 12) |
| `MigrationError.installKeyMissingForEncryptedEstate(path:backup:estate:)` | `MigrationError::InstallKeyMissingForEncryptedEstate { path, backup, estate }` | `estate` is a bare file name, the lowest by the raw bytes of the names in both ports (SPEC § 8.6, step 3); Rust reports it lossily from the OS name; not escaped for display in either port (SPEC § 12) |
| `checkPreEncryptionOrphan(at:)` | `check_pre_encryption_orphan(path)` | R-93 (SPEC § 4.1); `throws` / `MigrationResult<()>`; read-only in both ports |
| `EstateEncryptionMigrator.preEncryptionAsidePath(for:)` | `pre_encryption_aside(path)` | the aside the guard probes (SPEC § 4.1, ADR 0102); Swift takes the path text and returns `String?`, Rust takes a `&Path` and returns `Option<PathBuf>`; touches no file |
| `EstateEncryptionMigrator.preEncryptionAsideFiles(for:)` | `pre_encryption_aside_files(path)` | the aside with its `-wal` and `-shm` siblings (SPEC § 4.1, ADR 0116); Swift returns `PreEncryptionAsideFiles?` of `String`s, Rust `Option<PreEncryptionAsideFiles>` of `PathBuf`s; none exactly when the aside builder gives none; touches no file |
| `MigrationError.preEncryptionOrphan(recovery:)` | `MigrationError::PreEncryptionOrphan { recovery }` | `recovery` is the aside path text; not escaped for display in either port (SPEC § 12) |
| `MigrationError.encryptingPathIsDirectory(path:)` | `MigrationError::EncryptingPathIsDirectory { path }` | `path` is the directory's path text; not escaped for display in either port (SPEC § 5 M-4, ER-3) |
| `MigrationError.sqliteVersionBelowFloor(linked:floor:)` | `MigrationError::SqliteVersionBelowFloor { linked, floor }` | both integers in `SQLITE_VERSION_NUMBER` form; the message is the pinned text of SPEC § 5.0 in both ports |
| `MigrationError.cipherNotLinked` | `MigrationError::CipherNotLinked` | the linked build has no cipher; the message is the pinned text of SPEC § 5.0 in both ports |
| `MigrationError.cipherInactive(schema:)` | `MigrationError::CipherInactive { schema }` | the keyed open or export refused after keying: `PRAGMA <schema>.cipher_status` did not return exactly `1`; the message is the pinned text of SPEC § 5.0 in both ports, with the schema escaped for display |
| `requireCipherActive(_:schema:)` | `require_cipher_active(conn, schema)` | the public check after keying (SPEC § 5.0): both ports pass only the text `1` and refuse with the case above |
| `sqliteOpenV2(_:_:_:_:)` | `sqlite_open_v2<P: AsRef<Path>>(path, flags)` | both read the process's first recorded `sqlite3_initialize()` rc before every routed open and refuse before making a handle or connection if it is not `SQLITE_OK` (SPEC § 7, § 9 P-10). Swift returns the `sqlite3_open_v2` rc; Rust returns the rusqlite open result inside outer `Ok`; a failed open's `SqliteFailure` keeps its message, with its extended code reduced to the primary code (`code & 0xff`), so it matches Swift. A failure from the DQS configuration step after a successful open is returned unchanged. An initialisation refusal propagates unchanged. After a successful open, both ports disable DQS for DML and DDL before returning the connection (SPEC § 5.0). A configuration failure closes the connection and returns no handle: Swift returns the failed call's non-OK code, or `SQLITE_ERROR` when a setting still reads enabled, and Rust returns the inner `rusqlite::Error::SqliteFailure` in outer `Ok`. |
| `MigrationError.sqliteInitializeFailed(rc:)` | `MigrationError::SqliteInitializeFailed { rc: i32 }` | the same refusal in both ports. The pinned text names `sqliteOpenV2` in both, byte-identical by rule (SPEC § 6); nothing was opened and every later routed open is refused until the process restarts. |
| `EstateEncryptionMigrator.sqliteVersionFloor` | `SQLITE_VERSION_FLOOR` (crate root) | the floor, `3_053_001` in both ports, each port's own constant (SPEC § 5.0); each port's own linked version, the same vendored SQLCipher 4.16.0 on SQLite 3.53.1 |
| `checkLinkedEngine()` (internal) | `check_linked_engine()` (`pub(crate)`) | the engine check of SPEC § 5.0, version then cipher; run first by `migrate`, `exportEncryptedCopy` and `verifyEncryptedCopy` in both ports |
| `removeDatabase(at:)` | `remove_database(path)` | removes the entry at the path and its `-wal`, `-shm` and `-journal` siblings, best effort; only entries that are not directories, and a symbolic link is unlinked, never followed (SPEC § 7) |
| `InstallKeyBackup.directory(URL)` | `InstallKeyBackup::Directory(PathBuf)` | |
| — | `InstallKeyBackup::Registry { subkey }` | Rust, `cfg(windows)` only |
| `InstallKeyBackup.platformDefault()` | `InstallKeyBackup::platform_default()` | Swift is always the directory form; both ports write each scalar of the display escape set in the relative-`HOME` detail as `\u{lowercase hex}` (SPEC § 8.7) |
| `InstallKeyBackup.platformDefault(home:)` | `platform_default_from_home(home)` | Rust not on Windows |
| `InstallKeyBackup.platformDefault(home:folderName:)` | `platform_default_from_home_in_folder(home, folder_name)` | Rust not on Windows; both ports refuse a folder name that is not a single folder name, with the same text, before checking `HOME` (SPEC § 8.3, § 8.7) |
| `InstallKeyBackupProduct(folderName:registrySegment:)` | `InstallKeyBackupProduct { folder_name, registry_segment }` | the product identity: both values given, neither derived from the other |
| `InstallKeyBackup.platformDefault(home:product:)` | `InstallKeyBackup::platform_default_for(product)` | Swift takes `HOME` as a value, Rust on non-Windows builds reads `$HOME`, on Windows it takes the registry branch and does not read it; Swift has no registry branch and checks the segment the same way |
| — | `install_key_backup_registry_subkey_for(registry_segment)` | Rust only, all targets |
| `installKeyBackupFolderName` (internal) | `INSTALL_KEY_BACKUP_DIRECTORY_NAME` (public) | |
| — | `create_new_owner_only(path)` | Rust only; the owner-only new-file create, which the backup-record temp uses (S-564) |
| — | `OwnerOnlyTargetError` (`Missing`, `Redirected`, `NotOwnedByCurrentUser`, `NoAccessLists`, `Io`) | Rust only, on every target; none in Swift, which has no Windows target. `NoAccessLists` is the same refusal text as `create_new_owner_only` on a volume without access lists |
| — | `OwnerOnlyTarget::open(path)` / `restrict(self)` | Rust only, `cfg(windows)`; none in Swift, which has no Windows target. Opens and checks an existing entry once, then, after re-reading that the owner is still the process user (else `NotOwnedByCurrentUser`, nothing set), sets its owner-only access list (never the owner) through the same handle |
| — | `current_user_key_owned_by_current_user(subkey)` | Rust only, `cfg(windows)`; none in Swift, which has no Windows target. `Some(true)` when `HKEY_CURRENT_USER\subkey`'s owner is the process user, `Some(false)` for another account or no owner, `None` when the key does not exist; opened with `READ_CONTROL` only, never created (S-590) |
| — | `restrict_current_user_key_to_owner(subkey)` | Rust only, `cfg(windows)`; none in Swift, which has no Windows target. Sets the key's owner to the process user and its access list to one protected `KEY_ALL_ACCESS` entry for that user (`KA`), on one handle opened once with `REG_OPTION_OPEN_LINK`: refuses a registry link (`Other`) and another account's key (`PermissionDenied`) with nothing changed; never created, values kept (S-570, S-590, S-591) |
| `InstallKeySource.keyFile` / `.restoredFromBackup` / `.recreatedFromBackup` | `InstallKeySource::KeyFile` / `RestoredFromBackup` / `RecreatedFromBackup` | |
| `LoadedInstallKey(key:source:)` | `LoadedInstallKey { key, source }` | redaction: Swift `description`, Rust `Debug` |
| `loadInstallKey(inDirectory:backup:)` | `load_install_key(directory, &backup)` | load leaves an unusable regular file as found; repair is explicit and replaces only a wrong-length file (SPEC § 8.6b) |
| `readInstallKey(inDirectory:)` | `read_install_key(directory)` | the non-writing read: no backup argument, no backup record or folder, no create, no link followed; the same lstat classification and phrases as load (SPEC § 8.5, ruling R-266). Swift is fenced, Rust is not (SPEC H-1, H-2) |
| `InstallKeyRepair.replaced` / `.recreated` / `.unchanged` | `InstallKeyRepair::Replaced` / `Recreated` / `Unchanged` | successful repair outcomes; Swift `Equatable, Sendable`, Rust `Debug, Clone, Copy, PartialEq, Eq`; same custody fence as the call (SPEC K-8, H-1, H-2) |
| `repairInstallKey(_:inDirectory:backup:)` | `repair_install_key(directory, &backup, key)` | second K-2 exception, restoring only this directory's backup key over a wrong-length file; a key file it cannot read is refused with `installKeyUnavailable` / `InstallKeyUnavailable` and left untouched; Rust product path unfenced, Swift file custody fenced (SPEC § 8.6b, K-8, H-1, H-2, ruling R-79, ruling R-200 and ruling R-237) |
| `createInstallKey(inDirectory:backup:)` | `create_install_key(directory, &backup)` | Swift `@discardableResult`; both ports publish the backup record by a hard link and, when the link fails with `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`, by a no-replace rename of the staged temp (`renamex_np` with `RENAME_EXCL` on macOS and iOS; Rust on Linux `renameat2` with `RENAME_NOREPLACE`; Rust: unix only; on Windows the Rust port gives a folder that holds neither the link's own error, `installKeyUnavailable` with `write the key backup: <os>`, and the refusal phrase is unix only); neither overwrites a record or writes one in place, and a folder that supports neither is refused with `installKeyUnavailable` and the pinned phrase `the key backup folder can hold neither a hard link nor a no-replace rename, which the atomic backup write needs: <os>`, leaving the key file for the next load to retry (SPEC § 8.3, § 8.6) |
| `removeInstallKey(inDirectory:backup:)` | `remove_install_key(directory, &backup)` | the removal exception to K-2 (ruling R-33), beside repair (ruling R-79 and ruling R-200); only when the estate is removed; a staging-temp name that holds anything but a regular file refuses in both ports with nothing deleted (SPEC § 8.6a) |
| `removeInstallKeyBackup(inDirectory:backup:)` | `remove_install_key_backup(directory, &backup)` | removes only this directory's backup record and its staging temps, after the § 8.6a step-3 checks; never touches `db.key` or the key directory; another directory's record is kept; absent is success and creates nothing (SPEC § 8.6d) |
| `moveInstallKeyBackup(fromDirectory:toDirectory:backup:)` | `move_install_key_backup(from, to, &backup)` | carries `from`'s record to `to` with the same key: publishes `to`'s record (never overwriting), then removes `from`'s record and staging temps; same folded path is a no-op; `to` already holding the same key succeeds; a different key is `installKeyExists` / `InstallKeyExists` at `to`'s record; a foreign record at either end is `installKeyUnavailable` / `InstallKeyUnavailable` with the record-foreign phrase, nothing changed; absent `from` record is success: nothing is written, and `from`'s staging temps are removed, as remove does (SPEC § 8.6d) |
| `loadOrCreateInstallKey(inDirectory:)` | `load_or_create_install_key(directory)` | harness |
| `writeInstallKey(_:inDirectory:)` | `write_install_key(key, directory)` | harness |
| `fnv1a64Hex(_:)` (internal) | `fnv1a64_hex` (public) | |
| `installKeyBackupRecordName(forDirectory:)` (internal) | none in the public API (a test-only helper) | |
| `SystemRandomNumberGenerator` | `/dev/urandom`, `SystemFunction036` | |
| `#if MOOTX01_HARNESS_KEYFILE` | `#[cfg(feature = "harness-keyfile")]` | different extent, see "Compile conditions" |
| `openRaw(path:keyHex:)` (hex string) | `open_raw(path, key)` (raw bytes) | key form differs; both key as `x'<hex>'`, and both refuse a key of the wrong form before the open, as do both exports (ER-1, SPEC § 5.1 step 2) |
| `OpaquePointer` | `rusqlite::Connection` | |
| `URL`, `atPath: String` | `&Path`, `PathBuf` | |
| `Int` counts, `[TableName: Int]` | `i64` counts, `BTreeMap<String, i64>` | |
| `TableName` (byte equality, hash and order) | `String` keys in `BTreeMap`, byte-ordered | no Rust twin type; `String` already compares bytes |
| `VerificationCounts.kgFacts` / `.recallTraces` | `.kg_facts` / `.recall_traces` | |
| `DaemonControl.init` / `.none` | `DaemonControl::new` / `::none()` | |
| `static var defaultTrash` | `fn default_trash()` | Swift: system Trash on macOS |
| `systemTrash` (macOS) | — | |
| `retainOriginal` | `retain_original` | |
| `swapInEncryptedCopyReporting(original:encryptedCopy:trash:)` | `swap_in_encrypted_copy_reporting(original, encrypted_copy, &trash)` | returns `SwapFiles`; what `migrate` calls; Swift `trash` defaults; Rust passes it |
| `SwapFiles` | `SwapFiles` | same fields; Swift `Sendable, Equatable`, Rust `Debug, Clone, PartialEq, Eq` |
| `SiblingOutcome` | `SiblingOutcome` | same fields; `suffix` is `"-wal"` or `"-shm"`; `URL?` / `PathBuf?` and `String?` / `Option<String>` |
| `SwapOutcome.siblings` | `SwapOutcome.siblings` | `[SiblingOutcome]` / `Vec<SiblingOutcome>`; Swift `SwapOutcome` is `Equatable` as well |
| `migrate(estateURL:key:daemon:trash:)` | `migrate(estate_path, key, &daemon, &trash)` | as above |
| `EstateEncryptionConvert` (Swift executable target) | `examples/convert` | The Swift twin of the Rust convert, with the `--verify` mode (Examples above). `examples/digest` has no Swift twin: the digest is Rust-only by design (SPEC § 10.1, R-76). |

---

## Compile conditions

| Symbol | Swift | Rust |
|---|---|---|
| `MigrationError` install key cases, key constants, `installKeyURL` / `install_key_path` | always | always |
| `encryptedEstate(in:)` / `encrypted_estate_in` | always | always |
| `checkPreEncryptionOrphan(at:)` / `check_pre_encryption_orphan` | always | always |
| `preEncryptionAsidePath(for:)` / `pre_encryption_aside` | always | always |
| `preEncryptionAsideFiles(for:)`, `PreEncryptionAsideFiles` / `pre_encryption_aside_files`, `PreEncryptionAsideFiles` | always | always |
| `InstallKeyBackup`, `InstallKeySource`, `LoadedInstallKey`, `InstallKeyRepair`, `loadInstallKey`, `readInstallKey`, `createInstallKey`, `repairInstallKey`, `removeInstallKey`, `removeInstallKeyBackup`, `moveInstallKeyBackup` (Rust snake_case twins; `read_install_key` is the Rust twin of `readInstallKey`) | `MOOTX01_HARNESS_KEYFILE` only (SPEC K-8, H-1) | always (SPEC H-2; `read_install_key` is always compiled) |
| `fnv1a64_hex`, `INSTALL_KEY_BACKUP_*` | internal or absent | always |
| `loadOrCreateInstallKey`, `writeInstallKey` | `MOOTX01_HARNESS_KEYFILE` only | feature `harness-keyfile` only |
| `OwnerOnlyTargetError` | absent: Swift has no Windows target | always |
| `OwnerOnlyTarget` | absent: Swift has no Windows target | `cfg(windows)` only |
| `current_user_key_owned_by_current_user` | absent: Swift has no Windows target | `cfg(windows)` only |
| `restrict_current_user_key_to_owner` | absent: Swift has no Windows target | `cfg(windows)` only |
| `ee_sqlite_disable_dqs` (the C shim over `sqlite3_db_config`, in the package-private target `EstateEncryptionSQLiteConfig`; not a product, no application-facing API; SPEC § 5.0, § 7) | always, linked into `EstateEncryption` (no flag) | not present; the Rust port calls rusqlite's `set_db_config`, always compiled |
| `SqliteInitializeOverride`, `with_sqlite_initialize_override` (the init seam; SPEC § 10, S-84) | `SQLiteInitializeOverride` internal, always compiled, `@TaskLocal`; not public API | `cfg(test)` in unit tests; public at the crate root only under feature `test-init-seam` (dev-only) |
| `create_new_owner_only_with`, `create_key_file_seamed`, `repair_install_key_seamed`, `ensure_backup_folder_with`, `check_backup_folder_with`, `write_backup_record_seamed`, `write_backup_record_with`, `repair_install_key_with`, `stage_temp_with`, `stage_temp`, `close_observed`, `rename_no_replace`, `backup_links_unsupported`, `pin_owner_only`, `BackupFileError`, `BACKUP_TEMP_ATTEMPTS` (the key custody seams; SPEC § 10) | internal twins under `MOOTX01_HARNESS_KEYFILE`, reached by `@testable import`: `createKeyFile(_:inDirectory:fill:publish:)` (`create_key_file_seamed`), `repairInstallKey(_:inDirectory:backup:fill:publish:)` (`repair_install_key_seamed`, `repair_install_key_with`), `writeBackupRecord(_:for:backup:fill:publish:renameNoReplace:tempSuffix:)` (`write_backup_record_seamed`, `write_backup_record_with`), `fillTemp(_:_:close:)` (`stage_temp`, `stage_temp_with`; its default `close:` is `close_observed`), `ensureBackupFolder(_:makeDirectory:)` (`ensure_backup_folder_with`; `makeDirectory` takes the path and mode `0700` and returns 0 or the errno, and its default is `mkdir`), `InstallKeyPhrase.backupLinksUnsupported` (`backup_links_unsupported`), `BackupFileOutcome` (`BackupFileError`); `renameExclusive` (`rename_no_replace`) is private. No twin: `create_new_owner_only_with`, `check_backup_folder_with`, `pin_owner_only`, `BACKUP_TEMP_ATTEMPTS` | crate-private in a default build; public at the crate root only under feature `test-seams` (test-only); in Rust, `backup_links_unsupported` and the `NoAtomicPublish` variant exist only on unix |
| `write_backup_record_file`, `create_backup_temp_with` (key custody seams no production path calls; SPEC § 10) | `writeBackupRecordFile(_:inFolder:recordName:fill:publish:renameNoReplace:tempSuffix:)`, internal under `MOOTX01_HARNESS_KEYFILE`, twins `write_backup_record_file`; its `tempSuffix:` is the twin of `create_backup_temp_with` | absent from a default build; public at the crate root only under feature `test-seams` (test-only) |
| `EPERM`, `EXDEV`, `ENOTSUP`, `EOPNOTSUPP`, `EINVAL`, `ENOSYS` (the errno values the link-unsupported and rename-unsupported refusals compare) | no seam: Swift compares the Darwin/Glibc constants | `cfg(unix)` only; crate-private in a default build; public at the crate root only under feature `test-seams` (test-only) |

The Swift product key on macOS is in the Keychain, owned by PersistenceKit's
`KeychainKeyStore`, which has no unusable-file state. The Swift file custody
is not the product key path, which is why it all sits behind the flag,
including `repairInstallKey`, `InstallKeyRepair` and `readInstallKey`. The
Swift read is harness-fenced by intent because Swift product custody is the
Keychain; PersistenceKit Swift does not call it. Rust `read_install_key` and
repair are unfenced, as load, create and remove already are; the file semantics agree across
ports (SPEC K-8, H-1, H-2; ruling R-79 and ruling R-200). Ruling R-211 registers
that fence beside K-8, H-1 and H-2. No shipping target defines
`MOOTX01_HARNESS_KEYFILE`, and no in-repo crate enables this crate's
harness-keyfile (the `mootx01` and GeniusLocusKit features of that name do
not forward to it).

The Swift package trait `HarnessKeyfile` defines `MOOTX01_HARNESS_KEYFILE` on the library, the test-support target and both test targets. Its default trait set is empty, and no shipping target or in-repo dependent enables it; the default build is unchanged.

The Rust feature `test-init-seam` is dev-only. A consumer enables it from
`[dev-dependencies]` only, and no production target enables it. It makes the
test-only init seam public at the crate root (SPEC § 10, S-84). With the feature
and debug assertions off (the release profile by default), the crate fails to
compile with a `compile_error!` naming the feature; the guard keys on debug
assertions, not on a profile named release. The Swift seam is internal in every
build and adds no public symbol.

The Rust feature `test-seams` is test-only, and it is the crate's general
test-seam feature. Only the crate's own test build enables it, through
`[package.metadata.moot-test] test-features`; no production dependency and no
consumer enables it. It makes the key custody seams of the Rust section,
`BackupFileError`, the constant `BACKUP_TEMP_ATTEMPTS` and, on unix only,
`backup_links_unsupported`, the `NoAtomicPublish` variant and the errno constants `EPERM`, `EXDEV`, `ENOTSUP`, `EOPNOTSUPP`, `EINVAL` and
`ENOSYS` public at the crate root for the integration-group program `tests/integration/main.rs`
(`[[test]] name = "integration"`, `test = false`,
`required-features = ["test-seams"]`); in a default build they stay
crate-private, and `write_backup_record_file` and `create_backup_temp_with`
are absent. With the feature and debug assertions off, the crate fails to
compile with a `compile_error!` naming the feature; the guard keys on debug
assertions, not on a profile named release. Their Swift twins (Compile conditions above) are compiled only under `MOOTX01_HARNESS_KEYFILE`; the errno constants have none.

Test commands that compile each condition (make only):

```bash
make test-one DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--features harness-keyfile"
make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]LoadInstallKeyTests/ --filter [./]RepairInstallKeyTests/ --filter [./]CreateInstallKeyTests/ --filter [./]BackupRecordPublishTests/ --filter [./]BackupFolderAfterProductPathTests/ --filter [./]CreateInstallKeyEncryptedEstateTests/ --filter [./]EncryptedEstateScanTests/ --filter [./]PlatformDefaultTests/ --filter [./]HarnessPairTests/ --filter [./]InstallKeyParityTests/ --filter [./]ReadNoFollowTests/ --filter [./]RemoveInstallKeyTests/ --filter [./]ReadInstallKeyTests/ --filter [./]AtomicKeyCreateTests/"
make test-one DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--doc sqlite_open_v2"
make test-one-no-features DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--doc sqlite_open_v2"
make test-one DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--release --test main init_seam_feature::"
make test-one DIR=packages/libs/EstateEncryption/rust GROUP=integration
make test-one DIR=packages/libs/EstateEncryption/rust GROUP=integration CARGO_TEST_ARGS="--release"
make test-one DIR=packages/libs/EstateEncryption GROUP=integration SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]BackupRecordPublishTests/ --filter [./]RepairInstallKeyTests/ --filter [./]BackupFolderConcurrentCreateTests/ --filter [./]BackupFolderAdoptTests/"
```

The repository's `jin.toml` runs the first two lines as the checks `estate-encryption-harness-unit` and `swift-EstateEncryption-harness-unit` (each adding `GROUP=unit`), the first `GROUP=integration` line as `estate-encryption-integration`, and the last line as `swift-EstateEncryption-harness-zone`.

The 14 filters select suites spread across the test target's files: test identifiers are `Target/Suite/test()` under xcodebuild and `Target.Suite/test()` under `swift test`, so a file name selects nothing. The leading `[./]` matches both forms and excludes the default lane’s `PublicEncryptedEstateScanTests`. Add any suite added to that target to the list; running the whole target under the trait would repeat the default lane. The last line runs the integration target's fenced custody tests, the four suites `BackupRecordPublishTests`, `RepairInstallKeyTests`, `BackupFolderConcurrentCreateTests` and `BackupFolderAdoptTests` of `Tests/Integration/EstateEncryptionIntegrationTests/` (14 tests).

The first `--doc` line runs with `test-init-seam` on, from
`[package.metadata.moot-test] test-features`; the `test-one-no-features` line
runs the default build, where the doctest on `sqlite_open_v2` is `compile_fail`.
The `--release --test main` line is expected to fail at compile: it is the
`test-init-seam` release guard, and a failure there is the pass. The first
`GROUP=integration` line runs the integration-group program with `test-seams`
on, from the same `test-features` (50 tests on unix, 33 elsewhere); the
`--release` line is expected to fail at compile: it is the `test-seams` release guard, and
a failure there is the pass.

---

## Caller duties

For PersistenceKit and the tooling that opens estates or makes the first key.

1. Call this library's custody. Do not keep key code of your own: no local
   read-or-create of `db.key`, no local backup. Two implementations of the
   same custody drift, and the drift is a regenerated key.
2. Open paths call `load_install_key` (Rust) every time. They never call
   `create_install_key`, and they never create a key by any other means when
   the load fails. A failed load is final: report the error text as given
   (it is the fix-it message) and stop. This duty governs open paths. A read
   that must write nothing and does not open the estate calls
   `read_install_key` (Rust) or the harness-only `readInstallKey` (Swift)
   instead (SPEC § 8.5, ruling R-266). It never creates a key and never
   consults a backup, so it is not a fallback for a failed load.
3. Only the installer and the first-encryption path call
   `create_install_key`. Treat `installKeyExists`, `installKeyUnrecoverable`,
   `installKeyPathOccupied` and `installKeyMissingForEncryptedEstate` as the
   user's to resolve: report the text as given and stop. One case is not the
   user's: PersistenceKit's `ensure_install_key`, a first-encryption path, calls
   `create_install_key` after a `load_install_key` that found nothing at the key
   path, and an `installKeyExists` from that create means another starter
   published the key first. It calls `load_install_key` once more and returns
   that result, the key or its error, with no further retry (ADR 0046).
4. Never delete, rename, truncate or replace the key path (`db.key`), the
   backup folder or a backup record, including to roll back a failed
   first-time setup. Use only the two explicit K-2 exceptions:
   `repair_install_key` / `repairInstallKey` restores this directory's backup
   key over a regular `db.key` of the wrong length at `0600`, by renaming a
   staged temp over it, with a valid differing key refused and a key file it
   cannot read refused and left untouched (SPEC § 8.6b, ruling R-79, ruling
   R-200 and ruling R-237);
   `remove_install_key` / `removeInstallKey` removes the key only when
   the estate itself is removed (ruling R-33): the elevated `db delete`, and the
   `fail_closed` cleanup of `db create` for a directory and key it made in the
   same command. Remove the estate's files first, then call it: every entry
   in the key directory other than `db.key` (the estate, its `-wal`, `-shm` and
   `-journal`, anything else). While anything else is there the call removes
   nothing and returns `installKeyDirectoryInUse` naming an entry (R-45), so a
   directory holding several estates under one key keeps its key. The library
   takes no lock: an estate created after the call lists the directory and
   before it unlinks the key loses its key. Serialise estate creation and key
   removal per key directory. A complete key file that a create left behind (the backup
   write failed or was refused before the record was published, leaving the record name
   absent) is read by the next load, which retries the backup record write.
   While the backup folder cannot hold the record, that load reports
   `installKeyUnavailable` at the record location; a folder that can hold
   neither a hard link nor a no-replace rename is reported with its pinned
   phrase, so keep the backup folder on a volume that supports one of them. If the
   create's link or rename instead found an entry at the record name (another writer's
   record; the create returns `installKeyExists` naming it), that entry is kept, and the
   next load reads it like any record: it returns the key file when the record holds this
   key, and otherwise reports `installKeyBackupMismatch` or the unusable record. If the
   create's record was published and then its temp unlink or the backup folder fsync
   failed, the complete record stays, and the next load reads it and returns the key
   file without writing a record. A failed create leaves no
   short file (SPEC § 8.2). A key directory that cannot hold a hard link is
   refused with `installKeyUnavailable` and its pinned phrase; keep the key
   directory on a volume that supports hard links. A short file found at the
   key path is left as found by load; explicit repair requires a usable matching backup (§ 8.6b),
   and refuses if that record is absent or unusable. A key file that cannot be
   read is also left as found by repair, which refuses it: the user makes it
   readable or moves it aside first (ruling R-237). A key minted before a
   failed manifest write is kept and reused on retry; no new discard or
   rollback-deletion call is introduced (ruling R-200).
5. Pass `InstallKeyBackup::platform_default()` in product code. A tool or
   harness that creates keys in a scratch directory passes a backup location
   inside that scratch directory, or it writes a record into the user's home.
6. A harness that reuses a scratch directory removes the directory before it
   calls `writeInstallKey` / `write_install_key`; the call refuses an existing
   key file.
7. Never log, print or embed `key` bytes. Errors from this library carry none.
8. On macOS the Swift product key is the Keychain's (PersistenceKit's
   `KeychainKeyStore`), which has no unusable-file state. Do not call the
   fenced Swift file custody, including repair and `readInstallKey`, from
   product code (SPEC K-8, H-1, H-2; ruling R-79 and ruling R-200). PersistenceKit
   Swift does not call `readInstallKey`. PersistenceKit Rust will re-export
   the unfenced `read_install_key` on the R-34 pattern for its delete read
   (ruling R-266); that re-export is later work, and no production code in
   this zone calls the read yet.
9. An open path that finds a zero-length regular file it may not use as a new
   estate because another name links to it (`ciphertext` under R-55, link
   count above 1) refuses, naming the path and saying it has other links.
   `EstateFileState` carries no reason, so the caller checks the link count
   itself to word the refusal (R-55, ruled option (a); GeniusLocusKit's
   `EstateOpenPosture` delivers it).
10. A caller that shows the result of `migrate` shows the original's outcome
    and then one notice per entry of `SwapOutcome.siblings`, in the order
    given. Each `SiblingOutcome` names the file the swap left: `untrashedPath`
    when the seam kept it, or `trashedURL` when the seam moved it. Each notice
    says the file is STILL UNENCRYPTED and gives that path. A sibling with
    neither path set has no path to show. The swap is complete either way
    (SPEC § 5.3, S-2a). `mootx01 upgrade` prints the notice in both ports as
    `    Also STILL UNENCRYPTED: <path>`.
11. Before a first key is minted by any path other than `create_install_key` (Rust)
    or `createInstallKey` (Swift), run the scan on the key directory: `encrypted_estate_in`
    (Rust) or `encryptedEstate(in:)` (Swift). A returned name or an error refuses the
    mint, and the user resolves it as in duty 3: report the name or the error text as given
    and stop. Pass the key directory itself, because an empty path scans the current directory. `create_install_key` and
    `createInstallKey` run the scan themselves, so a caller that goes through them makes no
    extra call. Do not copy the scan. Its rules are SPEC § 8.6 step 3, and a copy drifts
    from them.
12. An open path that would create a new estate at a canonical path that
    classifies `absent` or `empty` calls `checkPreEncryptionOrphan(at:)` (Swift) or
    `check_pre_encryption_orphan` (Rust) on that path first (SPEC § 4.1, R-93). A
    dangling symbolic link and a symbolic link to a zero-length file classify
    `ciphertext`, so an open that would create the link's target there calls the
    check too.
    An `empty` path is a zero-length regular file. Beside an aside the check
    refuses it, because the open would otherwise build the estate in that file
    (SPEC § 4.1, T13). Beside an aside the check also refuses a dangling symbolic
    link at the canonical path, and a symbolic link to a zero-length file (SPEC
    § 4.1, T6, T15), because the open would create the link's target there. An
    error is final: report the error text as given and
    stop. It names the `.pre-encryption` aside as the recovery file, and nothing
    was written. Do not create the estate at the canonical path, and do not
    rename the aside yourself: the user renames it back. The check passes for
    any canonical entry except the refused ones above, so
    calling it on every open is also correct. Today the callers are: GeniusLocusKit
    `EstateOpenPosture`, and PersistenceKit `SQLiteShard` and `SQLiteConnection`
    (`init`, `reopen`, and `reopenAfterGeometrySwap` in `SQLiteStorage+Geometry.swift`)
    (Swift), and PersistenceKit `sqlite.rs` (`create`, `merge_shard`, and the
    row-crypto branch of `new`) (Rust), each whatever the classification; GeniusLocusKit
    `estate_open_posture.rs` `resolve_file_with_key_origin` (Rust,
    `check_pre_encryption_orphan`), whatever the classification; `mootx01` `preference`, `serve`, `db`,
    `install` and `upgrade` (Rust, `check_pre_encryption_orphan`), whatever the
    classification. PersistenceKit `decide_file_key` (Rust) calls it in its
    `absent` arm only, so its `empty` arm is the open gap (SPEC § 12). A consumer that
    matches `MigrationError` exhaustively must name the new case, `preEncryptionOrphan`
    (Swift) or `PreEncryptionOrphan` (Rust). A wildcard arm compiles without it.
13. A caller that calls `migrate` treats `encryptingPathIsDirectory` (Swift) or
    `EncryptingPathIsDirectory` (Rust) as final, as in duty 12: report the error
    text as given and stop. Nothing was changed, and the directory and its
    contents are intact. The user moves the directory aside, then starts again.
    A consumer that matches `MigrationError` exhaustively must name the new case
    too (SPEC § 5 M-4).
14. A caller that matches `MigrationError` exhaustively must name
    `sqliteVersionBelowFloor`, `cipherNotLinked` and `cipherInactive` (Swift), or
    `SqliteVersionBelowFloor`, `CipherNotLinked` and `CipherInactive` (Rust), and handles them as
    final, as in duty 12. A refusal of SPEC § 5.0 means the linked SQLite is
    unfit for this build, not a fault that a retry clears: report the error text
    as given and stop. Both refusals come before anything is read or written.
    `cipherInactive` (Swift) and `CipherInactive` (Rust) come after keying and before any write, from `openRaw`, `requireCipherActive` or the export. Report the error text as given and stop. It clears only when the process restarts (SPEC § 5.0, R-245).
    The Rust `mootx01 upgrade` runs this check only inside its export, after it
    has stopped the daemon; SPEC § 12 records that ordering, and a caller on that
    path must not assume the no-change rule holds.
15. Repair is explicit, never a new-key fallback. Pass the key recovered from
    this directory's backup to `repair_install_key` / `repairInstallKey`;
    the call independently validates that record and requires the supplied
    bytes to match it. Handle Replaced / Recreated / Unchanged as successful
    outcomes, and report an existing refusal without writing the path
    yourself (SPEC § 8.6b, ruling R-79 and ruling R-200). A regular `db.key`
    that cannot be read refuses with `installKeyUnavailable` /
    `InstallKeyUnavailable` at the key path and the key-file phrase, and is
    left untouched: do not read it yourself first to decide, because the
    call's refusal is the check (ruling R-237). PersistenceKit re-exports the
    Rust call and `InstallKeyRepair` (ruling R-34), and `mootx01`'s
    `provide_install_key` is its first caller: it calls repair when load
    reports `RestoredFromBackup`. Repair replaces only a readable regular
    `db.key` of the wrong length and refuses an unreadable file; `mootx01`
    reports that refusal without a preliminary key-file read.
16. A caller that matches `MigrationError` exhaustively must name
    `sqliteInitializeFailed(rc:)` (Swift) or `SqliteInitializeFailed { rc }` (Rust).
    A caller opening through `sqliteOpenV2` or `sqlite_open_v2` (SPEC § 7)
    propagates an initialisation refusal unchanged: nothing was opened, it has no
    handle or connection to close, and it does not retry. Every later routed open
    is refused until the process restarts (SPEC § 5.0). Rust maps only the inner
    rusqlite open result of an outer `Ok`; the outer refusal is not a cipher-check,
    manifest, install-key or ordinary SQLite open error. Report the pinned text as
    given and stop, as in duty 14. The text names the Swift entry point in both
    ports, byte-identical by rule (SPEC § 6, K-294).
17. A caller that opens through `sqliteOpenV2` or `sqlite_open_v2` gets a
    connection with double-quoted string literals off for DML and DDL (SPEC § 5.0,
    § 7). SQL the caller runs on that connection, and stored DDL it replays on
    it, that depends on a double-quoted string literal may refuse, and the
    refusal is not a reason to relax the guard. A configuration failure after the
    open is an open error with no connection: Swift returns the failed call's non-OK
    code, or `SQLITE_ERROR` when a setting still reads enabled, with the handle nil,
    and Rust returns the inner `rusqlite::Error::SqliteFailure`.
    The caller treats it as a failed open. It is not the initialisation refusal
    of duty 16, and it does not mean the file is absent: the open may have created
    it. The guarantee does not depend on the vendored build's default DQS state:
    the setting is applied on every routed open whatever that default is.
18. A Rust consumer enables the feature `test-init-seam` from
    `[dev-dependencies]` only; this is caller policy (SPEC § 10, S-84).
    The test-only feature `test-seams` is the crate's own test feature: no
    consumer enables it, from any dependency section. A build with
    `test-seams` and debug assertions off fails to compile in the same way
    as the guard below.
    The mechanical guard emits a `compile_error!` naming the feature exactly
    when `test-init-seam` is enabled and debug assertions are disabled (see
    Compile conditions). It does not inspect dependency sections or profile
    names: a normal dependency with debug assertions enabled is not mechanically
    rejected, nor is a release profile with debug assertions enabled.
    Within `with_sqlite_initialize_override`'s scope, the seam's result replaces
    the refusal decision for routed opens on the calling thread only; it does
    not change the production record or propagate to spawned threads. A
    non-`SQLITE_OK` result makes those opens refuse; `SQLITE_OK` permits them to
    proceed regardless of the recorded result. The previous override is restored
    on return or panic unwind, including nesting. Nothing outside a test may
    set the seam.

---
