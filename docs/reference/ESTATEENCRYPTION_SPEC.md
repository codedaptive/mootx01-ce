---
title: EstateEncryption Specification
version: 5.0.2
status: active
date: 2026-12-28
description: The plaintext-to-SQLCipher estate conversion, estate file classification and install key custody, including the create refusal over an encrypted estate, the published encrypted-estate scan, the non-writing install key read (§ 8.5, ruling R-266), key removal, explicit backup-key repair (ruling R-79, ruling R-200 and ruling R-237) and the pre-encryption orphan guard (rulings R-12, R-33, R-38, R-45, R-46, R-55, R-78, R-92, R-93), the refusal of a directory at an encrypting path or swap name (§ 5, M-4), the swap's removal rule for a directory at a swap name, checked whether or not the original has the sibling (§ 5.3, § 7, rulings R-213 and R-243), display quoting and the classification open flags (R-67), their guarantees, order of operations and refusals, including the export destination guard (§ 5.1), the per-port SQLite floor and the linked-cipher check that run first in migrate, export and verify (§ 5.0), the keyed-open cipher check that refuses a keyed open or export whose cipher is not active before any write (§ 5.0, § 5.1 step 8, § 7; ruling R-245, K-333), the SQLite initialisation refusal of the entry points `sqliteOpenV2` (Swift) and `sqlite_open_v2` (Rust), which refuse an SQLite open routed through them after a failed first `sqlite3_initialize()` (§ 5.0, § 6, § 7; K-294), the dev-only Rust feature `test-init-seam`, which compiles that seam as public API (§ 9 P-10, § 10; S-84), double-quoted string literals off for DML and DDL on every connection those entry points return (§ 5.0, § 7; S-74, K-595), the keying error detail with its result codes (§ 6, ER-1; K-334), and the cross-port encrypted-format fixture gate (§ 10.2), in Swift and Rust.
spec_type: kit
authors: MOOTx01 maintainers
relates_to:
  - ESTATEENCRYPTION_INTERFACE.md (the API surface of both ports)
  - PERSISTENCEKIT_SPEC.md (full-database encryption mode and how connections are keyed)
  - GENIUSLOCUSKIT_INTERFACE.md (EstateOpenPosture, the classification consumer)
  - INSTALLER_INTERFACE.md (the `mootx01 upgrade` consumer)
---

# EstateEncryption Specification

## 1. Purpose

`EstateEncryption` is a standalone library with three jobs:

1. **Classification.** It says whether the file at an estate path is
   absent, empty (a zero-length regular file with one link on unix, C-3), a plaintext
   SQLite database, or something else, which for an existing estate means a
   SQLCipher database.
2. **Conversion.** It turns a plaintext estate into a SQLCipher-encrypted
   estate at the same path, and checks that the encrypted copy is the same
   estate before it replaces the original.
3. **Install key custody.** It keeps the install key file (`db.key`) and, in
   the Rust port, a backup of it. A key that exists is never regenerated, and
   nothing at the key path is deleted, replaced or followed except through
   two explicit custody calls. `removeInstallKey` / `remove_install_key`
   removes the key only when the estate itself is removed and its directory
   holds nothing else (§ 8.6a, rulings R-33 and R-45).
   `repairInstallKey` / `repair_install_key` replaces a regular `db.key` of the
   wrong length with this directory's backup key at mode `0600`, by renaming a
   staged temp over it, and refuses a valid differing key and a key file it
   cannot read (§ 8.6b, rulings R-79, R-200 and R-237). On POSIX that rename is
   atomic by construction; no test proves it.
   Neither exception regenerates a key; K-3 still refuses a link, directory
   or other entry (§ 8).

The conversion is the only way an existing plaintext estate becomes
encrypted. It is reached through `mootx01 upgrade`; no other command
offers it.

The governing invariant, which every rule below serves:

> **Every failure path leaves a working estate at the canonical path.**

Swift and Rust ports ship together, with the same names, types, field
sets, failure semantics and order of operations (§ 9).

---

## 2. Module location

```
packages/libs/EstateEncryption/
├── Package.swift                     ← Swift package (swift-tools-version:6.2)
├── Sources/EstateEncryption/          ← the Swift port (namespace EstateEncryptionMigrator), one symbol or extension per file
│   ├── EstateEncryption.swift        ← the enum declaration, sqliteInitializeResult, sqliteOpenV2 (the zone's one raw sqlite3_open_v2) and the DQS seam
│   ├── Clone/                        ← exportEncryptedCopy, the ROWID PASS and its plan, the source file family
│   ├── Custody/                      ← install key custody: load, read, create, repair and remove, the backup folder and record, the staged key-file create; the types InstallKeyBackup, InstallKeyPhrase, InstallKeyRepair, InstallKeySource and LoadedInstallKey
│   ├── Detection/                    ← EstateFileState and its detection, the header constants, the empty-estate checks, the pre-encryption orphan guard
│   ├── Display/                      ← the display escape and quoting, the SQLite error text
│   ├── Errors/                       ← MigrationError and its description
│   ├── Floor/                        ← the SQLite version floor, the linked-engine and cipher-active checks, their seams and the SQLite initialise override
│   ├── InstallKey/                   ← the key file name and the backup naming
│   ├── Migration/                    ← migrate
│   ├── Raw/                          ← openRaw, exec, the key hex and rawKeyLiteral, SQL quoting, removeDatabase
│   ├── ReadHelpers/                  ← readNoFollow
│   ├── Scan/                         ← the encrypted-estate scan and its manifest checks
│   ├── Swap/                         ← swapIntoPlace, the reporting swap, the trash seam, DaemonControl and the swap types (SwapFiles, SwapOps, SwapOutcome, SiblingOutcome)
│   └── Verification/                 ← verifyEncryptedCopy, the row counts, the integrity check, the schema objects, TableName and VerificationCounts
├── Sources/EstateEncryptionSQLiteConfig/
│   ├── EstateEncryptionSQLiteConfig.c ← the fixed-arity shim `ee_sqlite_disable_dqs` over the variadic `sqlite3_db_config` (§ 5.0, § 7)
│   └── include/EstateEncryptionSQLiteConfig.h ← the shim's declaration; a package-private target, not a product, with no application-facing API
├── Tests/EstateEncryptionTestSupport/ ← test-support target, not a product: one shared helper per file for both test targets (scratch directories, lstat probes, the plaintext estate, the daemon recorder, the key-custody scratch area behind MOOTX01_HARNESS_KEYFILE)
├── Tests/EstateEncryptionTests/       ← a suite's `<Suite>+<Part>.swift` extensions sit beside its file
│   ├── PublicEncryptedEstateScanTests.swift ← the published R-78 scan, contract vectors V1 to V12 (default lane, § 8.6 step 3)
│   ├── EstateFileStateTests.swift    ← classification, including empty and links (default lane), with +EmptyFile and +LinksAndLstatFailures
│   ├── SQLiteErrorTextTests.swift    ← SQLite error text, ER-1 and the NUL destination (default lane, § 5.1)
│   ├── DisplayEscapeTests.swift      ← display escape (default lane, § 7.1)
│   ├── EscapedErrorTextTests.swift   ← escaped error text (default lane, § 7.1)
│   ├── ExportDestinationTests.swift  ← export destination guard: same file, existing entries, cleanup (default lane, § 5.1), with its six extensions
│   ├── ExportKeyLengthTests.swift    ← export key length refusal and its order (default lane, § 5.1)
│   ├── noExportError.swift           ← the no-error text the export key length and destination tests share
│   ├── ExportRowidTests.swift and its +ByteFaithful, +SqliteTables and +Triggers extension files ← export keeps rowids, R-76 vectors v01 to v10, the trigger tripwire in +Triggers (default lane, § 5.1 step 8, § 10.1)
│   ├── InstallKeyTextTests.swift     ← error texts and record naming (default lane)
│   ├── LoadInstallKeyTests.swift, ReadInstallKeyTests.swift, CreateInstallKeyTests.swift, RepairInstallKeyTests.swift, RemoveInstallKeyTests.swift (+DirectoryInUse, +StagingTemps), AtomicKeyCreateTests.swift (+StaleTemps), BackupRecordPublishTests.swift, BackupFolderAfterProductPathTests.swift, CreateInstallKeyEncryptedEstateTests.swift (+NonBlocking, +OtherRefusals), EncryptedEstateScanTests.swift, PlatformDefaultTests.swift, HarnessPairTests.swift, InstallKeyParityTests.swift, ReadNoFollowTests.swift ← key custody, one suite per file: load, read, create, repair and remove (MOOTX01_HARNESS_KEYFILE lane, § 8.9); the ten that stage, link or rename real files are in the integration target
│   ├── MigrationLifecycleTests.swift ← migration lifecycle: verification, daemon stop and restart, bitmap values, unwind (default lane)
│   ├── OpenRawKeyHexTests.swift      ← openRaw key length refusal (default lane, § 6 ER-1)
│   ├── PreEncryptionOrphanTests.swift and its +PathForms, +ZeroLengthAndLinks and +Message extension files ← R-93 orphan guard, contract vectors T1 to T22, B1 to B11 and B13 to B15 (default lane, § 4.1)
│   ├── EncryptingDirGuardTests.swift ← § 5 M-4 directory guard: T4's refusal text for a fixed path, the one vector that touches no file (default lane)
│   ├── RawKeyLiteralTests.swift      ← rawKeyLiteral(forKeyHex:) accepted and refused key hex (default lane, § 6 ER-1)
│   ├── SwapOutcomeTests.swift        ← swap outcome reporting, S-2a and S-3 (default lane), with +UnmovedAnswers
│   ├── SwapSeamTests.swift           ← swap unwind through swapIntoPlace(original:encryptedCopy:ops:), the five Swift twins of rust/src/swap_seam_tests.rs (default lane, § 5.3 step 3, S-1), with +CanonicalWatch
│   ├── TableNameQuotingTests.swift   ← table-name quoting in the counts (default lane)
│   ├── CipherStatusCheckTests.swift  ← the keyed-open cipher check (default lane, § 5.0)
│   ├── CipherKeyingFailureTests.swift ← the keying failure detail (default lane, § 6 ER-1)
│   ├── SQLiteFloorTests.swift        ← SQLite floor, cipher check and entry-point wiring, contract vectors F1 to F9 (default lane, § 5.0), with +Wiring
│   ├── SQLiteInitOnceTests.swift     ← SQLite init once, the refusal and its pass-through, the seams of § 10, T1 to T7 (default lane, § 5.0)
│   ├── SQLiteDQSTests.swift          ← double-quoted strings off on routed opens, vectors D1 to D7 (default lane, § 5.0)
│   ├── ConvertCLITests.swift         ← the convert executable run as a child process: the Rust refusal and success vectors, and the --verify mode (default lane, § 10), with +DestinationRefusals, +KeySecrecy and +Verify
│   ├── EncryptedFormatFixtureTests.swift ← the cross-port fixture gate G1 to G8 (default lane, § 10.2)
│   ├── EncryptedFormatFixtureGeneration.swift ← the env-gated generator of the Swift fixture pair (§ 10.2)
│   └── fixtureRoot.swift             ← the fixture folder and inputs the two fixture suites share
├── Tests/Integration/EstateEncryptionIntegrationTests/ ← integration group; Package.swift declares the target only when GROUP=integration
│   ├── EncryptingDirGuardTests.swift ← § 5 M-4 directory guard, the swap pre-cleans and removeDatabase, contract vectors T1 to T11, W1 to W3, the three R-243 no-sibling vectors and Extra (no flag), with +NoSiblingSwap, +RemoveDatabase, +ReportingSwap, +SwapNameGuard and +UnguardedEntries
│   ├── BackupRecordPublishTests.swift ← the backup record's publish (A8, C1, C3), with +RenamePublish (F1 V1 to V6) (MOOTX01_HARNESS_KEYFILE lane, § 8.2, § 8.3)
│   ├── RepairInstallKeyTests.swift   ← the repair staging close error (C2) (MOOTX01_HARNESS_KEYFILE lane, § 8.2)
│   ├── BackupFolderConcurrentCreateTests.swift ← 32 concurrent first creates share one backup folder, mode 0700, with 32 records (MOOTX01_HARNESS_KEYFILE lane, § 8.6 step 4)
│   ├── BackupFolderAdoptTests.swift  ← a backup folder create that meets EEXIST: an owner-only folder adopted with no chmod, a folder others can reach or a file refused, an entry gone again (MOOTX01_HARNESS_KEYFILE lane, § 8.6 step 4)
│   └── IntegrationSupport.swift      ← the helpers the integration suites share
├── Examples/EstateEncryptionConvert/
│   ├── main.swift                    ← the Swift convert executable, the twin of rust/examples/convert.rs; an executable target, not a product (§ 10)
│   └── decodeKey.swift, isExistingRegularFile.swift, writeStderr.swift, writeStdout.swift ← its helpers, one per file
├── conformance/
│   ├── cross-port.sh                 ← cross-port conformance script (§ 10): builds both converters, checks each port's counts and content digest
│   └── fixtures/encrypted-format/    ← committed cross-port fixtures: inputs, and each port's estate and export pair (§ 10.2)
└── rust/
    ├── Cargo.toml                    ← crate estate-encryption
    ├── src/lib.rs                    ← the Rust port's crate root: the module index and re-exports, `sqlite_open_v2` and the `open_flags` module
    ├── src/<item>.rs                 ← the rest of the Rust port, one public item per file, named after it (for example `migrate.rs`, `export_encrypted_copy.rs`, `load_install_key.rs`); a type's impl blocks under `src/<type>/` (`migration_error/`, `loaded_install_key/`, `verification_counts_type/`, `install_key_backup/`)
    ├── src/owner_only_file.rs, src/owner_only_file/ ← owner-only key files and folders: mode 0600 and 0700 on unix, the owner-only access list on Windows (`windows/`), and the unit tests of its pure decisions (`*_tests.rs`)
    ├── src/windows_ffi.rs, src/windows_ffi/ ← the hand-declared Windows registry and random-source calls the key custody needs
    ├── src/tests.rs, src/tests/      ← Rust unit tests: classification, conversion, table-name quoting, display escape; one module per behaviour, helpers in `support.rs`
    ├── src/open_raw_key_tests.rs     ← Rust unit tests: open_raw key length refusal and key_hex (§ 6 ER-1)
    ├── src/raw_key_literal_tests.rs  ← Rust unit tests: raw_key_literal accepted and refused key hex (§ 6 ER-1)
    ├── src/export_key_tests.rs       ← Rust unit tests: export key length refusal and empty destination (§ 5.1)
    ├── src/export_destination_tests.rs, src/export_destination_tests/ ← Rust unit tests: export destination guard (§ 5.1)
    ├── src/export_rowid_tests.rs, src/export_rowid_tests/ ← Rust unit tests: rowids through the export (§ 10.1)
    ├── src/install_key_tests.rs, src/install_key_tests/ ← Rust unit tests: load, read, create, repair and remove (§ 8; repair unfenced); the ten that stage, link or rename real files are in tests/integration/install_key_tests.rs and tests/integration/install_key_tests/
    ├── src/swap_seam_tests.rs ← Rust unit tests: the swap's injected-fault gates through `swap_files_in_place_with`, five vectors on every platform with no feature (§ 5.3 step 3, S-1)
    ├── src/pre_encryption_orphan_tests.rs, src/pre_encryption_orphan_tests/ ← Rust unit tests: R-93 orphan guard, contract vectors T1 to T22, B1 to B11 and B13 to B15, and the Rust-only B12 (§ 4.1)
    ├── src/encrypting_dir_guard_tests.rs ← Rust unit test: T4's refusal text for a fixed path (§ 5, § 7)
    ├── src/cipher_status_tests.rs, src/cipher_status_tests/ ← Rust unit tests: the cipher-active check after keying and the keying error codes, V1 to V10 (§ 5.0, § 6, § 7)
    ├── src/sqlite_floor_tests.rs, src/sqlite_floor_tests/ ← Rust unit tests: SQLite floor, cipher check and entry-point wiring, contract vectors F1 to F9 (§ 5.0)
    ├── src/sqlite_init_once_tests.rs, src/sqlite_init_once_tests/ ← Rust unit tests: SQLite init once, the T1 to T7 twins of the Swift init-once suite, and the `dqs_` tests that twin the Swift DQS vectors (§ 5.0, § 10)
    ├── src/owner_only_sddl_tests.rs  ← Rust unit tests: the owner-only SDDL strings
    ├── examples/
    │   ├── convert.rs                ← convert <source> <dest> <key-hex>; a malformed key is refused before any file is touched; a failed count after a successful export removes the destination the export created
    │   ├── digest.rs                 ← content digest of a database, keyed or not, folding storage-class tagged values, rowids, sqlite_master definitions and sqlite_sequence (§ 10.1, R-76); prints table names escaped for display
    │   ├── digest/                   ← the digest's pieces, one per file (`encode_value.rs`, `rowid_alias.rs`, `table_digest.rs`, `schema_digest.rs`, `sequence_digest.rs` and others), and its `mod tests` (`tests.rs`, with the modules under `tests/`)
    │   └── common/
    │       └── key_hex.rs            ← the key-hex decoder both examples include (`mod tests` runs in digest's harness)
    └── tests/
        ├── main.rs                   ← the unit-group test program (`[[test]] name = "main"`, autotests off): declares the modules beside it; no shared lock, as none of them changes process-wide state
        ├── integration/
        │   ├── main.rs               ← the integration-group test program (`[[test]] name = "integration"`, `test = false`, needs the test-only feature `test-seams`): declares `test_support` (`tests/test_support/mod.rs`, by `#[path]`) and the eight test modules below (§ 10)
        │   ├── backup_folder_adopt_tests.rs ← module `backup_folder_adopt_tests`: the backup folder create meeting `EEXIST` through `ensure_backup_folder_with`: adopted with no chmod, the check's refusal, gone again (§ 8.6 step 4, § 10)
        │   ├── backup_folder_concurrent_create_tests.rs ← module `backup_folder_concurrent_create_tests`: 32 concurrent first creates share one backup folder (§ 8.6 step 4, § 10)
        │   ├── owner_only_seams_tests.rs ← module `owner_only_seams_tests`: the owner-only create, the repair pin failure, the backup folder create and access check, and the backup record's pin failure and temp-name exhaustion, through their seams (§ 8, § 10)
        │   ├── create_key_file_seamed_tests.rs ← module `create_key_file_seamed_tests`: the key-file create through its opener, pin, stage and publish seams (§ 8.2, § 10)
        │   ├── install_key_tests.rs, install_key_tests/ ← module `install_key_tests`: the backup record's publish (A8, C1, C3, F1 V1 to V6) and the repair staging close error (C2) (§ 8.2, § 8.3, § 10)
        │   ├── encrypting_dir_guard_tests.rs, encrypting_dir_guard_tests/ ← module `encrypting_dir_guard_tests`: § 5 M-4 directory guard, the swap pre-cleans and remove_database, contract vectors T1 to T11, W1 to W3, the three R-243 no-sibling vectors and the Extra symlink case (§ 5, § 5.3, § 7)
        │   ├── pin_owner_only_tests.rs ← module `pin_owner_only_tests` (unix only): the owner-only pin sets mode 0600 on a wider file (§ 8.2, § 10)
        │   └── create_new_owner_only_windows_tests.rs ← module `create_new_owner_only_windows_tests` (Windows only, 1 test, type-checked by `make check-windows`, not run here): `create_new_owner_only` in a missing folder fails with the OS code, 2 or 3, and creates nothing (§ 8.2, § 10)
        ├── test_support/mod.rs       ← the helpers the lib's unit tests (under `cfg(test)`, by `#[path]`) and the integration program share, one copy for both: the install-key setup and fixtures, `Scratch`, `entry_names`, `inode`, `make_plaintext_estate`, the shared errnos; not a module of `main`
        ├── common.rs                 ← module `common`: `announce_skip`, the one copy of the SKIPPED-line writer the modules share
        ├── convert_cli.rs, convert_cli/ ← module `convert_cli`: runs the built convert binary on refused and accepted keys
        ├── encrypted_estate_scan.rs  ← module `encrypted_estate_scan`: the scan vectors V1 to V12 through encrypted_estate_in (§ 8.6 step 3)
        ├── encrypted_format_fixtures.rs, encrypted_format_fixtures/ ← module `encrypted_format_fixtures`: the cross-port fixture gate G1 to G8 and the env-gated write_fixtures generator (§ 10.2)
        ├── init_seam_feature.rs      ← module `init_seam_feature`: the `test-init-seam` feature's external-crate tests, typed refusal, the once-only initialiser, restoration and thread scope (§ 9 P-10, § 10; S-84)
        └── sqlcipher_engine_version_tests.rs ← module `sqlcipher_engine_version_tests`: the engine-identity guard, the linked SQLite and SQLCipher version triple (§ 5.0)
```

---

## 3. Dependencies and consumers

| Dependency | Port | Rationale |
|---|---|---|
| The `SQLCipher` product of the `SQLCipher` package (`packages/libs/SQLCipher`, ruling R-43) | Swift | The vendored SQLCipher amalgamation. It registers `sqlcipher_export()` as an auto-extension, so every connection has it. |
| `rusqlite 0.31`, features `sqlcipher`, `limits` and `modern_sqlite`, and the `sqlcipher` crate (`packages/libs/SQLCipher/rust`, path dependency, ruling R-101) | Rust | The same SQLCipher build PersistenceKit uses and that Swift links. The `sqlcipher` crate compiles the vendored amalgamation and supplies the library that rusqlite's `sqlcipher` feature links. |

The library uses no other kit and no other crate. It talks to SQLite directly (the raw C API
in Swift, `rusqlite` in Rust) and never through PersistenceKit's storage
open path. That open path has side effects, such as WAL conversion and
permission stamping, that must never touch a file being classified or
converted.

Neither port uses a system SQLite. Both ports link the same vendored SQLCipher
amalgamation (`packages/libs/SQLCipher/Sources/SQLCipher/sqlite3.c`), which
carries SQLite 3.53.1 and SQLCipher 4.16.0. Swift compiles it through the
`SQLCipher` package. Rust compiles the same file through the `sqlcipher` crate
(`packages/libs/SQLCipher/rust`). The ports differ only in the crypto provider
(Apple's CommonCrypto in Swift, OpenSSL in Rust). Each port keeps its own SQLite
floor constant, and the two have the same value (§ 5.0). Ruling R-89 says that
Swift uses the system SQLite. That premise is false (§ 5.0).

| Consumer | Port | Uses |
|---|---|---|
| `MootInstallerCore` (`mootx01`) | Swift | The whole conversion. It re-exports the namespace as `EstateEncryptionMigrator` and supplies the launchd `DaemonControl`. |
| `GeniusLocusKit` (`EstateOpenPosture`) | Swift | Classification, `plaintextSQLiteMagic`, and, under `MOOTX01_HARNESS_KEYFILE`, `installKeyURL(inDirectory:)` and `loadOrCreateInstallKey` (§ 8.8), through `harnessInstallKey`. It runs the orphan guard (§ 4.1) in `resolveWithKeyOrigin` and `provideKeyWithOrigin`, through `refusePreEncryptionOrphan`. |
| `persistence-kit` (`estate_migration`) | Rust | Re-exports classification, export, verification, some raw helpers (`key_hex`, `sql_quoted`, which takes `&str`, `remove_database`, `table_counts_description`) and the `DaemonControl`, `TrashItem` and `SwapOutcome` types, with `MigrationError` mapped to `StorageError`. It wraps the swap in a signature that always keeps the original (`default_trash`). It does not re-export `migrate`. It also classifies when resolving install encryption. The orphan guard (§ 4.1) is not called from this module; PersistenceKit's `sqlite.rs` calls it through `encryption.rs`. The module does not re-export `load_install_key`, `create_install_key`, `InstallKeyBackup` or `remove_install_key`; R-34 assigns those re-exports to PersistenceKit's first row, so that apps reach key custody through PersistenceKit. |
| `AriaMcpKit` (the estate open-refusal lines) | Swift and Rust | The display quoter, `quotedForDisplay` / `quoted_for_display` (§ 7.1), for the `<path>` in each open-refusal line (ARIA_MCP_INTERFACE, ADR 0272, ADR 0277). Status: AriaMcpKit's change calls `escapedForDisplay` / `escaped_for_display` and adds the quotes itself, until it moves to the quoter. |
| `PersistenceKit` (the `StorageError` text) | Swift and Rust | The display quoter, `quotedForDisplay` / `quoted_for_display` (§ 7.1), for every payload `StorageError`'s shared text shows in quotes (PERSISTENCEKIT_SPEC, StorageError text; ADR 0296, ADR 0301). The Swift core target depends on this library for it. Status: until PersistenceKit's text change is on develop, Swift renders the case-reflection form and Rust's quoted payloads use `Debug`. |
| `PersistenceKit` (re-exports) | Swift and Rust | The display-set test (§ 7.1), re-exported with no logic of its own: Rust `persistence_kit::is_escaped_scalar` on every target, Swift `isEscapedInDisplay(_:)` in the core module. Rust only, `persistence_kit::platform_default_from_home` (not on Windows), the § 8 `HOME` form, whose Swift form is compiled only in the `MOOTX01_HARNESS_KEYFILE` build (K-8, H-1). A caller reaches both through PersistenceKit with no direct dependency on this library (R-34; ADR 0302). Status: on zone PersistenceKit, not yet on develop. |
| `Mootx01-App` (the app's estate open-refusal text) | Swift | The display quoter, `quotedForDisplay` (§ 7.1), called directly for each estate path the app shows in an open refusal; the app keeps no quoting of its own and reaches it through no wrapper (ADR 0277). The app showed these paths bare, so each one now appears inside quotes. ADR 0277's "same bytes as before" holds only for a path a line already showed in quotes (ADR 0299). Status: the app's direct calls are built and not yet on develop, where the app still shows each path bare and unescaped. |
| `genius-locus-kit` (`estate_open_posture`) | Rust | Classification, through `persistence_kit::estate_migration`. It runs the orphan guard (§ 4.1) in `resolve_file_with_key_origin`, which calls `check_pre_encryption_orphan` directly. |
| `moot-mgr` Rust (`resident_host.rs`) | Rust | Product custody, through PersistenceKit's re-exports (`persistence_kit::load_install_key`, `InstallKeyBackup`, `InstallKeySource` and `install_key_path`), with no direct dependency on this crate (R-34, R-37): `load_install_key` on every start, and, under R-36, `create_install_key` when the load returns `InstallKeyUnrecoverable` and nothing is at the key path; its tests call `create_install_key` too. Only a not-found at the key path allows the create: an entry there, of any kind, stops the start with the load's own error. |
| `mootx01` Rust CLI (`install`, `upgrade`, the `codex memory` doctor) | Rust | Classification. It runs the orphan guard (§ 4.1) in `preference`, `serve`, `db`, `install` and `upgrade`, through `persistence_kit::check_pre_encryption_orphan`. `upgrade` also runs the conversion itself, through persistence-kit: it provisions the install key through `provide_install_key` (load it, or create it through `create_install_key`) and never deletes a key, stops the resident daemon if one serves the estate, removes any stale copy, exports, verifies and swaps, and restarts the daemon if it was running (on failure as well as success). It uses its own daemon trait. The crate's `migrate` and `DaemonControl` therefore have no production caller in Rust. `TrashItem` and `default_trash` are reached through persistence-kit's swap wrapper. R-33 assigns `remove_install_key` to the elevated `db delete` and to the `fail_closed` cleanup of `db create`, through PersistenceKit (R-34). Neither calls it yet. |

The scan (§ 8.6 step 3) is public in both ports and always compiled. It runs in these paths today. In Rust, `create_install_key` runs it. The products reach that through PersistenceKit's re-export, and `mootx01` `db`, `install` and `upgrade` mint through `provide_install_key`, which calls it. In Rust, PersistenceKit's `ensure_install_key` runs it after a failed read and before any write; it has no production caller (§ 12). In Swift, the directory forms `KeychainKeyStore.createFirstKey(inDirectory:)` and `loadOrCreateKey(inDirectory:)` run it on the mint branch only, and the maintainer tooling's `DatabaseKeyResolver` calls `loadOrCreateKey(inDirectory:)`. Swift `createInstallKey` is fenced (§ 8.9, H-1) and absent from every production build, so no production Swift code reaches the scan through it. The no-directory Swift forms `createFirstKey()` and `loadOrCreateKey()` do not run it. GeniusLocusKit's Swift `EstateOpenPosture` calls `createFirstKey()`, so its Swift first-key path does not scan; its Rust `provide_new_estate_key` calls `create_install_key`, which does (§ 8.6).

The orphan guard (§ 4.1) runs in these paths today. Swift: GeniusLocusKit's `EstateOpenPosture` (`resolveWithKeyOrigin`, `provideKeyWithOrigin`), PersistenceKit's `SQLiteShard` (`init`, `mergeShard`), and PersistenceKit's `SQLiteConnection` (`init`, `reopen`, and `reopenAfterGeometrySwap` in `SQLiteStorage+Geometry.swift`), each through `refusePreEncryptionOrphan`. Rust: PersistenceKit's `sqlite.rs` (`create`, `merge_shard`, and the row-crypto branch of `new`), each through `encryption.rs` `refuse_pre_encryption_orphan`; GeniusLocusKit's `estate_open_posture.rs` `resolve_file_with_key_origin`, which calls `check_pre_encryption_orphan` directly; and the `mootx01` commands `preference`, `serve`, `db`, `install` and `upgrade`, which call `persistence_kit::check_pre_encryption_orphan`. Rust `decide_file_key`'s `Empty` arm does not call it (§ 12; INTERFACE caller duty 12).

Layering: this library sits below every consumer above and depends on none
of them.

---

## 4. Classification

`detectEstateFileState` / `detect_estate_file_state` reads the first 16
bytes of the file and compares them with the plaintext SQLite magic: ASCII
`SQLite format 3` followed by one zero byte. SQLCipher encrypts page 1,
header included, so an encrypted database never matches.

| What is at the path | State |
|---|---|
| Nothing | `absent` |
| A directory | `absent` |
| A path whose `lstat` fails with an error other than not found (for example `EACCES` behind a directory without search permission, `ENOTDIR` under a regular file, `ELOOP`, `ENAMETOOLONG`, `EIO`) | `ciphertext` (C-2, C-4 step 1) |
| A readable file whose first 16 bytes are the magic | `plaintext` |
| A readable file of at least 16 bytes without the magic | `ciphertext` |
| A zero-length regular file with one link (unix; C-3 for Windows), whose `-wal` and `-journal` siblings are each absent or a zero-length regular file with one link | `empty` |
| A zero-length regular file whose `-wal` or `-journal` sibling is not absent and is not a zero-length regular file with one link, or cannot be checked | `ciphertext` |
| A zero-length regular file with more than one link (another name for the same file exists) | `ciphertext` (R-55) |
| A file of 1 to 15 bytes | `ciphertext` |
| A file that exists but cannot be opened or read | `ciphertext` |
| A symbolic link to a regular file | classified by the target's bytes, as in the rows above (links are followed for reading); a target of 1 to 15 bytes is `ciphertext` |
| A symbolic link to a zero-length file, regular or not (`/dev/null`) | `ciphertext` (R-46); only the path itself can be `empty` (C-3) |
| A FIFO, socket or device at the path itself | `ciphertext`, decided by `lstat` without opening it |
| A symbolic link to a FIFO | `ciphertext`, without reading: the open uses `O_NONBLOCK`, so it does not block, and `fstat` finds no regular file (C-4). A FIFO holding the magic is not `plaintext`. |
| A symbolic link to a socket, a character or block device (a terminal among them, opened with `O_NOCTTY`, R-67), or any other entry that `fstat` does not report as a regular file | `ciphertext`, without reading (C-4 step 5). Step 4 opens the target first, so for a device that open and its close run before step 5 refuses it; § 12 records this residual. |
| A dangling symbolic link, or a link to a directory | `ciphertext` (an entry exists at the path): the open fails for a dangling link, and `fstat` finds a directory for a link to one (C-4 steps 4 and 5) |

Rules:

- **C-1.** Classification reads bytes. It never opens a SQLite connection.
  A connection cannot classify a file whose key the caller lacks, and
  "try a keyed open and catch the error" turns an unrelated failure into
  a wrong answer.
- **C-2.** Any file that exists and is not understood is `ciphertext`,
  never `absent`. `absent` tells a caller to create an estate, and a
  caller must never create one on top of a file it does not understand.
  The one exception is a real directory at the path, which is `absent`:
  it is not a database in any form, and an estate file cannot be created
  over it. A file of 1 to 15 bytes holds bytes that may be the start of an
  estate, so it is `ciphertext`, never `empty`. A path whose `lstat` fails
  for any reason other than not found is `ciphertext` for the same reason: the
  entry may exist, and the check could not see it (C-4 step 1).
- **C-3. `empty` is a new database (R-38).** A zero-length regular file
  holds no data, and SQLite opens it as a fresh database. A caller opens an
  `empty` file as a NEW estate: keyed when the install has a key, plaintext
  otherwise (R-32). It is never a conversion source: `plaintext` is the only
  state `migrate` and the export accept (§ 5.1). A second hard link makes the
  file `ciphertext` (R-55): the key would then be written into an inode that
  another name also reaches. `empty` needs all of these, and anything else
  that reads zero bytes is `ciphertext`:
  1. `lstat` on the path itself says a regular file of length zero with one
     link, `st_nlink == 1` (R-46, R-55). A symbolic link is never `empty`, so
     no estate is created through a link; this matches K-3, under which links
     are not followed at the key path.
  2. `fstat` on the opened file says a regular file of length zero with one
     link, and on unix it names the same file as the `lstat` (same device and
     inode), so a link put in place between the two calls is not followed into
     `empty`. Windows has no stable file identity or link count in the Rust
     standard library (`number_of_links` is unstable), so the Rust port checks
     only the type and length there, with neither identity nor link count.
  3. `<path>-wal` and `<path>-journal` are each absent or a zero-length regular
     file with one link, each checked by `lstat` (security review F3, R-55). Unix
     checks `st_nlink == 1`. Windows Rust checks only that the sibling is a
     zero-length regular file, because std exposes no link count (C-3 item 2).
     SQLite reads those siblings when it opens the path and may replay or
     discard them, so a zero-length estate beside a sibling that holds anything
     is not a new database. A sibling that is a hard link to another file would
     let SQLite write keyed frames into that file, so it also makes the state
     `ciphertext`. So does a sibling that is a symbolic link, a directory or
     another entry, a regular file with more than one link, or one that cannot
     be checked for a reason other than "not found".
- **C-4. Reading order.** Both ports classify in this order. The first step
  that decides the state ends the check.
  1. `lstat` the path, which does not follow links. A failure that reports
     not found (Swift `errno` `ENOENT`; Rust `io::ErrorKind::NotFound`) is
     `absent`. Any other failure is `ciphertext`, as C-2 requires, because the
     entry may exist. Examples are `EACCES` behind a directory without search
     permission, `ENOTDIR` under a regular file, `ELOOP`, `ENAMETOOLONG` and
     `EIO`. On Windows, a path under a regular file reports
     `ERROR_PATH_NOT_FOUND`, which Rust maps to not found, so that path is
     `absent` there and `ciphertext` on unix. The Windows result follows from
     the error the operating system reports; it is not a gap in this rule.
  2. A real directory is `absent`.
  3. An entry that is neither a regular file nor a symbolic link (a FIFO, a
     socket, a device) is `ciphertext`, and is not opened. Opening a FIFO for
     reading blocks until a writer appears.
  4. Open the path read-only, following links, with `O_NONBLOCK`, `O_NOCTTY`
     and `O_CLOEXEC` (R-67). Swift names the flags `estateHeaderOpenFlags`
     (`O_RDONLY | O_NONBLOCK | O_NOCTTY | O_CLOEXEC`). Rust opens with
     `ESTATE_HEADER_OPEN_FLAGS` (`O_NONBLOCK | O_NOCTTY`), and std adds
     `O_CLOEXEC`. `O_NONBLOCK` keeps a link to a FIFO with no writer from
     blocking. `O_NOCTTY` keeps a link to a terminal from making that terminal
     this process's controlling terminal; step 5 refuses the terminal before any
     byte is read. A failed open, such as one on a dangling link, is
     `ciphertext`.
  5. `fstat` the opened descriptor. A failure is `ciphertext`. A descriptor
     that is not a regular file is `ciphertext`, and no byte is read. This
     covers a link to a directory, a FIFO, a socket, a character or block
     device (a terminal among them), and `/dev/null`.
  6. Read up to 16 bytes, looping on short reads until 16 bytes or end of
     file. A read error is `ciphertext`.
  7. Zero bytes: `empty` only when the `lstat` record is a regular file of
     length zero with one link, the `fstat` record names the same file and
     also has one link (C-3 item 2; on Windows, type and length only), and the
     siblings hold nothing (C-3 item 3). Otherwise `ciphertext`.
  8. One to fifteen bytes: `ciphertext`. Sixteen bytes: `plaintext` when they
     equal the magic, otherwise `ciphertext`.

  Only a regular file that the path reaches, through a link or not, is ever
  read. So a link to a FIFO that holds the magic is `ciphertext`: steps 3 and 5
  decide it before any byte is read. The header read follows links, unlike the
  key read, which does not (§ 8.2).

  Steps 1 and 4 are separate system calls, so the path can change between them
  (§ 12). The state then describes the file that step 4 opened. Step 5 refuses
  any non-regular file before a read; step 4 has already opened it, so for a
  device the open and the close run first (§ 12). Step 7 gives `empty` only when
  the opened file is the file `lstat` saw, with one link.

  A caller that gets `ciphertext` for a path it could not check must not create
  an estate there. GeniusLocusKit's `EstateOpenPosture` mints no key and
  creates no estate at that path in either port; it loads only an existing key,
  and the ports look for it in different places:
  - Rust `EstateOpenPosture`: for a registered record with a key file beside
    the database, the posture is existing encrypted. A transient record is
    never given the key file (except in a `harness-keyfile` build, which uses a
    key file beside the database for any record kind), and a registered record with no key file is
    refused with `EncryptedEstateKeyMissing`.
  - Swift `EstateOpenPosture`: for a registered record with an existing
    Keychain key, the posture is existing encrypted. A transient estate is
    refused with `encryptedEstateKeyMissing` whether or not a key exists for
    the path, and a registered record whose Keychain item is missing fails
    closed with the same error.

  With a key present, the posture is existing encrypted and the SQLite open
  that follows fails on the path. The refusal says the key is missing (Rust:
  the key file beside the database; Swift: the Keychain item); it does not say
  that the path could not be checked.

  The `mootx01` consumers listed in § 3 that classify an estate path take the
  same `ciphertext` result and read it as an encrypted estate. `upgrade` records `Encrypted` in the estate manifest when
  it refreshes it, and its offer to encrypt returns without acting.
  `install --no-encrypt` prints that the existing estate is already encrypted
  and was ignored, except when the `ciphertext` result is for a path that could
  not be checked (a dangling link, a directory, a device, a link to a FIFO, a
  file whose header cannot be read): there it prints that the existing estate
  "cannot be checked", that `--no-encrypt` was ignored and that nothing was
  changed, and it does not say the estate is encrypted. The `codex memory` doctor prints the estate at rest as
  `encrypted/ciphertext`. Both ports of each command behave this way.

### 4.1 Pre-encryption orphan guard (R-93)

`checkPreEncryptionOrphan(at:)` (Swift, on `EstateEncryptionMigrator`) and
`check_pre_encryption_orphan(path)` (Rust, at the crate root) refuse an estate
whose canonical path is missing, resolves to a zero-length regular file (directly
or through a symbolic link), or is a dangling symbolic link, while
`<estate>.pre-encryption` exists. The
aside is the recovery file of a swap that did not finish (§ 5.3). No swap
removes the canonical entry before its rename, on any platform (§ 5.3 step 3),
so a swap that stops partway leaves the canonical path in place. The guard
refuses this state whatever produced it. The refusal names the aside, and
the open never creates a new estate at the canonical path in its place (R-93).
An empty file is no estate: a zero-length regular file at the canonical path
counts as missing (ruling 1, T13), because without the guard the open would
build a new estate in that file. A dangling symbolic link at the canonical path,
and a symbolic link to a zero-length file, count as missing too (T6, T15): the
open would create the link's target as a new estate there.

The guard is additive. `EstateFileState` and `detectEstateFileState` are not
changed: the classifier still reports a missing canonical path as `absent`, as
vector T3 pins. The check runs the following steps, identically in both ports.

0. Build the aside path with the aside builder (below). If it gives none,
   the check returns Ok and makes no probe at all.
1. `stat` the canonical path as given, following symbolic links (Swift `stat(2)`,
   Rust `std::fs::metadata`). The probe uses the path text the caller passed, and
   does not canonicalise it. `ENOENT` (Rust `ErrorKind::NotFound`) covers an
   absent path and a dangling symbolic link (T6): go to step 2. A regular file of
   length zero, reached directly or through a symbolic link: go to step 2
   (ruling 1, T13, T15). Any other success passes: a non-empty regular file, a
   directory, a FIFO or another kind, each reached directly or through a symbolic
   link. Any other failure passes, including `ELOOP` (a symbolic link loop),
   `ENOTDIR`, `EACCES` and `ENAMETOOLONG`. The passing entries are not proven
   absent, and § 4 gives the classifier's state for them.
2. `lstat` the aside path, built by the aside builder from the same path
   (step 0), with exactly those bytes. The aside is the canonical path's last
   component with exactly `.pre-encryption` appended, in the same directory.
   Trailing `/.` and `/` are dropped before that, so they refuse (T12). A `..`
   after a symbolic link is kept as written: the kernel resolves it through the
   link's target, and the `lstat` looks there (T17). `ENOENT` (NotFound): Ok.
   Any success, including a dangling symbolic link: refuse. Any other failure:
   refuse, because an entry may be there.
3. No other name is looked at. The `-wal`, `-shm` and `-journal` siblings of
   either name and the `.encrypting` copy are never consulted (R-92 filter
   discipline, § 4).
4. The check is read-only. It creates, opens, renames or removes nothing, so a
   refusal leaves the directory listing as it was.

The refusal is `MigrationError.preEncryptionOrphan(recovery:)` in Swift and
`MigrationError::PreEncryptionOrphan { recovery }` in Rust. `recovery` holds the
aside path text: Swift the builder's String, Rust the builder's path through
`display()`. Rust's `display()` is lossy for a non-UTF-8 path; that is accepted
(§ 12). The refusal has no `sqlite` step and carries no key material (ER-1).

The message is one line with no newline, and it is byte-identical in both ports
(Swift `description`, Rust `Display`). Only `<recovery>` is interpolated, and it
is not escaped (ER-3):

    the estate file is missing and <recovery> holds the estate as it was before encryption. MOOTx01 will not create a new estate in its place. Nothing was written. Rename <recovery> back to the estate's own name, without the .pre-encryption suffix, then start again.

**Aside builders.** Two public builders give the aside in both ports, so a
caller outside this kit that names an estate's aside or its siblings (the
uninstall stop's list of an estate's files inside the tree, INSTALLER_INTERFACE)
names the files the guard probes (ADR 0102, ADR 0116):

- The aside: Swift `EstateEncryptionMigrator.preEncryptionAsidePath(for:)`, on
  the path text as given; Rust `estate_encryption::pre_encryption_aside(path)`.
- The aside with its `-wal` and `-shm` siblings, in that order: Swift
  `EstateEncryptionMigrator.preEncryptionAsideFiles(for:)`, giving
  `PreEncryptionAsideFiles` (`aside`, `wal`, `shm`); Rust
  `estate_encryption::pre_encryption_aside_files(path)`, giving
  `PreEncryptionAsideFiles` with the same three paths. Each sibling is the
  aside's text (Rust: its bytes) with `-wal` or `-shm` appended. It gives none
  exactly when the aside builder does.

Inside this kit the swap (§ 5.3, step 1) and the encrypting-path check (§ 5,
M-4) build the aside and its siblings from the estate path they are given, not
through the builders (ADR 0116). Neither builder uses `standardizedFileURL`, and
neither changes the private Rust `sibling`, which nine other callers still use.
The aside builder's rules, in both ports:

- A relative path is joined to the current directory first, so the aside is
  absolute. Swift reads the directory with `getcwd`, Rust with
  `std::env::current_dir()`. If the current directory cannot be read, the path is
  used as given. The same relative input and current directory give the same
  aside text in both ports, and the recovery text names that aside.
- An empty path gives none, before any join.
- Empty components and `.` components are dropped.
- `..` components are kept as written. The kernel resolves them at the `lstat`,
  so a symbolic link in a directory component is followed, not resolved as
  text.
- If no component is left, or the last component left is `..`, the result is
  none.
- Otherwise the aside is the remaining directory components (keeping the leading
  `/` of an absolute path), then `/`, then the last component, then
  `.pre-encryption`.

The builder vectors are one table, the same in both ports' tests:

| Vector | Input path | Aside, or none |
|---|---|---|
| B1 | `/d/estate.sqlite` | `/d/estate.sqlite.pre-encryption` |
| B2 | `/d/estate.sqlite/` | `/d/estate.sqlite.pre-encryption` |
| B3 | `/d/estate.sqlite/.` | `/d/estate.sqlite.pre-encryption` |
| B4 | `/d//estate.sqlite` | `/d/estate.sqlite.pre-encryption` |
| B5 | `/d/./estate.sqlite` | `/d/estate.sqlite.pre-encryption` |
| B6 | `/d/sub/../estate.sqlite` | `/d/sub/../estate.sqlite.pre-encryption` |
| B7 | `/d/estate.sqlite/..` | none |
| B8 | `/d/..` | none |
| B9 | `/` | none |
| B10 | `""` (empty) | none |
| B11 | relative `a/estate.sqlite` | `<cwd>/a/estate.sqlite.pre-encryption` |
| B12 | Rust, unix only: bytes `/d/est\xffate` | the same bytes with `.pre-encryption` appended |
| B13 | relative `./x` | `<cwd>/x.pre-encryption` |
| B14 | relative `a/../x` | `<cwd>/a/../x.pre-encryption` (`..` kept as written) |
| B15 | relative `x/..` | none |

B12 has no Swift vector: APFS cannot name a non-UTF-8 file, so the case cannot
arise in Swift.

The relative vectors B11, B13, B14 and B15 are joined to the current directory first.

The vectors that pin each step are the contract vectors listed in § 10 and the
builder vectors above.

---

## 5. The conversion

`migrate(estate, key, daemon, trash)` runs these steps in this order. Step 0,
the engine check of § 5.0, runs before any other step and refuses without
changing anything.

| # | Step | On failure |
|---|---|---|
| 0 | Engine check: the linked SQLite version is at least the port's floor, and a cipher is linked (§ 5.0). | Refuse with `sqliteVersionBelowFloor` or `cipherNotLinked`. Nothing is read, created, removed or stopped. The daemon is not queried. |
| 1 | Delete any `<estate>.encrypting` copy with its `-wal`, `-shm` and `-journal` (`remove_database`; Swift `removeDatabase(at:)`). Only an entry that is not a directory is removed, and a symbolic link is unlinked, never followed; a directory at any of the four names is left in place (§ 7). A copy left by an interrupted run is never trusted or resumed. The `-journal` is removed too, because step 3's export refuses to run beside a stale one. | — (M-4 refuses before this step when a directory is at `<estate>.encrypting`, `<estate>.encrypting-journal`, `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm`). |
| 2 | If the daemon is running, stop it. | Refuse with `swapFailed` ("would not stop; nothing was changed"). Nothing has been touched. |
| 3 | Export: § 5.1. | The destination is removed only if the export created it (§ 5.1 step 9); daemon restarted; error returned. |
| 4 | Verify: § 5.2. | Copy deleted; daemon restarted; error returned. |
| 5 | Swap: § 5.3. | Unwound to the plaintext original; a directory at a swap name is kept, and the swap ends in S-1 (§ 5.3, R-213, R-243); daemon restarted; error returned. |
| 6 | If the daemon was running, start it again. | Reported in `SwapOutcome.daemonRestarted`; the migration has still succeeded. |

- **M-1. The daemon stops before the export.** If it stopped only at swap
  time, a row written after the copy was taken would exist only in the
  original, which then leaves the canonical path. With the daemon stopped
  first, the copy holds every committed write.
- **M-2.** The key is supplied by the caller. The conversion never reads
  or writes a key itself. This library never reads or writes the macOS
  Keychain; the Swift product key lives there, owned by PersistenceKit
  (§ 8.1, K-8). The Rust key file and its backup are this library's custody
  functions (§ 8), and a caller obtains the key from them before it calls
  `migrate`.
- **M-3.** On any failure in steps 3–5, the daemon is started again over
  the plaintext original before the error returns.
- **M-4. A directory at an encrypting path refuses before anything runs.**
  `migrate` checks five names with `lstat`, never following a link, in this
  order: `<estate>.encrypting`, `<estate>.encrypting-journal`,
  `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` and
  `<estate>.pre-encryption-shm`. The first that is a directory refuses with
  `encryptingPathIsDirectory(path:)` (Rust
  `EncryptingPathIsDirectory { path }`). `path` is that directory's path text,
  not escaped (ER-3). The message is byte-identical in both ports:
  `refusing to migrate: {path} is a directory, not a leftover encryption copy. MOOTx01 never deletes a directory there. Nothing was changed. Move it aside, then start again.`
  The check runs after the engine check of § 5.0 (step 0) and before step 1, and
  before the daemon is queried or stopped. The three `<estate>.pre-encryption`
  names are the swap's own (§ 5.3), and each is checked whether or not the
  original has that sibling. On refusal nothing is removed or created, the
  daemon is never queried, stopped or started, the estate file's bytes are
  unchanged, and the directory and its contents are intact. A symbolic link is
  not a directory for this check, even one that points at a directory: step 1
  unlinks it as before, and a link at a swap name is unlinked, never followed,
  by the swap's own pre-clean (§ 5.3 steps 1 and 2, § 7). A directory at
  `<estate>.encrypting-wal` or `<estate>.encrypting-shm` is not checked here.
  The export refuses it as an existing destination (§ 5.1 step 5, vector T8 of § 10), and M-3 applies. The
  guard is in `migrate` only. The public reporting swap does not run it, and
  neither does the Rust `mootx01 upgrade` route through PersistenceKit, which
  reaches only the swap. A directory at a swap name there makes the swap end in
  S-1, with the directory kept (§ 5.3, S-1): at `<estate>.pre-encryption-wal` or
  `-shm` it is refused by § 5.3 step 1 whether or not the original has that
  sibling (R-243), and at `<estate>.pre-encryption` the step 2 link fails. § 12
  records the Rust `mootx01 upgrade` path, which does not call `migrate`.

### 5.0 The engine check

`migrate`, `exportEncryptedCopy` (Rust `export_encrypted_copy`) and
`verifyEncryptedCopy` (Rust `verify_encrypted_copy`) each run the engine check
first, before the encrypting-path guard of M-4, before any classification, and
before any file is opened. It has two parts, in this order.

1. **Version.** The linked SQLite version number must be at least the port's
   floor. Swift reads `sqlite3_libversion_number()`; Rust reads
   `rusqlite::version_number()`. A lower number refuses with
   `sqliteVersionBelowFloor(linked:floor:)` (Rust
   `SqliteVersionBelowFloor { linked, floor }`).
2. **Cipher.** `PRAGMA cipher_version` runs on a private `:memory:` connection,
   which is closed at once. A NULL, absent or empty result refuses with
   `cipherNotLinked`. The check exists because `PRAGMA key` on a build with no
   cipher is accepted and ignored: an estate written by such a build is
   plaintext, and every call reports success. The live check opens no file. A
   failure to open or query that connection refuses with
   `sqlite(step: "cipher check", detail: <SQLite's message>)`.

The version number is encoded as `X * 1_000_000 + Y * 1_000 + Z` and dotted by
integer division: `X.Y.Z`. The messages are identical in both ports, one line
each, with the numbers filled in:

- `the linked SQLite is 3.39.4 (3039004), below 3.53.1 (3053001), the lowest version this build supports; nothing was read or written`
- `the linked SQLite has no cipher: PRAGMA cipher_version returned nothing, so an estate written now would be plaintext; nothing was read or written`

The first is the pinned vector of test F3: a linked 3.39.4 against a floor of
3.53.1. Both numbers are the vector's inputs, chosen as a version below the
floor; neither port links 3.39.4. Each port's floor and the measured versions it
rests on:

| Port | Linked today, measured | Floor | Constant |
|---|---|---|---|
| Swift | SQLite 3.53.1 (`sqlite3.h:149`, `SQLITE_VERSION_NUMBER` 3053001); SQLCipher 4.16.0 (`sqlite3.c:110718`). The vendored amalgamation at `packages/libs/SQLCipher` (ruling R-43). CommonCrypto (Apple crypto). | 3.53.1 (3053001) | `EstateEncryptionMigrator.sqliteVersionFloor` |
| Rust | SQLCipher 4.16.0 / SQLite 3.53.1 from `packages/libs/SQLCipher` via the `sqlcipher` crate: the same bytes as Swift (`sqlite3.h:149`, `SQLITE_VERSION_NUMBER` 3053001; `sqlite3.c:110718`). OpenSSL (vendored `openssl-sys`) crypto. rusqlite 0.31, features `sqlcipher`, `limits` and `modern_sqlite`. | 3.53.1 (3053001) | `SQLITE_VERSION_FLOOR` at the crate root |

**Basis of each floor.** The floor is the version the gate ran against. It is
not a lower version shown to work, because no older SQLite was built or tested.
A lower floor needs its own measured build.

**Dependent features.** The floor names a SQLite version and a SQLCipher
version together.

- SQLCipher 4.16.0 is the cipher both ports write and read, with the same
  version-4 page format. Swift's build uses CommonCrypto; Rust's uses OpenSSL.
  The fixtures of § 10.2 assume its 4096-byte page size. The cipher check does not verify the SQLCipher major
  version: it checks that a cipher is linked and non-empty. A different major
  version is caught by the fixture gate, not by this check.
- The zone's SQL calls the JSON functions `json_valid`, `json_type` and
  `json_extract` (the manifest check). SQLite built them in from 3.38.0; this
  is from SQLite's release notes and was not re-measured here. A build below
  3.38.0 would also need JSON compiled in, and no such build is claimed.

**Equality in the suite, a minimum at run time.** At run time the check passes
any linked version at or above the floor. Test F4 asserts that the linked
version equals the floor exactly, so a change of linked engine fails the suite
until this section, the constant and that port's row of the table are updated
together.

**Three runs in one `migrate`.** `migrate` calls export and verify, so the
engine check runs three times in one call: its own, the export's, and the
verify's. Each is one version read and one private in-memory connection. The
result does not change between them.

**The keyed-open cipher check.** A keyed open proves that the cipher is active
before any write. `requireCipherActive(_:schema:)` (Rust `require_cipher_active`)
is public. It runs `PRAGMA <quoted schema>.cipher_status`, with the schema quoted
as an identifier (Swift `sqlIdentifierQuoted`, Rust `sql_identifier_quoted`), and
passes only when the first column of the first row is exactly the text `1`. The
decision is `checkCipherStatus(_:schema:)` (Rust `check_cipher_status`). A NULL or
no row, the text `0`, the empty text, and the near misses ` 1`, `01` and `true` all
refuse with `cipherInactive(schema:)` (Rust `CipherInactive { schema }`). The
message is pinned and identical in both ports. The schema is shown escaped for
display (§ 7.1):

- `the cipher is not active on schema main after keying: PRAGMA cipher_status did not return 1, so a write would be plaintext; the open was refused before any write`

The cipher step above (`PRAGMA cipher_version`, item 2) is not a substitute. It
answers without a codec, so it cannot show that a keying activated one. The check
runs in two places. `openRaw` (Rust `open_raw`) runs it on `main` immediately after
a `PRAGMA key` succeeds, before any other statement. The export runs it on
`encrypted` immediately after the ATTACH and before `sqlcipher_export` (§ 5.1
step 8). A refusal writes no page: the keyed open closes its connection, and the
export fails step 8, after which step 9 removes the copy (§ 7).

The check exists for K-333. SQLCipher's first initialisation can record success
with no codec when its shield-mask allocation fails. `PRAGMA key` and
`ATTACH ... KEY` then both succeed, and a database is written in plaintext for the
life of the process. The check refuses that keying before any write. A process
whose initialisation failed this way refuses every keyed open until it restarts,
and that refusal is correct (R-245, item 2).

The check is permanent (R-245). The vendored SQLCipher stays unpatched, so an
upgrade is a plain replacement, and the check stays after any SQLCipher upgrade,
because it guards any keying that leaves no codec, not only this path. Callers
outside this zone that key their own connections can call `requireCipherActive`
(Rust `require_cipher_active`) after their own keying.

**A refusal changes nothing.** A refusal reads, creates, removes and stops
nothing, and queries no daemon. In `verifyEncryptedCopy` the check sits outside
the do block whose catch removes the copy (V-3, § 5.2), so an existing copy
survives a refusal byte for byte.

**The SQLite initialisation refusal (both ports).** The return code of the first
`sqlite3_initialize()` is recorded once per process. Swift records it in
`EstateEncryptionMigrator.sqliteInitializeResult`, an internal `static let`
evaluated on first use. Rust records it in a `OnceLock<i32>`, read through the
crate-internal `sqlite_initialize_result()`. Before every open, the public entry
point reads the recorded code: Swift `sqliteOpenV2`, Rust `sqlite_open_v2` (§ 7).
If the code is not `SQLITE_OK`, nothing is opened: Swift sets the handle to nil
and throws `sqliteInitializeFailed(rc:)`; Rust returns
`Err(MigrationError::SqliteInitializeFailed { rc })` (§ 6). Every SQLite open in
EstateEncryption's production Swift sources and every Rust connection open in
the zone, including unit tests, integration tests and `rust/examples/digest.rs`
with its modules under `rust/examples/digest/`,
routes through its port's entry point.

The refusal reaches the caller unchanged at each of the three production opens:
the `:memory:` connection of the cipher step of the engine check above (item 2,
`liveCipherVersion` / `live_cipher_version`, reached by `checkLinkedEngine` /
`check_linked_engine`); the `estate.json` check that `encryptedEstate(in:)` /
`encrypted_estate_in` and the install-key create run (`manifestRecordsEncrypted` /
`manifest_records_encrypted`, § 8.6 step 3); and `openRaw` / `open_raw` (§ 7).
It is not a `sqlite` error with a step name such as `cipher check`, and it is not
a manifest or install key error. "The caller" is the direct caller of these
EstateEncryption entry points, and this paragraph governs only what EstateEncryption
returns. A zone that opens through them maps the refusal into its own error type
under its own SPEC. PersistenceKit does this: its open entry point rethrows the
refusal as `StorageError.sqliteInitializeFailed(rc:)` /
`StorageError::SqliteInitializeFailed { rc }`, with the same rc
(PERSISTENCEKIT_SPEC B-12, R-272). rusqlite 0.31 does not assert the initialisation
return code on SQLite 3.7.0 and later; Rust needs its own recorded-result entry
point for that reason (§ 9 P-10). The recorded code does not change. `sqlite3_open_v2` and `sqlite3_auto_extension` each call `sqlite3_initialize()` themselves when no initialisation has run, and that implicit call records nothing, so a scan for raw opens alone does not see it. A later
`sqlite3_initialize()` can return `SQLITE_OK` after a failed one, because SQLite core sets
its initialised flag before SQLCipher's extra initialisation finishes, so a later call can
mask that failure (K-294). The refusal therefore holds for the life of the process, and a
caller must not retry. K-333, a silent success with no codec, is a separate case: the keyed-open
cipher check above refuses it. The refusal opens nothing,
so the rule that a refusal changes nothing applies to it. After initialisation,
`sqlite3_config` returns `SQLITE_MISUSE` for every option except `SQLITE_CONFIG_LOG` and
`SQLITE_CONFIG_PCACHE_HDRSZ`, which SQLite accepts after initialisation. No first-party Swift
code calls `sqlite3_config` today, and none may be added after an open, for any option.

**Double-quoted strings are off on every routed open (both ports).** SQLite's
`SQLITE_DBCONFIG_DQS_DML` and `SQLITE_DBCONFIG_DQS_DDL` settings decide whether a
double-quoted word that no column answers is read as a string literal. SQLite's
default leaves both on. This change does not verify that the vendored SQLCipher
build keeps that default; the D1 and D2 vectors (§ 10) refuse with the setting
off whichever default applies, so they do not establish it. After a successful
open, and before the connection is returned, both public entry points call
`sqlite3_db_config` once for DML and once for DDL, each with the integer 0. Swift
cannot call the variadic `sqlite3_db_config`, so the call goes through a fixed-arity
C shim, `ee_sqlite_disable_dqs`, in the package-private target
`EstateEncryptionSQLiteConfig`. The shim is not a package product and adds no
public Swift or Rust API. `sqlite3_db_config` is a per-connection call and is a
different function from `sqlite3_config`. The ban above on `sqlite3_config` is
unchanged and applies to every option.

Each leg reads back the effective value SQLite writes to the output. A
configuration failure after a successful open closes that connection and returns
no handle. Swift sets the handle to nil, closes it, and returns the failed
configuration call's own non-OK code. If the call returns `SQLITE_OK` but the
readback still reports the setting enabled, Swift returns `SQLITE_ERROR` instead.
On both paths `sqlite3_open_v2`'s success code is not returned. Rust drops the new
connection and returns the inner rusqlite `SqliteFailure` error, which carries the
failed call's code, or `SQLITE_ERROR` for a setting still reported as enabled. It is
not the outer init error. A setting still reported as enabled after its call is the
same kind of failure, and the connection is closed on that path too. The
configuration step runs only after the init check passes, so an init refusal
configures nothing, closes nothing, and touches no file (§ 6). A configuration
failure can happen after the file has been created, so a refused open may leave a
file at the path; the contract does not promise that it is removed. An ordinary
engine-open failure keeps its current semantics: no configuration runs, and in
Swift the caller keeps ownership of whatever handle the open wrote. Swift returns
the `sqlite3_open_v2` code unchanged; it opens without `SQLITE_OPEN_EXRESCODE`, so
that is a primary result code. Rust returns the inner rusqlite `SqliteFailure`
error with its extended code reduced to the primary code (`code & 0xff`), so both
ports report the same code for the same failed open. From rusqlite 0.44, rusqlite
turns on extended result codes before every open on SQLite 3.37 and later, so
without the reduction a Rust failed open would report an extended code. rusqlite
0.31 turned them on only after a successful open. The configuration-failure and
init-refusal errors above are not reduced. The contract does not promise that every failed open leaves no file. D4
proves one case only: a read-write open without the create flag, whose parent
directory does not exist, returns `SQLITE_CANTOPEN` (Swift) or the inner
`CannotOpen` (Rust) and creates nothing at the path.

What this changes, and what it does not. The setting removes one permissive form,
double-quoted string literals, from connections this zone opens through these entry
points. It restricts accepted SQL. It is not a guarantee that SQLite's parser is
immune to malformed or hostile SQL, and it does not reach the SQLCipher codec or a
connection that was not opened through these entry points. Stored schema that
relies on a double-quoted string literal, such as a CHECK constraint or a view or
trigger body that names one, may fail to load or refuse on replay under the new
setting. Such an estate needs a migration through `mootx01 upgrade`, the only
migration vehicle. The guard is not relaxed to accept legacy DDL.

**R-89 and the system SQLite.** Ruling R-89 states that Swift uses the system
SQLite. That premise is false. Both ports link the vendored SQLCipher
amalgamation (§ 3). Neither port uses a system SQLite, so the floor is the
linked version and nothing else. The correction is raised with the rulings owner. This
document does not edit the rulings record.

**R-100.** Ruling R-100 moves Rust to the vendored SQLCipher
4.16.0 on SQLite 3.53.1, the engine Swift links, and R-101 names the `sqlcipher`
crate as the way Rust links it. The Rust floor `SQLITE_VERSION_FLOOR` is
therefore 3_053_001, equal to Swift's `sqliteVersionFloor`. They stay two
constants, one named place per port: each port's floor is the version that
port's gate ran against, and a future change of either engine edits that port's
constant, this section and the table above in one edit. Test F4 asserts that the
linked version equals the floor in each port.

### 5.1 Export

0. The engine check of § 5.0 runs first, before every item below.
1. Refuse any source whose classification is not `plaintext`, with
   `sourceNotPlaintext`. Every public export entry point checks this, even
   when its caller already has.
2. Refuse a key that is not 32 raw bytes, with `sqlite(step: "keying",
   detail: "the key is not a 32-byte raw key")`. That is the error `openRaw`
   and `open_raw` give for a bad key (§ 6, ER-1). The key is checked before the
   destination, so a wrong-length key gets the keying error whatever the
   destination is. The error never carries key bytes. The check is the key-hex
   helper of § 6 ER-1 (Swift `rawKeyLiteral(forKeyHex:)`, Rust
   `raw_key_literal`), run on the hex of the key. The literal it returns is the
   one the ATTACH of step 8 carries.
3. Refuse the destination, with `sqlite(step: "attach")`. The port-specific
   refusals and their order are in the two paragraphs below.
4. Refuse a destination that is the source database or one of its siblings, with
   `sqlite(step: "attach", detail: "the destination is the source database")`.
   The source family is the source and its `-wal`, `-shm` and `-journal` names.
   The destination is refused when it shares a device and inode with the source
   after symbolic links are followed, or when its resolved path is the source's
   resolved path or that path with a sibling suffix. The sibling names are
   compared whether or not the siblings exist, so a checkpointed WAL source,
   which has no sibling on disk, is still protected. The identical path, a
   symbolic link to the source, a hard link to it and a relative spelling of any
   of them (`./name`, `dir/../name`) are all refused. A destination whose parent
   does not exist is not in the source family.
5. Refuse a destination family where anything exists, with `sqlite(step:
   "attach", detail: "the destination already exists")`. The family is the
   destination and its `-wal`, `-shm` and `-journal` siblings, checked in that
   order. The check does not follow links, so a file of any content, a directory,
   a FIFO and a dangling symbolic link all count. Only absence counts as free:
   `ENOENT` in Swift, `NotFound` in Rust, and in Rust `InvalidInput` for a path
   that holds a NUL. Any other failure, such as `ENOTDIR` under a regular file,
   refuses with `sqlite(step: "attach", detail: "the destination could not be
   checked")`, because a path that cannot be checked is not shown to be free.
6. Open the source without a key. A failure here returns before anything is
   created.
7. Create the destination exclusively (`O_CREAT | O_EXCL`, mode 0644 before the
   umask). A file that appears after step 5 is refused with the step 5 detail.
   Any other create failure is refused with `sqlite(step: "attach", detail: "the
   destination could not be created")`. Right after the create, on unix, the
   new file's device and inode are compared with those of the source and of its
   `-wal`, `-shm` and `-journal`, each followed through links and tried under
   both the spelled and the resolved source path. A match means the destination
   spelled a source file in a way step 4's comparison of paths could not see: on a
   case-insensitive volume `S-WAL` names the file `s-wal` would name, though
   neither exists yet. The export removes the file it just created, which is
   empty and its own, and refuses with the step 4 detail (`the destination is
   the source database`). A check that cannot run is refused with `the destination
   could not be checked`. Steps 4 and 5 stay: they refuse without creating
   anything, and this check covers the one case they cannot. The export then
   records which of `-wal`, `-shm` and `-journal` are absent. The Rust port on
   Windows has no device and inode to compare, so this check passes there, as the
   hard-link comparison of step 4 does; on Windows only the path comparison of
   step 4 guards the source family.
8. Run `PRAGMA wal_checkpoint(TRUNCATE)` on the source. This folds the WAL into
   the main file, so the original is self-contained and no sibling file holds rows
   the main file lacks. Then `ATTACH '<destination>' AS encrypted KEY "x'<key hex>'"`
   onto the empty file step 7 created. Immediately after the ATTACH, and before any
   other statement or write to the copy, `requireCipherActive` (§ 5.0, § 7) checks
   schema `encrypted`: an inactive cipher fails step 8 with
   `cipherInactive(schema: "encrypted")`, and step 9 removes the copy. Then
   `SELECT sqlcipher_export('encrypted')`, which copies every table, index and
   trigger, row by row. Then the ROWID PASS, step name
   `rowid` (§ 10.1), rewrites each keyless, index-less rowid table of the copy with its
   source rowids, on the same connection and before the DETACH. The pass runs with
   `PRAGMA ignore_check_constraints = ON`, the flag `sqlcipher_export` copies under,
   and restores the value it read before the pass on every path, success or failure
   (A1). Each table it rewrote is then checked against the source by row count and by
   `quote()` of every visible column, matched on the rowid alias. A mismatch fails
   step 8 with `sqlite(step: "rowid", detail: "the rewritten rows of <name> differ
   from the source")` (A2, § 6). Any other constraint error the rewrite raises fails
   step 8 with SQLite's message (A3). Then `DETACH encrypted`. A failure in the ROWID
   PASS fails step 8, and step 9 removes the copy. The copy is byte-faithful or the
   export fails (§ 10.1, § 12).
9. If step 8 fails, remove what step 7 created: the destination, and each of
   `-wal`, `-shm` and `-journal` that was absent at step 7. Nothing else is
   unlinked. The removal is by path, which is racy only against a process that
   already has write access to the directory. That risk is accepted.

Step 0 (§ 5.0) runs before steps 1 to 5. Steps 1 to 5 run in this order in both
ports, and each runs before the export opens the source. Step 1 reads the source only to classify it. Steps 2 to 5
inspect the key, the destination path and the destination family, and nothing
else. A call that steps 1
to 5 refuse leaves the source and the destination directory exactly as they were.

Rust only, at step 3: a destination whose path is not valid UTF-8 is refused
with `sqlite(step: "attach", detail: "the destination path is not valid
UTF-8")`. A destination whose path is then empty is refused with
`sqlite(step: "attach", detail: "unrecognized token: \"'\"")`, the text Swift
gives for an empty path too. An empty path would otherwise ATTACH a private
temporary database and report a copy that was never written. Swift has no
non-UTF-8 case, because a Swift path is always a `String`. Rust does not refuse
a NUL at step 3. The NUL reaches SQLite at step 8, after step 6 has opened the
source and step 8 has checkpointed it. Step 7 does not create a file at a NUL
path, so the ATTACH reports SQLite's own error, and step 9 removes nothing
(§ 9 P-5, § 12).

Swift only, at step 3: a destination whose path, read with
`path(percentEncoded: false)`, holds a NUL or is empty is refused with
`sqlite(step: "attach", detail: "unrecognized token: \"<literal>\"")`, where
`<literal>` is the ATTACH string literal cut at the NUL: a single quote, then the
path up to the first NUL with each single quote doubled. That is the text Rust's
ATTACH reports for the same path (§ 12, ER-1). Foundation never passes a NUL on
to SQLite: depending on the URL, the NUL makes `path` empty (and the ATTACH would
name a private temporary database) or makes it read `%00` (and the ATTACH would
create a file of that name). An empty path has nothing before the NUL, so its
detail is `unrecognized token: "'"`, the same as Rust's. The refusal comes before
the export opens the source or creates or removes anything, so no file at the
cut or the `%00` spelling is touched.

If step 8 fails (the checkpoint, the ATTACH, the export or the DETACH), step 9
removes what step 7 created, so no partial ciphertext survives. Steps 1 to 6
remove nothing, and step 7 removes only the file it has just created when the
identity check refuses. A file already at the destination path, or at one of its
siblings, therefore survives every refusal in steps 1 to 5. A file that appears
at the destination path after step 5 is refused at step 7. A sibling that
appears after step 5 is recorded as present at step 7 and is never removed by
the export.

- **E-1. The clone is physical.** A logical re-import through the capture
  path would mint new row ids and lose trace rows, fingerprints and the
  Merkle rollup.
- **E-2. Keys are raw.** A key is 32 raw bytes, applied as `x'<hex>'`
  with no passphrase KDF, the same way PersistenceKit keys its
  connections.
- **E-3. The ATTACH is keyed.** The vendored SQLCipher rejects a keyless
  ATTACH when the main database reserves bytes per page, which Apple's
  `sqlite3` tool does. The export's ATTACH always carries a key, so it is
  not affected. Any keyless ATTACH added to this library would be.

### 5.2 Verification

`verifyEncryptedCopy` compares the plaintext original with the encrypted
copy in four layers. The first failure stops the check. Before layer 1, the
engine check of § 5.0 runs as step 0. It is not a layer, and it runs before the
copy is opened.

1. `PRAGMA integrity_check` on the copy must return exactly one row,
   `ok`. Row counts cannot see damage elsewhere in a page.
2. **Schema objects.** Every index, trigger and view (excluding SQLite's
   own objects, whose names start `sqlite_`), listed as `type:name`, must match between the two
   databases. A dropped index keeps every row and passes every count, but
   it changes retrieval.
3. **Every user table.** Every table in `sqlite_master` (excluding
   SQLite's own `sqlite_` tables) must have the same TOTAL row count in both databases.
   The list is read from the schema, never fixed in code, so a table added
   later is covered without a code change.
4. **The four headline counts.** TOTAL rows of `drawers`, `kg_facts`,
   `tunnels` and `recall_trace` are compared, then returned as
   `VerificationCounts` for display.

Rules:

- **V-1.** Counts are TOTAL counts, tombstoned rows included. A physical
  clone keeps every row, so the strictest number is the right gate.
- **V-2.** A missing table or a wrong key is an error, never a count of
  zero. A made-up zero could let a truncated copy "match" an empty table.
- **V-3.** Any failed layer deletes the copy before the error returns, so
  a later retry can never adopt a copy that failed. A read error is a failed
  layer too: when a headline table is missing from either database, layer 4
  deletes the copy as it does on a count mismatch. The original is never
  touched by verification. The step 0 refusal of § 5.0 is not a layer and
  deletes nothing: an existing copy is left byte for byte, because the engine
  check runs outside the block whose failure removes the copy.
- **V-4.** Table names read from `sqlite_master` come from the file being
  checked, so they are data, not trusted SQL. `countRows` quotes each as an
  SQL identifier with `sqlIdentifierQuoted` (double quotes, every embedded
  double quote doubled, compared scalar by scalar in Swift and byte by byte in
  Rust, so a quote followed by a combining mark is doubled too). Unquoted, a name such as `x" WHERE 0 --` would turn
  the count into a query that reports 0 for a table that holds rows. A name
  with a NUL cannot be quoted. SQLite rejects a schema holding one as
  malformed when the file is read, so verification fails closed before any
  count runs. Every text read in the gate (table names, schema object
  names, integrity findings) is decoded strictly as UTF-8. A value that is
  not valid UTF-8, or is NULL, fails the read; the bytes are never repaired
  to U+FFFD, because two names that differ in bytes could then collapse into
  one count key and one table would go uncounted. Every result loop must end
  at `SQLITE_DONE`; an error that ends a loop early (such as
  `SQLITE_CORRUPT`) fails the check rather than reading as a complete list.
  Names in the gate are identified, compared and ordered by their bytes in
  both ports. Swift `String` equality is Unicode canonical equivalence, so
  NFC `\u{E9}` and NFD `e\u{301}`, which SQLite keeps as two tables, would
  merge into one count key and one of them would never be counted. Swift
  keys the table counts by `TableName` (byte equality, hash and order) and
  compares schema objects as UTF-8 byte arrays; Rust's `BTreeMap<String, _>`
  and `String` comparison are already byte-wise. Both ports follow all of
  this.

### 5.3 Swap

Swapping is file work only. `migrate` owns the daemon. The order keeps a
complete, openable estate at the canonical path at every instant, even if
the process crashes:

1. Clear each sidelined name, then move the original's `-wal` and `-shm`
   siblings, if present, to it. The sidelined names are
   `<estate>.pre-encryption-wal` and `-shm`. For `-wal` and then `-shm`, step 1
   runs in this order, whether or not the original has that sibling (R-213,
   R-243, K-265):
   1. `lstat` the sidelined name, which does not follow links.
   2. If it holds a directory, refuse. The sibling is not probed or moved,
      nothing at that name is removed, and the swap ends in S-1 with the original
      at the canonical path and the directory kept with its contents. Any sibling
      already moved is moved back. The S-1 cause is exactly
      `could not clear {sidelined}: it is a directory`, in both ports, with no
      OS error text, with or without a sibling.
   3. Otherwise unlink the sidelined name by § 7's removal rule: a regular file
      is removed, and a symbolic link is unlinked and never followed. If nothing
      is there, that is not an error. The result is discarded.
   4. Probe the original's sibling with `lstat`, which does not follow links:
      - `lstat` succeeds: the sibling exists.
      - `lstat` fails with not found: there is no sibling, and nothing is moved.
        Go on to the next suffix.
      - `lstat` fails any other way: the sibling is treated as existing.
   5. If the sibling exists, rename it to the sidelined name. If the move fails,
      the swap unwinds as in S-1 with the cause `could not set aside {sibling}: {e}`.

   A link that cannot be followed, such as a dangling or looping link, is
   still a sibling.
   A sibling of any type, a directory included, is moved and never removed.
   The siblings are moved rather than deleted, so an unwind can move each back.
   One that cannot be moved back stays at its sidelined path, and the detail of
   S-1 names it.

   The sidelined name is examined before the sibling is probed, so the refusal
   of item 2 and the removal of item 3 hold on every route to the swap: `migrate`,
   the public reporting swap, and the Rust `mootx01 upgrade` through
   PersistenceKit. A regular file or link left at a sidelined name by an earlier
   failed swap is removed by the next swap even when the original has no such
   sibling (S-1). The directory check precedes the unlink and the move because
   `rename()` replaces an empty directory with a directory, so an empty directory
   at the sidelined name would otherwise be deleted by moving a directory sibling
   onto it.

   A directory at the original's own `-wal` or `-shm` is a sibling under the
   `lstat` rule of item 4. It is moved to the sidelined name, and step 4 hands it
   to the trash seam with its contents. S-2a reports it. Neither the swap nor
   either default seam deletes it: the default seam moves it to the Trash, where it
   can be restored, or keeps it at the sidelined name (§ 5.4). What a caller-supplied
   seam does with it is that caller's contract.
2. **Hard-link** the original to `<estate>.pre-encryption`. The
   original's bytes now have two directory entries, so replacing the
   canonical entry cannot orphan them. Before the link, the aside name is cleared
   by § 7's removal rule, whether or not an aside is there: a regular file, such
   as an aside left by an earlier swap, is removed; a symbolic link is unlinked
   and never followed; a directory is left in place with its contents. The result
   of that removal is not checked, so a directory there, which the unlink refuses,
   is not deleted. The link then fails with `EEXIST` if anything is still at that
   name, so a directory there ends the swap in S-1 with the original at the
   canonical path (§ 12).
   The aside is the recovery file of § 4.1.
3. `rename()` the copy onto the canonical path, in one step on every
   platform. On POSIX this is an atomic replace. On Windows (Rust port) it
   is `std::fs::rename`, which replaces an existing destination file, as std
   documents; no test runs on Windows, and `make check-windows` only
   type-checks that path. The canonical entry is never removed first, so the
   canonical path holds the original until the rename lands and the copy
   after it. The hard link from step 2 holds the original's bytes throughout.
   A failed rename leaves the original at the canonical path, and the unwind
   of S-1 runs.
4. Hand `<estate>.pre-encryption` to the trash seam, then any moved
   siblings. Each outcome is reported as S-3 and S-2a say, and the
   reporting form below states the exact rules.

- **S-1.** A failure in steps 1–3 unwinds the swap. The unwind runs three
  steps in this order. Steps 1 and 2 attempt every move-back and every
  removal, even after an earlier one failed. Step 3 runs only when nothing in
  steps 1 and 2 failed:
  1. Each moved sibling is moved back to its original name, in reverse order
     of the moves.
  2. The encrypted copy is removed, with its `-wal`, `-shm` and `-journal`
     siblings. A file already absent counts as removed.
  3. The aside link, when § 5.3 step 2 made it, is removed, but only if
     steps 1 and 2 both succeeded. After a failure in either, its removal is
     not attempted, and the link stays on disk.

  The canonical path holds the original's bytes throughout the unwind. The
  rename of § 5.3 step 3 is the only operation that replaces that entry, and
  when the unwind runs it either was not reached (a failure in § 5.3 step 1
  or 2) or failed, so the unwind never removes the last directory entry of
  the original's bytes.

  The error is `swapFailed`, and the plaintext original is at the canonical
  path. When the unwind completed, the detail is the cause alone, `{cause}`.
  When any unwind step failed, the detail is
  `{cause}; the unwind did not complete: {failures}; kept on disk: {paths}`.
  `{failures}` lists each failed step, separated by `; `, as
  `could not move {sidelined} back to {sibling}: {e}`,
  `could not remove the encrypted copy {path}: {e}`, or
  `could not remove the aside link {aside}: {e}`. `{paths}` lists, separated
  by `, `, the plaintext the unwind left on disk: first the aside link, when
  § 5.3 step 2 made it and the unwind did not remove it, then each sidelined sibling
  not moved back, in move order. It reads `none` when neither is left. An
  encrypted copy the unwind could not remove is named in its failure, not in
  `{paths}`.

  `{cause}` is the failed operation's own text. For a directory at a sidelined
  name it is exactly `could not clear {sidelined}: it is a directory` (§ 5.3
  step 1; R-243, K-265). Both ports print the same bytes, the text carries no OS
  error text, and it is the cause whether or not the original has that sibling.
  A failed sibling move gives `could not set aside {sibling}: {e}`, and a failed
  aside link gives `could not link the original aside: {e}`.

  Both ports implement this unwind and this detail form.

  A path that the unwind reports as kept on disk is removed by a later swap, as
  R-213 and R-243 record (K-265): a kept aside link by that swap's step 2, and a
  kept sidelined sibling by its step 1, whether or not that swap has a sibling to
  move onto the name. Neither loses a committed row when removed. The aside link is a second directory entry
  for bytes still at the canonical path, and a sidelined sibling was set aside
  after the export's `wal_checkpoint(TRUNCATE)` (§ 5.1 step 8), so it holds no
  row the main file lacks. A directory at either name is never removed by a swap.
  At a sidelined name it refuses that swap at § 5.3 step 1, whether or not the
  original has that sibling, and at the aside name the step 2 link fails. Either
  way that swap ends in S-1.
- **S-2.** A failure in step 4 is not fatal. The encrypted estate is
  already in place. The original's path is reported in
  `untrashedOriginalPath`, and the caller must show it.
- **S-3. `SwapOutcome` says what happened.** A seam that moves the file
  elsewhere reports the new location in `trashedOriginalURL`. A seam
  that leaves it where it is (`retainOriginal`, which returns its input
  unchanged) reports it in `untrashedOriginalPath`. A caller never has to
  work out from the platform which one happened. A move is confirmed by
  `lstat` of the input path, not by the seam's answer alone (step 4, item 3).
  In both ports, a seam that returns its input is "retained", and the
  reporting form reports the original as untrashed.
- **S-2a.** The same applies to the original's moved `-wal`/`-shm`
  siblings: they hold plaintext too. Each moved sibling is reported to the
  caller, whether the seam trashed it or kept it, as one `SiblingOutcome`. A
  sibling that is a directory is moved and reported the same way, with its
  contents, and nothing removes it (§ 5.3 step 1, R-243).
- **S-4.** Whether it was trashed or kept, the original is still
  plaintext. A caller's success message must say so, so that emptying
  the Trash, or deleting the kept file, reads as the last step of the
  migration and not as optional cleanup.
- **S-5.** The canonical path never changes, so the launchd plist and
  every client configuration keep working without edits.

**Step 4, reporting form.** `migrate` runs step 4 through
`swapInEncryptedCopyReporting` (Swift) and `swap_in_encrypted_copy_reporting`
(Rust). It returns `SwapFiles`: the original's outcome, as either
`trashedOriginalURL` or `untrashedOriginalPath` and never both, and `siblings`,
one `SiblingOutcome` per moved sibling, in moved order (`-wal` then `-shm`,
only those that existed). `migrate` copies that list into
`SwapOutcome.siblings`. Each `SiblingOutcome` has `trashedURL` or
`untrashedPath`, and the other is nil. The rules below are identical in both
ports. They apply to the original and to each moved sibling:

1. The seam is given the input path: `<estate>.pre-encryption` for the
   original, `<estate>.pre-encryption-wal` or `-shm` for a sibling. If the
   seam throws, the file is untrashed at the input path.
2. If the seam returns a path equal to its input (Rust `dest == path`, Swift
   `dest.path == path.path`), the file is untrashed at the input path.
3. If the seam returns any other path, the input path is checked with
   `lstat` (Rust `std::fs::symlink_metadata`, Swift `lstat(2)`), which does
   not follow links:
   - `lstat` fails with not found: the file moved. It is trashed at the
     returned path.
   - `lstat` succeeds: the file is still there. It is untrashed at the input
     path, and the trashed location is nil.
   - `lstat` fails any other way: the move cannot be proved. The file is
     untrashed at the input path. This is the same fail-safe as C-2.
4. Nothing in step 4 throws. Steps 1 to 3 and the unwind are as above.

A sibling is handed to the seam even when the trash of the aside original
failed. The path text is Swift `.path` and Rust `display().to_string()`.

**Consumer effect.** Swift `migrate` with a retaining seam (the default off
macOS, § 5.4, or a caller that passes `retainOriginal`) reports the original
in `untrashedOriginalPath`, not `trashedOriginalURL`. The Swift
`mootx01 upgrade` prints its STILL UNENCRYPTED notice from
`untrashedOriginalPath`, so the notice appears in that case. On macOS with
`systemTrash` the report is unchanged, except when FileManager gives no result
URL (§ 5.4, § 12).

Each sibling gets one notice line, after the original's notice, on a successful
swap. In both ports, `mootx01 upgrade` prints
`    Also STILL UNENCRYPTED: <path>` per sibling, in the order the swap reported
them. The path is `untrashedPath` when that is set, and `trashedURL` otherwise.
So a kept sibling and a trashed sibling both print a line. The line names
where the file now is, and it says STILL UNENCRYPTED for each one. A sibling
with neither path set prints nothing.

### 5.4 Trash seam defaults

| Port, platform | Default seam |
|---|---|
| Swift, macOS | `systemTrash` (`FileManager.trashItem`) |
| Swift, other platforms | `retainOriginal` |
| Rust, every platform | `retain_original` (no reliable cross-platform Trash) |

On macOS, `systemTrash` returns its input when `FileManager.trashItem` gives
no `resultingItemURL`. The reporting form then applies step 4 rule 2, so the
file is reported as untrashed at its input path. That report is fail-safe:
the caller shows the STILL UNENCRYPTED notice with that path, even when the
trash did move the file. The behaviour is defined, not an open defect.

---

## 6. Errors

Every row has a twin in Swift and Rust. The concordance in
ESTATEENCRYPTION_INTERFACE.md gives the public case names in each port.

| Case | Meaning |
|---|---|
| `sourceNotPlaintext(path)` | The source is not a readable plaintext database; nothing was done. |
| `sqlite(step, detail)` | A SQLite call failed. `step` names the operation: `open`, `keying`, `checkpoint`, `attach`, `export`, `rowid`, `detach`, `count <table>`, `list tables`, `list schema objects`, `integrity_check`, and `cipher check`, the step of the live engine check of § 5.0 when its private connection cannot be opened or queried, and `cipher status`, the step of the keyed-open cipher check of § 5.0 when its query cannot be prepared or stepped. The `detail` of a `keying` error from a `PRAGMA key` that fails to execute, and of a `cipher status` error, is `<sqlite message>; rc=<primary> extended=<extended>`, with primary = extended & 0xff (ER-1, K-334). The fixed `keying` detail of a malformed key carries no rc (ER-1). The destination refusals of § 5.1 step 3 (Rust: non-UTF-8 or empty; Swift: a NUL or empty), the source-database refusal of step 4, the already-exists and could-not-be-checked refusals of step 5, the could-not-be-created refusal of step 7 and Rust's ATTACH failure on a NUL (step 8) are `attach`. Both fields hold display text (ER-3). The `detail` of a `rowid` error is either SQLite's message for a constraint error the ROWID PASS raises (A3), or, when the rewritten rows of a table differ from the source (A2), `the rewritten rows of <name> differ from the source`, with `<name>` the table name through the display quoter (`quotedForDisplay`; Rust `quoted_for_display`). The detail is built as display text and passed to the escaped-detail constructor (`sqliteErrorEscapedDetail`; Rust `sqlite_error_escaped_detail`), which escapes only the step, so the name's quote and backslash are escaped once (§ 7.1, ER-3). The `detail` of an `integrity_check` error is the findings, each quoted (§ 7.1). |
| `verificationFailed(source, copy)` | The copy did not match. It has been deleted; the original is untouched. Each side describes only what differs. |
| `swapFailed(detail)` | The swap could not complete, or the daemon would not stop. The plaintext original is at the canonical path. A directory at `<estate>.pre-encryption-wal` or `-shm` gives the cause `could not clear {sidelined}: it is a directory`, whether or not the original has that sibling (§ 5.3 step 1, S-1, R-243). |
| `installKeyMalformed(path, count)` | A harness key file, or a key passed to `writeInstallKey`, is not 32 bytes (§ 8.8). |
| `installKeyUnavailable(path, detail)` | An install key, its backup folder, its backup record or its key directory could not be inspected, listed, created, read, written or removed, or cannot be used (§ 8.7). A SQLite initialisation refusal met while the manifest is read is not this error: it propagates unchanged as `sqliteInitializeFailed(rc:)` / `SqliteInitializeFailed { rc }` (§ 5.0, § 6, § 8.6 step 3). |
| `installKeyPathOccupied(path, kind)` | A symbolic link, directory or other non-regular entry sits at the key path (§ 8.7). |
| `installKeyUnrecoverable(path, backup, detail)` | Neither the key file nor its backup can be used; no key is made (§ 8.7). |
| `installKeyBackupMismatch(path, backup)` | The key file and its backup both read and hold different bytes (§ 8.7). |
| `installKeyExists(path)` | A create, or the harness `writeInstallKey`, found a key file or a backup record already there (§ 8.7). |
| `installKeyMissingForEncryptedEstate(path, backup, estate)` | A create found no key file and no backup record, but the key directory holds an encrypted estate: an `estate.json` recording `"encryption": "encrypted"`, or a database whose name ends in `.sqlite` that classifies `ciphertext`. Nothing was written (§ 8.6 step 3, R-78). |
| `installKeyDirectoryInUse(path, entry)` | A removal found an entry other than `db.key` in the key directory; nothing was removed (§ 8.6a, R-45). |
| `preEncryptionOrphan(recovery)` | The canonical path is missing, resolves to a zero-length regular file (directly or through a symbolic link), or is a dangling symbolic link, and `<estate>.pre-encryption` exists. Nothing was written. The message names the aside as the recovery file (§ 4.1, R-93). |
| `encryptingPathIsDirectory(path)` | `migrate` found a directory at `<estate>.encrypting`, `<estate>.encrypting-journal`, `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` and refused before it removed or stopped anything. Nothing was changed, and the directory and its contents are intact. The message names the path (§ 5 M-4). |
| `sqliteVersionBelowFloor(linked, floor)` | The linked SQLite version number is below the port's floor (§ 5.0). The message gives both versions, dotted and as numbers. Nothing was read, created, removed or stopped, and the daemon was not queried. Rust `SqliteVersionBelowFloor { linked, floor }`. |
| `cipherNotLinked` | The linked SQLite has no cipher: `PRAGMA cipher_version` returned NULL, nothing, or an empty string. An estate written by it would be plaintext. Nothing was read, created, removed or stopped, and the daemon was not queried (§ 5.0). |
| `cipherInactive(schema)` | After keying, the cipher is not active on `schema`: `PRAGMA <schema>.cipher_status` returned something other than exactly the text `1`, such as NULL, no row, `0`, the empty text, ` 1`, `01` or `true`. Swift `cipherInactive(schema: String)`, Rust `CipherInactive { schema }`. The message is the pinned text of § 5.0, with the schema escaped for display (§ 7.1). `openRaw` refuses on `main` before any other statement and closes its connection. The export refuses on `encrypted` after the ATTACH and before `sqlcipher_export` (§ 5.1 step 8), and step 9 removes the copy. No page is written. A status query that fails is not this error: it is `sqlite` with step `cipher status` (ER-1). |
| `sqliteInitializeFailed(rc)` | The process's first `sqlite3_initialize()` did not return `SQLITE_OK`, so the entry point `sqliteOpenV2` (Swift) or `sqlite_open_v2` (Rust) refused the open before it made a handle, and nothing was opened (§ 7). `rc` is the recorded return code; Swift names the case `sqliteInitializeFailed(rc: Int32)`, Rust `MigrationError::SqliteInitializeFailed { rc: i32 }`. The message is pinned, one line, and byte-exact: `SQLite failed to initialise in this process (rc=<rc>); every open routed through sqliteOpenV2 is refused until the process restarts, and nothing was opened`. The pinned text names the Swift entry point in both ports, byte-identical by rule. It carries no key material and no SQL (ER-1). It is the same error at each EstateEncryption open that reaches its port's entry point (§ 5.0), and it reaches the caller unchanged. Every later routed open is refused until the process restarts. |

The DQS configuration failure of § 5.0 and § 7 adds no error case. It is not
`sqliteInitializeFailed`, and it is not a case of the `MigrationError` enum.
Swift returns the failed configuration call's non-OK code, or `SQLITE_ERROR` when
the readback still reports the setting enabled, as the open's return code, with a
nil handle. Rust returns the inner `rusqlite::Error::SqliteFailure` from the open. Both are
reported as the engine's own error, so no caller sees a new variant.

- **ER-1. No key material in any error.** The ATTACH and `PRAGMA key`
  statements embed the key hex, so no error carries SQL. Errors carry a step
  name and SQLite's message, and nothing else of the statement. Rust `exec` and
  the ATTACH report the message through `sqlite_message`, which drops the
  statement and its offset. Swift `exec` reports `sqlite3_exec`'s message.
  Swift keying reports `sqlite3_errmsg(db)` after `sqlite3_exec`, and Swift
  `openRaw` falls back to `open failed (rc N)` when the open gives no handle.
  A `PRAGMA key` that fails to execute (`keying`) and a cipher-status query that
  cannot be prepared or stepped (`cipher status`, § 5.0) carry SQLite's message
  followed by `; rc=<primary> extended=<extended>`, where the extended code is
  SQLite's full result code and the primary is `extended & 0xff` (K-334). Rust
  does the same for a SQLite error from either step. For a non-SQLite error,
  Rust's `PRAGMA key` reports `keying failed; rc=unavailable extended=unavailable`,
  and its cipher-status query reports its message with
  `; rc=unavailable extended=unavailable`. The malformed-key refusal below is not
  an execution failure: it is raised before any SQL runs, and its detail carries
  no rc.
  When `exec` gets no
  message from SQLite, it reports `unknown sqlite error` (`exec` only, in both
  ports). A message can quote the token SQLite stopped at; § 12 records that
  residual.
  The key text is checked before any SQL runs, by one helper per port: Swift
  `rawKeyLiteral(forKeyHex:)`, Rust `raw_key_literal`. Neither is public. Each
  is the only builder of key hex in SQL in its port. It returns the quoted
  literal `"x'<hex>'"` only for text that is exactly 64 ASCII hex digits, in
  either case, and it keeps the case as given because SQLCipher reads the hex
  case-insensitively. The check runs on bytes, not characters: the length is a
  byte count, and a fullwidth digit, an Arabic-Indic digit or a digit followed
  by a combining mark has a non-ASCII byte, so it is refused. A quote, a space
  or a NUL cannot pass, so none can close the literal early or carry SQL. The
  empty string is refused. Every refused input gets the same error in both
  ports: step `keying` and the fixed detail `the key is not a 32-byte raw key`.
  The detail is a constant, so the error never carries the key or the refused
  text. The refusal comes before the open and before any other SQL or file work.
  Swift `openRaw` passes its `keyHex` through the helper, and Rust `open_raw`
  passes `key_hex(key)`, so both refuse a key that is not 32 bytes. Both exports
  pass the hex of their key through it at § 5.1 step 2, before the export opens
  the source or creates anything, and splice the returned literal into
  `ATTACH ... KEY`. The `PRAGMA key` and the `ATTACH` therefore carry only a
  literal the helper built, never caller text. A refused call creates no file and
  runs no SQL.
- **ER-2.** The case and its fields are the contract. `detail` text is
  for diagnosis only and may differ between ports. The install key cases
  are the exception: the full message text of `installKeyPathOccupied`,
  `installKeyUnrecoverable`, `installKeyBackupMismatch`, `installKeyExists`,
  `installKeyMissingForEncryptedEstate`, `installKeyDirectoryInUse` and
  `preEncryptionOrphan` (§ 4.1), `encryptingPathIsDirectory` (§ 5 M-4), and the
  detail phrases of § 8.7, are byte-identical between the ports (apart from the
  interpolated values and the operating system's own error text). Asserted in
  both ports: the six case messages, the R-93 message (T10) and the M-4 message (T4);
  the backup folder details for a location that is not a directory and for a
  folder with mode 750; the details when `HOME` is not set and when it is not an absolute path; the phrases `the key file is absent`, `the key file
  is <n> bytes, expected 32`, `the backup record is absent`, the key-file
  create's `the key directory cannot hold a hard link, which the atomic key
  write needs: <os>` (§ 8.2) and the backup record write's `the key backup
  folder can hold neither a hard link nor a no-replace rename, which the atomic
  backup write needs: <os>` (§ 8.3); and the substring `another directory`. The
  phrase table holds the nine load phrases of § 8.7, that create phrase of
  § 8.2 and that backup phrase of § 8.3; the other § 8.7 details are written separately in each
  port, and those not asserted are identical only by hand. The read (§ 8.5,
  ruling R-266) uses only the cases and phrases named here, so its messages
  carry the same byte-identical rule. The four destination
  details of § 5.1 steps 4, 5 and 7 (`the destination is the source database`,
  `the destination already exists`, `the destination could not be checked` and
  `the destination could not be created`) are identical in both ports and asserted
  in both (`ExportDestinationTests` in Swift, `export_destination_tests.rs` and
  its modules under `export_destination_tests/` in Rust). The first two are also asserted through `convert_cli`, the binary's
  stderr.
- **ER-3. Escaped text.** Every `sqlite` error is built by one of two private
  constructors per port, and each leaves both fields escaped exactly once.
  `sqlite_error` (Swift `sqliteError`) takes raw SQLite text and escapes both
  `step` and `detail` with `escapedForDisplay` (§ 7.1). `sqlite_error_escaped_detail`
  (Swift `sqliteErrorEscapedDetail`) escapes only `step`, and stores a `detail`
  that is already display text: the `integrity_check` findings, which
  `integrity_findings_description` has quoted and escaped entry by entry (R-67,
  § 7.1). `description` and `Display` print the stored text unchanged, so nothing
  is escaped twice. The paths in `sourceNotPlaintext`
  and in the install key cases, `preEncryptionOrphan` and `encryptingPathIsDirectory`, and the directory-listing names in
  `installKeyDirectoryInUse` and `installKeyMissingForEncryptedEstate`, are not
  escaped (§ 12).

---

## 7. Raw helpers

The public helpers (`openRaw`, `sqliteOpenV2`, `exec`, `keyHex`, `sqlQuoted`,
`sqlIdentifierQuoted`, `removeDatabase`, `countRows`, `schemaObjects`, `allTableCounts`,
`assertIntegrity`, `verificationCounts`, `tableCountsDescription`,
`escapedForDisplay`) exist so consumers and tools can use the same gates as the
conversion.

In Swift, `allTableCounts` returns `[TableName: Int]` and
`tableCountsDescription` takes the same type. `EstateEncryptionMigrator.TableName`
wraps a table name and is equal, hashed and ordered by its UTF-8 bytes (V-4).
Rust keys its map by `String`, which already behaves that way, so it has no
twin type. `tableCountsDescription` sorts names by their raw bytes in both ports, then
quotes each name for display (§ 7.1, R-67).

`openRaw` opens read-write **with create**. ATTACHed databases inherit the
main connection's open flags, and the export's ATTACH has to create the
destination. For the conversion, the usual risk of create (silently making
an empty database where an estate was missing) is closed by § 5.1 step 1:
the export refuses anything that is not an existing plaintext database,
and `migrate` exports before it verifies.

A keyed open refuses a key of the wrong form before the open: a Swift
`keyHex` that is not 64 ASCII hex digits, or a Rust key that is not 32 bytes.
The refusal is the `keying` error of § 6 (ER-1). It creates nothing at the
path and runs no SQL. `verificationCounts`, `schemaObjects`, `allTableCounts`
and `assertIntegrity` open with the key, so each refuses a key of the wrong
form at its first keyed open, with that error, in both ports. `verifyEncryptedCopy`
and `migrate` reach that open through them and refuse the same way.
`exportEncryptedCopy` and `export_encrypted_copy` refuse a key of the wrong
length the same way, at § 5.1 step 2, before the export opens the source.

After keying, a keyed open and the export also run the cipher check of § 5.0
(Swift `requireCipherActive(_:schema:)`, Rust `require_cipher_active`). It refuses
with `cipherInactive` (§ 6) unless `PRAGMA <schema>.cipher_status` returns exactly
`1`. `openRaw` runs it on `main` before any other statement. The export runs it on
`encrypted` after the ATTACH and before `sqlcipher_export` (§ 5.1 step 8). A
refusal writes no page.

**SQLite open entry points.** Swift:
`sqliteOpenV2(_ filename: String, _ handle: inout OpaquePointer?, _ flags: Int32, _ vfs: UnsafePointer<CChar>?) throws -> Int32`.
Rust:
`pub fn sqlite_open_v2<P: AsRef<Path>>(path: P, flags: rusqlite::OpenFlags) -> MigrationResult<rusqlite::Result<Connection>>`.

Each reads the process's recorded `sqlite3_initialize()` code (§ 5.0) before
opening a connection. If that code is not `SQLITE_OK`, nothing is opened: Swift
sets `handle` to nil and throws `sqliteInitializeFailed(rc:)`; Rust returns
`Err(MigrationError::SqliteInitializeFailed { rc })` (§ 6). On an accepted
initialisation and a successful `sqlite3_open_v2`, Swift disables DQS for DML and
DDL on that connection (§ 5.0) and then returns `sqlite3_open_v2`'s return code
unchanged, and the caller owns the handle as it would from `sqlite3_open_v2`. If
that DQS configuration fails, Swift closes the connection, sets `handle` to nil and
returns the failed call's non-OK code, or `SQLITE_ERROR` when the readback still
reports the setting enabled; the caller owns no handle. Rust disables DQS for DML and
DDL on the new connection and then returns the rusqlite open result unchanged
inside outer `Ok`; the caller maps the inner `rusqlite::Result<Connection>` as it
would map a direct rusqlite open. If that DQS configuration fails, Rust drops the
connection and returns the inner `rusqlite::Error::SqliteFailure` in the outer
`Ok`, so the outer error stays reserved for the initialisation refusal. The outer
error is the initialisation refusal and propagates unchanged.

On a refusal there is no handle or connection to close, nothing was opened, and
the caller propagates the error unchanged without retrying: every later routed
open is refused until the process restarts (§ 5.0). Inside EstateEncryption's
production Swift sources (`Sources/`), `sqliteOpenV2` is the only caller of
`sqlite3_open_v2`. Every Rust connection open in the zone, including tests and
`rust/examples/digest.rs` with its modules under `rust/examples/digest/`,
routes through `sqlite_open_v2`. Every first-party
Swift `sqlite3_open*` and Rust rusqlite connection open must route through its
port's entry point. The non-zone calls not yet routed are listed in § 12.

The helpers themselves do not classify. A helper, or
`verifyEncryptedCopy`, called directly on a missing path creates an empty
file there. That zero-length file classifies as `empty`, which a caller opens as a
new estate (C-3), and `migrate` refuses it as a source. A caller using the
helpers outside `migrate` classifies first.

`removeDatabase` removes the entry at a path and its `-wal`, `-shm` and `-journal`
siblings, and ignores failures. Only an entry that is not a directory is removed:
a regular file is removed, and a symbolic link is unlinked, never followed. A
directory at any of the four names is left in place with its contents (§ 5 M-4;
§ 10, T5 and T6). The swap's two pre-cleans (§ 5.3 steps 1 and 2) follow the same
rule at the swap names, on every route to the swap (ruling R-213). One difference: a directory at a sidelined name refuses the swap at § 5.3 step 1, whether or not the original has that sibling, where `removeDatabase` leaves the directory in place and goes on (R-243). The refusal keeps that directory and its contents. It does not promise that nothing else is removed: step 1 runs per suffix, so a regular file or link cleared at an earlier suffix is already removed when a later suffix refuses, and the S-1 unwind then moves back each sibling already moved and removes the encrypted copy (§ 5.3 step 1, S-1). Each of its callers removes a database copy the code owns: the
`.encrypting` copy, a copy under verification, or a copy being swapped.


### 7.1 Display escape

`escapedForDisplay` (Swift, on `EstateEncryptionMigrator`) and
`escaped_for_display` (Rust) make a name or a SQLite message safe to print
in one line. Control characters and bidirectional format controls would
otherwise break a line, or reorder the text around them on screen, and a name
read from a file can contain either.

The function walks the Unicode scalars in order (Swift `unicodeScalars`, Rust
`chars()`) and emits each one as follows:

- A backslash (U+005C) becomes two backslashes. This keeps the escape
  injective: text that already looks escaped stays distinguishable from text
  that was escaped.
- A scalar in the escape set becomes `\u{XXXX}`: a backslash, `u`, `{`,
  exactly four uppercase hex digits, and `}`.
- Every other scalar is copied unchanged.

The escape set is U+0000 to U+001F, U+007F to U+009F, U+061C, U+200E, U+200F,
U+2028, U+2029, U+202A to U+202E, and U+2066 to U+2069. U+2028 and U+2029 are
line and paragraph separators, so they spoof a line break exactly as `\n`
does, and they are in the set.

The escape and the test for the escape set are both public interface: the
escape is `escapedForDisplay` / `escaped_for_display`, and the set test is
Rust `is_escaped_scalar(c: char) -> bool` and Swift
`EstateEncryptionMigrator.isEscapedInDisplay(_: Unicode.Scalar) -> Bool`. A
backslash is not in the set. A consumer that prints names or SQLite text calls
them rather than keeping its own copy (ADR 0267).

Examples, written as Swift string literals in both ports:

```
"plain_table"             -> "plain_table"
""                        -> ""
"a\\b"                    -> "a\\\\b"
"x\u{1B}[31my"            -> "x\\u{001B}[31my"
"\t\n\r"                  -> "\\u{0009}\\u{000A}\\u{000D}"
"\u{2027}\u{2028}\u{2029}" -> "\u{2027}\\u{2028}\\u{2029}"
"café 🦘"                 -> "café 🦘"
"\\u{001B}"               -> "\\\\u{001B}"
```

The last example is the eight characters backslash, `u`, `{`, `0`, `0`, `1`,
`B`, `}`, which escape to nine: the backslash doubles, and the rest copies.

**Quoting a list entry (R-67).** A list joined into display text quotes each
entry with `quotedForDisplay` / `quoted_for_display`, rather than joining bare
escaped entries. The function applies `escapedForDisplay` to the text, writes
each `"` as `\"`, and wraps the result in `"`. The quote is applied after the
escape, so the backslash it writes is not escaped again. The escapes that can
then appear are `\\`, `\"` and `\u{XXXX}`, each with one reading, so two
different inputs never quote to the same text. A space or `=` inside an entry
is always inside its quotes, so it cannot pose as the separator between two
entries. The same function is the one form for an estate path set into an
open-refusal line outside this library: AriaMcpKit and Mootx01-App call it for
each such path (§ 3 consumers, ADR 0277, ADR 0299).

Quoting examples, in the same notation as the escape examples. These are the
contract vectors that `quoted_for_display_matches_every_contract_vector` and
`quotedForDisplayMatchesEveryContractVector` assert:

```
"a"                       -> "\"a\""
""                        -> "\"\""
"a=1 b"                   -> "\"a=1 b\""
"say \"hi\""              -> "\"say \\\"hi\\\"\""
"back\\slash"             -> "\"back\\\\slash\""
"\\\""                    -> "\"\\\\\\\"\""
"b\u{1B}"                 -> "\"b\\u{001B}\""
"\u{202E}x"               -> "\"\\u{202E}x\""
"café"                    -> "\"café\""
"index:i\u{1B}x"          -> "\"index:i\\u{001B}x\""
```

Where the escape applies, and where it does not:

- **Once, at construction.** Every `sqlite` error's `step` and `detail` are
  escaped by one of the two private constructors per port: `sqliteError` and
  `sqlite_error` take raw text and escape both fields, and the `count <table>`
  step therefore carries the escaped table name. The `integrity_check` detail is
  the exception. Its findings arrive already quoted (below), so
  `sqliteErrorEscapedDetail` / `sqlite_error_escaped_detail` escapes only the
  `step` and stores the detail as given. A second escape would double the
  backslashes and quotes that the first pass wrote.
- **Table counts.** `tableCountsDescription` / `table_counts_description`
  sorts the names by their raw bytes first, then quotes each name while it
  formats `name=count` or `name=absent`. Sorting the quoted or escaped text
  would put names that differ only in escaped characters, or in a quote mark,
  in a different order.
- **Schema mismatch.** Each entry of a schema-object mismatch list in
  `verifyEncryptedCopy` / `verify_encrypted_copy` is quoted, in the order the
  schema-object list returns them, and the entries are joined with one space.
  Both ports print `<n> schema objects; missing from copy: <entries>` and
  `<n> schema objects; not in source: <entries>`, for example
  `missing from copy: "index:i\u{001B}x" "index:j"`.
- **Integrity findings.** When `PRAGMA integrity_check` does not return the
  single row `ok`, the `detail` of the `integrity_check` error is
  `integrity_findings_description`: each finding quoted, the findings joined by
  `; `, for example `"row 1 missing from index i; x"; "b\u{001B}"`. An empty
  result reads `no result rows`. A finding names a table or index from the file
  being checked, so it is never written bare.
- **Not escaped.** `description` and `Display` print the stored text
  unchanged. The paths in `sourceNotPlaintext` and in the install key cases,
  the `entry` of `installKeyDirectoryInUse`, the `estate` of
  `installKeyMissingForEncryptedEstate`, and the operating system's error text
  are not escaped. § 12 records these as open.

---

## 8. Install key custody

The install key is the 32 raw bytes that open every estate under one key
directory. A replacement key cannot open an estate encrypted with the old
one, so this library never makes one for a key that exists, and it fails
loudly in every state it cannot resolve. These are the rules of ruling R-12.

Two surfaces share the rules:

- **File custody.** `loadInstallKey`, `createInstallKey`, `repairInstallKey`
  and `removeInstallKey` (Rust: `load_install_key`, `create_install_key`,
  `repair_install_key`, `remove_install_key`). They keep the key file and a
  backup; repair restores the backup's key over a regular file of the wrong
  length (§ 8.6b), and remove deletes both when the estate goes (§ 8.6a). The Rust
  port compiles them in every build: this is its product key path on Windows,
  Linux and Rust dev builds on macOS. Swift's product custody is the Keychain,
  owned by PersistenceKit's `KeychainKeyStore`, which has no unusable-file
  state. Swift's file custody, including repair with the same semantics, is
  compiled only under `MOOTX01_HARNESS_KEYFILE`. That existing fence difference
  already applies to load, create and remove (K-8, H-1, H-2, § 8.9); repair
  extends it under ruling R-79 and ruling R-200. The non-writing read,
  `readInstallKey` (Rust: `read_install_key`), belongs to the same custody
  and takes no backup: it reads the key file and writes nothing (§ 8.5,
  ruling R-266).
- **Harness pair.** `loadOrCreateInstallKey` and `writeInstallKey` (Rust:
  `load_or_create_install_key`, `write_install_key`). A key file with no
  backup, for a benchmark harness that serves scratch estates. Both ports
  compile them only under the harness condition (§ 8.8, § 8.9).

### 8.1 Rules

| Rule | Statement |
|---|---|
| **K-1** | A key that exists is never regenerated. |
| **K-2** | Nothing at the key path (file, link, directory or other) is deleted, replaced or followed; only an ABSENT path is written, mode `0600`: the key is staged in a temp beside it and published by a hard link, which fails on any existing entry; a key directory that cannot hold a hard link is refused, and the key is never written in place (§ 8.2). Two explicit calls are the only exceptions. The removal exception is `removeInstallKey` / `remove_install_key` (ruling R-33, § 8.6a): only when the estate itself is removed, in the elevated `db delete` or the `fail_closed` cleanup of `db create` for a directory and key created in that same command, after the caller removes the estate's files. The repair exception is `repairInstallKey` / `repair_install_key` (ruling R-79, ruling R-200 and ruling R-237, § 8.6b): replace only a regular `db.key` of the wrong length with this directory's backup key, mode `0600`, by renaming a staged temp over it; never regenerate it, replace a valid differing key or replace a key file it cannot read, because that file may hold a valid differing key (the refusal is `InstallKeyUnavailable` at the key path). A link, directory or other entry observed at the key path is refused and left untouched (K-3); § 8.6b documents the residual race between the final `lstat` and rename. |
| **K-3** | A link, directory or other non-regular entry at the key path is a loud `installKeyPathOccupied`, whatever the backup holds. The key path is classified with `lstat` before the backup is touched. |
| **K-4** | Loading never creates a key. The first key is made by a separate, explicit create call, made only by the installer and the first-encryption path. |
| **K-5** | The Rust port keeps a backup of the key (§ 8.3). The Swift port keeps one only under the harness condition, in the directory form. |
| **K-6** | On load, a key file that is unreadable (read error or wrong length) with a good backup returns the backup key and leaves the key file exactly as found. An absent key file with a good backup is recreated from the backup. Explicit repair is a separate call: it can replace a regular file of the wrong length with that same backup key, or recreate an absent file; it refuses a key file it cannot read and leaves it untouched (§ 8.6b, ruling R-79, ruling R-200 and ruling R-237). |
| **K-7** | A key and a backup that are both unusable: `installKeyUnrecoverable`, with a fix-it message naming both locations. No key is created. |
| **K-8** | The macOS (Swift) product key lives in the Keychain, owned by PersistenceKit's `KeychainKeyStore`, not by this library. The file custody in the Swift port exists only for the benchmark harness, behind `MOOTX01_HARNESS_KEYFILE`. Ruling R-211 registers that fence beside K-8, H-1 and H-2. |
| **K-9** | The directory-form backup needs `HOME`, and it needs an absolute one. A missing or empty `HOME` is a loud `installKeyUnavailable`, and so is a `HOME` that is not an absolute path (§ 8.7). No fallback folder is guessed, and a relative `HOME` is never resolved against the current directory. The detail quotes the `HOME` value with each scalar of the display escape set (§ 7.1) written as `\u{<lowercase hex>}` (§ 8.7), so a value cannot move the cursor, reorder the text or break the line it is printed on. |
| **K-10** | Key bytes come from the operating system's random source. Rust: `/dev/urandom` on unix, `SystemFunction036` (RtlGenRandom, advapi32) on Windows, called through a hand-written declaration; the crate takes no random-number dependency. Swift: `SystemRandomNumberGenerator`. |

Rust dev builds on macOS use the dot-folder backup of K-5. R-12 names
Windows and Linux; the macOS Rust build takes the Linux form.

### 8.2 The key file

- The key file is `db.key` in the key directory (`installKeyFileName`,
  `INSTALL_KEY_FILE_NAME`). It holds exactly 32 bytes.
- A missing key directory is created with the platform default mode when the
  key file is written.
- The key file is created in two steps, the same in both ports
  (`create_key_file` / `createKeyFile`):
  1. **Stage.** A temp named `.db.key.create-<16 lowercase hex random>` is
     created in the key directory with `O_CREAT | O_EXCL | O_NOFOLLOW` (Rust
     `create_new` with `O_NOFOLLOW` on unix), mode `0600`, so no directory entry
     is visible before its mode is set. The mode is then pinned to `0600`
     exactly (`fchmod`), because a umask can only clear bits and could leave the
     owner without read access. All 32 bytes are written (short writes are
     retried), the temp is flushed to stable storage, and it is closed. A
     `close(2)` failure of the temp is a staging failure in both ports
     (close parity, below). A temp
     name that already exists is retried with a new random name, up to 8
     attempts in all; it is never read as an existing key. Running out of
     names, and every other staging failure, is `installKeyUnavailable` at the
     key path with detail `create: <os>` (§ 8.7).
  2. **Publish with no replace.** The temp is hard-linked to `db.key` (Rust
     `std::fs::hard_link`, Swift `linkat`). The link fails on any existing entry,
     so nothing at the key path is replaced. An existing entry is classified as
     before and left untouched: a link, directory or other entry is
     `installKeyPathOccupied`, a regular file `installKeyExists`. Any other
     publish error is `installKeyUnavailable`, `create: <os>`. After the link,
     the temp is unlinked and, on unix, the key directory is fsynced; a failure
     of either is `installKeyUnavailable`, `create: <os>`, with the complete key
     already in place at `db.key`. A temp whose unlink failed stays in the key
     directory as a stale create temp (below).
  On Windows (Rust) there is no mode bit. The temp is created
  (`CreateFileW`) with an access list, given at creation and never narrowed
  afterwards, that names only the user the process runs as: that user owns
  it, the list is protected so nothing is inherited from the folder, and it
  holds one allow-all entry for that user. The hard link shares the list. The
  key directory's volume is checked for persistent access lists before the
  create, and the file's volume again in the Windows pin step, where unix pins
  the mode. A volume that
  keeps no access lists, or any call before the create other than the containing folder's open, or in the pin, failing,
  refuses: `installKeyUnavailable` at the key path, detail
  `create: owner-only access list: <cause>`, where `<cause>` is
  `the volume keeps no access lists` or `<call> failed: <os>` (`<call>` is a
  Win32 call, or `path::absolute` with its
  error as `<os>`). The open of the containing folder and the create's own `CreateFileW` carry no such
  prefix: their detail is `create: <os>`, the OS error with its code kept. There is no fallback to the folder's
  list; a temp already made is removed and the key path is untouched. SYSTEM and members of Administrators can still reach the
  file through their privileges, as root can on unix.
- **A key directory that cannot hold a hard link is refused.** There is no
  fallback to an in-place create: the key file is never written non-atomically.
  When the link fails because the key directory cannot hold a hard link, the
  create is `installKeyUnavailable` at the key path with the pinned detail
  `the key directory cannot hold a hard link, which the atomic key write needs: <os>`,
  where `<os>` is the operating system's error text (`<strerror> (os error
  <errno>)`; Rust `io::Error` Display, Swift `osErrorText(code:)`), for example
  `the key directory cannot hold a hard link, which the atomic key write needs: Cross-device link (os error 18)`
  for `EXDEV` on Darwin. The phrase is `install_key_phrase::key_links_unsupported`
  (Rust) and `InstallKeyPhrase.keyLinksUnsupported` (Swift). The temp is
  removed, best effort (below), and nothing is written at the key path. On unix
  both ports read the cause from the raw errno: `EPERM`, `EXDEV`, `ENOTSUP` or
  `EOPNOTSUPP` (the same set that sends the backup record write on to its
  no-replace rename, § 8.3). The Rust port on Windows reads it from a `hard_link`
  error of kind `ErrorKind::Unsupported` or raw OS error 1
  (`ERROR_INVALID_FUNCTION`), 17 (`ERROR_NOT_SAME_DEVICE`) or 50
  (`ERROR_NOT_SUPPORTED`); that branch compiles only on Windows and no test
  runs it.
- **Outcomes, in both ports.** A key directory that cannot be made is
  `installKeyUnavailable` at the key path with detail `create dir: <os>`. An
  entry at the key path when the link runs is `installKeyExists` or
  `installKeyPathOccupied`, left untouched. A key directory that cannot hold
  a hard link is `installKeyUnavailable` with the pinned phrase above. Every
  other failure of staging, publish, the temp's unlink after publish or the
  directory fsync is `installKeyUnavailable` at the key path with detail
  `create: <os>` (§ 8.7).
- **Temp cleanup is best effort.** On a failure after the temp exists,
  including the refusal of a key directory that cannot hold a hard link, the
  create makes one attempt to unlink the temp. A failure of that unlink is not reported over the original error,
  and a temp that survives it is a stale create temp (below).
- **What a crash or failure leaves at the key path.** A failed or interrupted
  staging or publish never writes the key path: it holds what it held before
  or, once the link has succeeded, the complete key. The create is atomic with
  no exception: no crash or failure of the create leaves a short key file.
- **A stale create temp.** A crash before publish, a crash between the link and
  the temp's unlink, or a temp unlink that failed (after publish, or in the
  best-effort cleanup) can leave a `.db.key.create-*` temp in the key
  directory; once the link has succeeded it is a second hard link to the key.
  It is not swept, and load, read and create never read it. Removal's R-45
  check reports it as `installKeyDirectoryInUse` naming it, exactly as a stale
  repair temp (§ 8.6a step 2); deleting it by hand clears the refusal.
- **Test seam.** Both ports reach the fill and publish steps through an
  internal seam: Rust `create_key_file_with(directory, key, fill, publish)` and
  Swift `createKeyFile(_:inDirectory:fill:publish:)`, whose `fill` and
  `publish` default to production, inside the `MOOTX01_HARNESS_KEYFILE` fence.
  Production binds publish to the hard link;
  the tests inject failures and races through it. Neither is public API.
- **Close parity.** Every staging temp on a write path reports a `close(2)`
  error as a failure of that step, in both ports: the key create's temp here
  (`create: <os>`), the backup record's temp (§ 8.3, `write the key backup:
  <os>`) and the repair temp (§ 8.6b, `repair: <os>`). The temp is then
  removed, best effort, and nothing is published. The first error wins: a
  failed mode pin, write or fsync is the error reported, and a close that
  fails after it is not reported over it. Both ports stage through one fill
  (Rust `stage_temp`, Swift `fillTemp`) that owns the descriptor, closes it on
  every path and returns the close result. The close step is an internal seam
  in both ports, not public API: Rust `stage_temp` is
  `stage_temp_with(file, bytes, close)` with `close_observed` as the close, and
  Swift `fillTemp(_:_:close:)` takes the close with close(2) as its default;
  the `fill` seams of the staging callers default to `{ fillTemp($0, $1) }`.
  The close step runs after the write and the fsync whatever they returned, and
  its error is returned only when they succeeded. The tests pass a close that
  closes the descriptor and then reports `EIO`, so the close gate they test is
  the production staging's (§ 10). The opens that do not write a
  published file do not observe `close(2)`, in both ports: the read-only
  opens, the handle opened to fsync a folder, and the empty export
  destination (§ 5.1 step 7).
- Reads do not follow links. Both ports open with `O_NOFOLLOW | O_NONBLOCK |
  O_CLOEXEC`. Swift names the set `keyFileOpenFlags`, and a test checks that it
  carries `O_CLOEXEC`; Rust std adds `O_CLOEXEC` to every open on unix
  (Rust on unix declares the two flag values itself, for Darwin and for Linux
  x86_64 and aarch64, whose `O_NOFOLLOW` values differ; another unix target
  fails to compile). The Linux values run under a gate only when `make
  check-linux` is run by hand (a maintainer script); it is in neither
  `test-checks` nor `test-full`. A link at the path is refused by the open
  with ELOOP; a FIFO does not block the open.
  After the open, the opened file must be a regular file with the same device
  and inode as an `lstat` of the path; otherwise the read fails with the fixed
  text `the entry changed while it was opened; links are not followed`. Every
  read failure is treated as an unreadable file.
- Any `lstat` failure other than "not found" (for example no search
  permission on the parent directory) is `installKeyUnavailable` with the
  detail `inspect: <os>`. It is never treated as absent and never licenses a
  create.

### 8.3 The backup location

| Form | Where | Ports |
|---|---|---|
| Directory | A folder holding one record file per key directory. Default: `$HOME/.mootx01-key-backup`. | Both |
| Registry | One `REG_BINARY` value per key directory under `HKEY_CURRENT_USER\Software\MOOTx01\InstallKeyBackup`, a subkey created owner-only (below). The value name is the record name (§ 8.4). | Rust, Windows builds only |

The default (`platformDefault()`, `platform_default()`) is the registry on
Windows and the directory form everywhere else. The Swift default is always
the directory form.

The form that takes `HOME` as a value is public interface too: Rust
`platform_default_from_home(home: Option<OsString>)` (not on Windows, like the
directory form it returns), Swift
`EstateEncryptionMigrator.InstallKeyBackup.platformDefault(home:)` (in the
`MOOTX01_HARNESS_KEYFILE` build, where the Swift install-key custody and
`platformDefault()` are compiled). It applies the same rules and the same
refusals (§ 8.7) to the `HOME` it is given, so a consumer that needs the backup
location calls it rather than keeping its own copy (ADR 0267).

Directory form rules:

- The folder is created with `mkdir` at mode `0700`, then `chmod 0700`. Its
  parent directories are created with the default mode. Create makes a missing
  folder at § 8.6 step 4, and load's backup write makes it the same way
  (§ 8.5). A `mkdir` that finds the folder already there (`EEXIST`: another
  starter made it after it was checked) runs the checks of the next bullet on
  it once more, uses a folder that passes with no `chmod`, and otherwise ends
  as § 8.6 step 4 says.
- An existing folder is refused with `installKeyUnavailable` when it is a
  symbolic link or not a directory, or when its mode has any group or other
  bit set (unix). The detail names the `chmod 700` that fixes it. The folder
  holds copies of keys, so a folder other users can reach is not used or
  extended.
- This check runs on every load, create and repair, before the key file is read and
  before any record is read. It is skipped only when the key path check has
  already failed: an occupied key path (K-3 wins), a key path that cannot be
  inspected, or, for a create, an existing key file.
- A record is written to a temp file in the backup folder, then published under
  its record name. The temp is named `.<record name>.<16 lowercase hex>.tmp`;
  the leading dot means it can never look like a record name (§ 8.4). It is
  created with `O_CREAT | O_EXCL` and mode `0600` (Swift also `O_NOFOLLOW`), its
  mode is then set to `0600` explicitly so the umask does not change it, its
  bytes are written in full and fsynced, and it is closed. A `close(2)` error
  is a failed write, `write the key backup: <os>`, in both ports (close
  parity, § 8.2). A temp name already taken is retried
  with a fresh suffix, at most eight attempts. When every attempt finds its
  name taken, the write is `installKeyExists` naming the record, in both ports,
  as an entry at the record name is: the entries at the taken names are kept,
  and nothing is published. Any other failure to make the temp (the open; in
  Rust also the suffix source and the mode pin) is `installKeyUnavailable`,
  `write the key backup: <os>`.
  A temp left by an interrupted write (a crash between its creation and its
  unlink) is swept by `removeInstallKey` (§ 8.6a, step 5).
- The record is published by a hard link from the temp to the record name, or,
  in a folder that cannot hold one, by the no-replace rename of the next
  bullet. The link fails on any existing entry (a file, a link, a dangling link or a
  directory) and never replaces it. An existing entry at the record name is
  reported as `installKeyExists`.
- A folder that cannot hold a hard link takes the record by a rename with no
  replace instead (unix only). The rename runs when the link fails with
  `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`, matched on the raw errno and not
  on an error kind: a filesystem without hard links (FAT, exFAT, some network
  and FUSE mounts) and a link across mounts give these. The staged temp, whose
  bytes are already complete and fsynced, is renamed to the record name with
  no replace: on macOS and iOS `renamex_np` with `RENAME_EXCL` (both ports), on
  Linux `renameat2` with `RENAME_NOREPLACE` (Rust only; the Swift port is
  Apple-only). The Rust port declares both calls itself, as it declares
  `close`, because the crate takes no `libc` dependency. The rename is atomic
  and fails on any existing entry as the link does, so an existing entry (a
  file, a link, a dangling link or a directory) is neither followed nor
  changed: a rename that fails with `EEXIST` keeps the entry and is reported as
  `installKeyExists`. The rename consumes the temp, so nothing is left to
  unlink. The record name never names a partial file: it shows nothing or the
  whole record. `ENOTSUP` and `EOPNOTSUPP` are two values on macOS (45 and
  102) and one on Linux (95).
- **A folder that can hold neither is refused.** When the rename fails too
  because the filesystem or kernel has no no-replace rename (`ENOTSUP`,
  `EOPNOTSUPP`, `EINVAL` or `ENOSYS`, matched on the raw errno; `EINVAL` is
  Linux `renameat2` on a filesystem without `RENAME_NOREPLACE`, `ENOSYS` a
  kernel without `renameat2`), the write is `installKeyUnavailable` at the
  record path with the pinned detail `the key backup folder can hold neither a
  hard link nor a no-replace rename, which the atomic backup write needs:
  <os>`, where `<os>` is the rename's error text, as in § 8.2. The phrase is
  `install_key_phrase::backup_links_unsupported` (Rust) and
  `InstallKeyPhrase.backupLinksUnsupported` (Swift), byte-identical between
  the ports (ER-2). A rename that fails with any other errno is
  `installKeyUnavailable`, `write the key backup: <os>`. In every case the
  temp is removed, best effort, and nothing is written at the record name: the
  record is only ever published by the link or the rename. `ENOSYS` is 78
  on Darwin and 38 on Linux. A target that is not unix has no rename route:
  the link's own error is the result. Windows keeps the registry form.
- A link that fails with `EEXIST` is reported as `installKeyExists` and no
  rename is tried. A link that fails with any other errno (`EACCES`, `EIO`
  and the rest) is `installKeyUnavailable`, `write the key backup: <os>`, and
  no rename is tried. A record write that fails or is refused after the key
  file is written leaves the key file, and a later load reads the record name
  as the failure left it. A failure before the publish that leaves the name
  absent (staging, a `close(2)` error included; a link or rename error other
  than `EEXIST`; all eight temp names taken; the refusal above) leaves no
  record, and each later load retries the record write and reports the failure
  until the folder can hold the record. `EEXIST` at the link or the rename
  leaves the entry found there (another writer's record) untouched, and a
  later load reads that entry like any record (§ 8.5): it returns the key file
  when the record holds this key, and otherwise reports
  `installKeyBackupMismatch` or the unusable record. A failure after the
  publish (the temp's unlink or the folder fsync) leaves the complete record,
  and a later load reads the matching record and returns the key file (§ 8.6,
  step 7).
- When staging the temp (its write, fsync or close), the link or the rename
  fails or is refused, the temp is removed, best effort, and the error is
  returned. After a successful link the temp is removed; a failure to remove
  it is returned as the error, and the record stays at its final name,
  complete. After a successful rename the temp name is consumed and is never
  unlinked. After a successful link or rename, on unix the backup folder is
  fsynced, and a failure there is returned as the error in the same way, with
  the complete record in place and no temp unlinked.
- An existing record is never overwritten, by the link or by the rename.
- Reading creates nothing. A missing folder is "no backup".

Registry form rules:

- The subkey `HKEY_CURRENT_USER\Software\MOOTx01\InstallKeyBackup` is created
  owner-only (R-367): on Windows (Rust), with an access list given at creation
  that names the user the process runs as as owner and only entry
  (`KEY_ALL_ACCESS`), with inheritance off. The read, the write and the delete
  each create the subkey this way when it is absent. Where the list cannot be
  set, nothing is created or written and the call refuses (`owner-only access
  list: <cause>`; on a read, inside `the backup record cannot be read: …`). A
  subkey that already exists is opened as it is; `mootx01 upgrade` sets the
  list on it. Registry values carry no list of their own; the subkey's list
  protects them.
- The registry has no exclusive create for values, so a record write checks
  for an existing value and then sets it.
- Reading opens the subkey with a create-or-open call. A read can therefore
  leave an empty subkey in the user's own hive. An empty subkey reads as no
  backup.

### 8.4 The backup record

- **Name.** The lowercase hex FNV-1a-64 of the key directory's path, 16
  digits, zero-padded. Offset basis `0xcbf29ce484222325`, prime
  `0x100000001b3`, over the path's UTF-8 bytes.
- **Path.** The path is made absolute (a relative path is joined to the
  current directory), then folded lexically over its components: `.` and
  empty components are dropped, `..` removes the previous component and stays
  at the root, and there is no trailing separator. It is not resolved through
  symbolic links and the file system is not consulted, so the name is the same
  before and after the directory exists. A key directory reached through two
  link paths has two records. The Rust port refuses a path that is not valid
  UTF-8.
- **Content.** The 32 key bytes, followed by the folded directory path in
  UTF-8.
- **Match.** A record is this directory's backup only when its bytes after
  the first 32 equal this directory's folded path. A shorter record, or a
  record for another path with the same name, is unusable: it is never read as
  a key for this directory and never overwritten.

Known vectors, asserted by both ports:

| Input | FNV-1a-64 |
|---|---|
| `""` (no bytes) | `cbf29ce484222325` |
| `"a"` | `af63dc4c8601ec8c` |
| `"/estates"` | `0dbd0cd0df43b013` |
| `"/private/tmp/nonexistent-ee-install-key-r12/estates"` | `d2bab5cb5443c042` |

The third also stands for `/estates/`, `/estates/./` and `/x/../estates/.`.
The fourth is a path under `/private/tmp` that does not exist: its name does
not change when the directory is created.

### 8.5 Load

`loadInstallKey(inDirectory:backup:)` / `load_install_key(directory, &backup)`
returns the key and where it came from (`source`: `keyFile`,
`restoredFromBackup` or `recreatedFromBackup`). It never creates a first key.

| Key path (`lstat`, never followed) | Backup | Result |
|---|---|---|
| link, directory or other | any | `installKeyPathOccupied`; nothing is read or written |
| regular, readable, 32 bytes | absent | the backup record is written; `keyFile` |
| regular, readable, 32 bytes | same bytes | `keyFile` |
| regular, readable, 32 bytes | different bytes | `installKeyBackupMismatch`; nothing is written |
| regular, readable, 32 bytes | present but unusable | `installKeyUnavailable` naming the record |
| regular, unreadable or wrong length | good | the backup key; `restoredFromBackup`; the key file is untouched |
| absent | good | the key file is recreated from the backup (staged `0600` temp, no-replace publish, § 8.2); `recreatedFromBackup` |
| unreadable, wrong length or absent | absent or unusable | `installKeyUnrecoverable` |

Load leaves an unusable key file untouched; it does not implicitly repair
it. A caller that needs to replace a key file of the wrong length uses the
separate § 8.6b call with the backup key, under ruling R-79 and ruling R-200.
That call refuses a key file it cannot read (ruling R-237): the user makes it
readable, or moves it aside, first.

"Absent" for the backup includes a missing backup folder. "Unusable" means
the record cannot be inspected or read, is not a regular file, is shorter than
a key, or belongs to another directory.

The order of checks is fixed: the key path is classified first, then the
backup folder is validated and the record read, then the key file is read.
An occupied key path is therefore reported even when the backup folder is
bad, and a bad backup folder is reported even when the key file is also
unreadable.

With a good key and an unusable record, the load stops with
`installKeyUnavailable` rather than running without a usable backup. The
record is never overwritten, so only the user can clear the cause.

If a record appears after the load read it as absent (a concurrent writer),
the backup write is refused and reported as `installKeyUnavailable` with the
detail "a backup record appeared while the key was being backed up; it is
never overwritten". The record that appeared is kept untouched, and a later
load reads it like any record. A backup write that finds all eight temp names
taken (§ 8.3) is reported the same way, with the same detail, although nothing
is then published at the record name; a later load that finds no record
retries the write.

Load's backup write creates a missing backup folder as § 8.6 step 4 does, and
meets the same race. When its `mkdir` finds the folder already there
(`EEXIST`: another starter made it after this load found the folder missing),
the folder checks of § 8.3 run on it once more, with no retry. A folder that
passes them is used as it is, with no `chmod`, and the record is written into
it. One that fails returns that check's refusal, as the load's own folder
check returns it. One that is gone again returns the create's own error
unchanged (`create the key backup folder: <os>`, § 8.7). In those two cases
the load returns no key, the key file is untouched, and no record is written.

A backup folder that can hold neither a hard link nor a no-replace rename
refuses load's backup write (§ 8.3), and the refusal passes through
unchanged: `installKeyUnavailable` at the record path with the pinned phrase
of § 8.3. The load returns no key, the key file is untouched, and no record
is written. Each later load retries the write and reports the same refusal
until the folder can hold the record.

**Read (ruling R-266).** `readInstallKey(inDirectory:)` / `read_install_key(directory)`
returns the 32 key bytes and nothing else. It takes no backup argument. It
never creates a key, mints one, or recreates `db.key` from a backup. It never
reads, writes or creates a backup folder or record, never creates the key
directory, and never follows a link at the key path. The key
path is classified with `lstat` before anything is read, as load classifies it.
The outcomes are:

| Key path (`lstat`, never followed) | Result |
|---|---|
| absent, or its directory absent | `installKeyUnavailable` at the key path, detail `the key file is absent`; nothing is created |
| link, directory or other | `installKeyPathOccupied` with its kind; nothing is read or written |
| `lstat` fails, other than not found | `installKeyUnavailable` at the key path, detail `inspect: <os>` |
| regular, readable, not 32 bytes | `installKeyMalformed` with the key path and the byte count |
| regular, unreadable | `installKeyUnavailable` at the key path, detail `the key file cannot be read: <os>`, where `<os>` is the fixed text of § 8.2 when the entry changed while it was opened |
| regular, readable, 32 bytes | the 32 bytes |

The read does not consult the backup. A good key with a mismatching backup
still returns the key. A good key returns its bytes whether the backup is
absent, matches or is unusable, and no record is written. With a good key and
an absent backup, load writes a backup record and the read does not.
An `installKeyBackupMismatch` or an unusable record is never raised by the
read. The read is the call for a caller that must write nothing, including
PersistenceKit's Rust delete read; it does not replace load for an open path,
which keeps calling load (caller duty 2). Each state reuses an existing case
and phrase, so the read adds no `MigrationError` case (§ 8.7, ER-2).

### 8.6 Create

`createInstallKey(inDirectory:backup:)` / `create_install_key(directory, &backup)`
makes the first key for a directory and returns it. Only the installer and
the first-encryption path call it (K-4).

The steps run in this order, in both ports:

1. Classify the key path. A regular file is `installKeyExists`. A link,
   directory or other entry is `installKeyPathOccupied`.
2. Validate an existing backup folder and look for a record. This step never
   creates the folder: a missing folder holds no record. If any record exists
   at this directory's record name, this directory's or another's, the result
   is `installKeyExists` naming the record.
3. Scan the key directory for an encrypted estate (R-78, below). A refusal is
   `installKeyMissingForEncryptedEstate`; a listing or a manifest read that
   fails is `installKeyUnavailable`. A SQLite initialisation refusal met at the
   manifest read propagates unchanged in both ports as `sqliteInitializeFailed(rc:)`
   / `SqliteInitializeFailed { rc }` (§ 5.0, § 6); it is not this error.
4. Create a missing backup folder at `0700`. If that create finds the folder
   already there (`EEXIST`: another first starter made it after step 2), step
   2's folder checks run on it once more, with no retry. A folder that passes
   them is used as it is, with no `chmod`: only a folder this create made gets
   the `chmod 0700` of § 8.3. One that fails returns that check's refusal as
   step 2 returns it. One that is gone again returns the create's own error
   unchanged. In each case nothing has been written.
5. Take 32 bytes from the operating system's random source.
6. Write the key file: a staged `0600` temp published with no replace
   (§ 8.2).
7. Write the backup record, as § 8.3 describes.

The key file from step 6 is not removed when step 7 fails. If step 7 fails
before the record is published and leaves the record name absent (§ 8.3:
staging, a link or rename error other than `EEXIST`, all eight temp names
taken, or the refusal), no record exists and the key file stays in place.
Every later load of that directory retries the record write from that
key (§ 8.5). While the backup folder cannot hold the record, each such load
reports the record-write failure as `installKeyUnavailable` at the record
location, so no load succeeds without a backup. Once the folder can hold the
record, the next load writes it. A backup folder that can hold neither a
hard link nor a no-replace rename (§ 8.3) is such a step-7 failure: the
create returns `installKeyUnavailable` at the record path with the pinned
phrase of § 8.3, the key file stays, and each later load retries the record
write and reports the same refusal until the folder can hold the record.
If the link or the rename finds an entry at the record name (`EEXIST`:
another writer's record, published after step 2), step 7 is
`installKeyExists` naming it, the entry is kept untouched, and a later load
reads it as § 8.5 reads any record: the key file is returned when the record
holds this key, and otherwise the load reports `installKeyBackupMismatch` or
the unusable record.
If the record was published and then its temp could not be removed or the
backup folder could not be fsynced, the error is returned and the record exists
at its final name, complete.

**The R-78 scan (step 3).** A new key cannot open an estate that an older key
encrypted, so create never makes a key over a directory that holds one (R-78,
amended 2026-10-17 and 2026-10-18). The scan finds estates by their manifests
and by their database paths, and lists only the direct entries of the key
directory. A database path is a top-level entry whose name ends, case-sensitively
and by raw bytes, in `.sqlite`. That is the constant `ESTATE_DATABASE_SUFFIX` in
Rust and `estateDatabaseSuffix` in Swift. No other name is a candidate, so no
other name blocks a create. The scan is public in both ports and always compiled, with no fence (§ 8.9): Rust `encrypted_estate_in(directory: &Path) -> MigrationResult<Option<String>>` at the crate root, and Swift `EstateEncryptionMigrator.encryptedEstate(in: URL) throws -> String?`. It returns the lowest blocking direct entry name by raw bytes, or nothing. A caller that mints a first key by any path other than create runs the scan first (INTERFACE caller duty 11). The rules below say what blocks:

- An empty directory path is scanned as `.`, the current directory
  (`encrypted_estate_in` / `encryptedEstate(in:)`).
- A directory that does not exist holds nothing, and create proceeds as it did
  before this rule (§ 8.2).
- Any other listing failure, when the directory is opened or an entry is read,
  is `installKeyUnavailable` at the directory, with the detail
  `list the key directory: <os>`.
- **(a) The manifest.** An entry named exactly `estate.json` is GeniusLocusKit's
  estate manifest. It blocks when its top-level `encryption` member is the JSON
  string `"encrypted"`, exactly. Content that is not UTF-8, not valid JSON, or
  whose `encryption` member is missing, nested, of another type or of another
  value (`"plaintext"`, `"Encrypted"`) does not block. Formatting and member
  order do not matter. One leading UTF-8 byte-order mark is dropped first.
  Both ports evaluate the same SQLite JSON1 query on an in-memory connection.
  SQLite 3.39 and 3.53 were measured to read three kinds of input differently:
  a member name holding an escape
  sequence (`{"\u0065ncryption":"encrypted"}` is encrypted to 3.53 and not
  to 3.39), a string holding the escape `\u0000` (the object
  `{"encryption":"encrypted\u0000"}` is encrypted to 3.39 and not to 3.53),
  and nesting between 1001 and 2000 levels. A shape check in both ports
  (`manifest_shape_check` / `manifestShapeCheck`) refuses all three before
  SQLite reads the manifest, so the ports accept and refuse the same bytes
  whatever SQLite release is linked.
- The manifest is read without following a link. Each of these is
  `installKeyUnavailable` at the directory, never "not encrypted": an `lstat`
  failure (`inspect estate.json: <os>`), an entry that is not a regular file
  (`estate.json is not a regular file (links are not followed)`), a file over
  65536 bytes (`estate.json is <n> bytes, more than the 65536 an estate
  manifest may hold`), a file that grew past 65536 bytes after the `lstat`
  (`estate.json grew past the 65536 bytes an estate manifest may hold while it
  was read`; at most 65537 bytes are read), a read failure
  (`read estate.json: <os>`), a member name holding an escape sequence
  (`check estate.json: a member name holds an escape sequence`), a string
  holding the escape `\u0000` (`check estate.json: a string holds the escape
  \u0000`), nesting deeper
  than 1000 levels (`check estate.json: the JSON nests deeper than 1000
  levels`), and a failure of the JSON query itself (`check estate.json: SQLite
  could not evaluate the manifest`). The shape check reads only strings and
  brackets, so it can refuse bytes that are not valid JSON; refusing is the
  fail-closed side.
- **(b) The database paths.** Every top-level entry whose name ends in
  `.sqlite` is a candidate. Each candidate is classified
  with the § 4 classifier (`detect_estate_file_state` and
  `detectEstateFileState(at:)`) and blocks when it classifies `ciphertext`,
  whatever the manifest records. A zero-length candidate with one link
  classifies `empty` and does not block; one whose `-wal` or `-journal` holds
  bytes classifies `ciphertext` (§ 4, R-55) and blocks. A real directory with
  such a name classifies `absent` and does not block; a symbolic link with such
  a name is followed only to classify it (see below). SQLite's sidecars end in
  `-wal`, `-shm` or `-journal`, so they are never candidates; the database
  decides.
  The stores the libraries write under these suffixes are:
  - GeniusLocusKit's `estate.sqlite` and `<stem>.queue.sqlite`, the queue
    sibling that PersistenceKit's `EstateConfiguration` derives from the
    estate's stem;
  - CorpusKit's B-29 import shards, `import-shard-<stem>-s<i>.sqlite` in Swift
    and `import-shard-<stem>-w<w>.sqlite` in Rust. They are written only in the
    estate database's own directory and are keyed with the estate key;
  - moot-mgr's flat `<uuid>.sqlite`.

  `.sqlite3` is not a candidate. Its one production writer is GeniusLocusKit's
  geometry-normalization sibling `<stem>.geo_normalize_tmp.sqlite3` (Swift
  `SQLiteStorage+Geometry.swift`, Rust `geometry_normalization.rs`). When an
  estate's reserve byte 20 is not zero, the sibling is created beside the database
  at owner-only permissions and filled with an unkeyed copy of the estate's data.
  It is then renamed over the database, or deleted if the run fails. Both ports
  skip an estate that SQLCipher encrypts page by page: Swift by its `.fullDatabase`
  mode, and Rust when a `db.key` sits beside the database (the key-backed check in
  `geometry_normalization.rs`). An estate with no `db.key` beside it is not skipped
  by that check. Rust runs its WAL checkpoint on the database before it creates the
  sibling, and without the key the checkpoint on a ciphertext file fails before the
  sibling exists, so no keyed sibling is created. The sibling is plaintext while it
  is being filled, and the scan never reads a `.sqlite3` name, so the sibling never
  blocks a create in any
  state. A run that crashes leaves the sibling; the next run removes it before it
  starts.

  `.db` has no production writer and is not a candidate. A file with that name
  never blocks a create, whatever its bytes, so a Windows `Thumbs.db` does not
  refuse the first key.

  The scan stays top-level, and an estate in a subdirectory keeps its own `db.key`
  beside it. `<name>.sqlite.encrypting` is migrate's working copy. It holds
  ciphertext while migrate runs, and it is not a candidate, because it does not end
  in `.sqlite`. ruling R-78 (2026-10-17 06:00, amended 06:30) blocks
  only on an `estate.json` that records `encryption: encrypted`, or on a file at an
  estate's database path that classifies as ciphertext. The working copy is neither,
  so a stale copy does not block the first key. Nothing is stranded, because the
  copy is never the only copy of the estate. `migrate` refuses a directory at `<name>.sqlite.encrypting` or
  `<name>.sqlite.encrypting-journal` before anything else (§ 5 M-4), then deletes
  any stale copy (§ 5 step 1), then stops the daemon (§ 5 step 2), and only then
  exports. The plaintext original stays at
  `<name>.sqlite` until the swap. Both ports first hard-link the plaintext to
  `<name>.sqlite.pre-encryption` (Rust `swap_files_in_place`; Swift `swapIntoPlace`). The rename then
  replaces `<name>.sqlite` in one step, in both swap functions and on every platform (§ 5.3 step 3), so the plaintext stays at `<name>.sqlite` until it lands. Neither swap removes the canonical entry first, and the `.pre-encryption` hard link holds the plaintext's bytes throughout. `<name>.sqlite.pre-encryption` is not a candidate either.

  The suffix match is case-sensitive, by raw bytes. On a case-insensitive volume
  (the APFS default) a name in other case, such as `X.DB` or `ESTATE.SQLITE`, is
  not a candidate and does not block, whatever its bytes. No library writes an
  upper-case name, so the rule misses no estate that a library writes.

  A symbolic link with a candidate name is followed only to classify it. A link to
  a plaintext database is `plaintext`, and a link to a ciphertext file is
  `ciphertext`. A link to a directory, a dangling link, or a link to a zero-length
  file classifies `ciphertext` and refuses the first key, because `empty` is
  decided only for the entry at the path itself, a regular file with one link,
  never through a link. A real directory with a candidate name is `absent` and
  does not block.
- Every other entry is skipped unread: `db.key`, `.DS_Store`, a README, a lock
  file, a file of another extension, and subdirectories. Non-store siblings
  never block, whatever their bytes: `estate.vectors.vec`, `estate.pid`,
  `encode.drain.lease`, `no-encrypt`, `.DS_Store` and READMEs. An estate in a
  subdirectory keeps its own `db.key` beside it, so the scan does not descend.

The refusal names the lowest blocking entry by raw name bytes (`estate.json`
before `estate.sqlite`), so the name does not depend on the listing order. The fix-it restores `db.key` or its backup, and the next create stops at
step 1 or step 2 with `installKeyExists`.

A refusal at steps 1 to 3 writes nothing: no key file, no backup record and no
backup folder. An existing key or record keeps its `installKeyExists` error
whatever the key directory holds, because steps 1 and 2 run before the scan.
The `estate` field is the bare file name, in lossy UTF-8 for a name that is
not valid UTF-8, and it is not escaped (§ 12).

Steps 2 to 4 all run before the key file is written, so a backup folder that
is refused there (one that cannot be made, is not a directory, or other users
can reach) leaves no key file behind. A folder that passes those checks but
cannot publish the record atomically is found only at step 7, after the key
file is written, and leaves the key file (below).

GeniusLocusKit's first-key path creates its key before it writes the ciphertext
estate. In Swift it calls `createFirstKey()`, which takes no directory and does
not run this scan. In Rust, `provide_new_estate_key` calls `create_install_key`,
which does. PersistenceKit's Rust `ensure_install_key` runs the scan after a
failed read and before any write, and refuses an encrypted estate with
`BackendUnavailable` (R-78).

A failure in step 7 is returned as the error and the key file stays in place.
If the failure came before the record was published and left the record name
absent, the next load finds a good key file with no record and retries the
record write. While the folder
cannot hold the record, that load reports `installKeyUnavailable` (§ 8.6,
step 7); for a folder that can hold neither a hard link nor a no-replace
rename, every such load reports the refusal with the pinned phrase of § 8.3
until the folder can hold the record. If the link or the rename found an
entry at the record name (`EEXIST`), the next load reads that entry instead,
as above. If the record was published and then
its temp's unlink or the backup folder's fsync failed, the complete record
exists, and the next load reads the matching record and returns the key file
(`keyFile`) without writing a record or reporting `installKeyUnavailable`. A
failure in step 6 during staging or publish leaves no record and writes
nothing at the key path, so where the path was absent a second create can
run; a failure of the temp's unlink or the directory sync after the publish
leaves the complete key file, which the next load reads as above. A create
temp that survives any of these is the stale create temp of § 8.2. A key
directory that cannot hold a hard link is refused in step 6 the same way: no
record, nothing at the key path (§ 8.2). There is no exception: no create
leaves a short key file.

### 8.6a Remove

`removeInstallKey(inDirectory:backup:)` / `remove_install_key(directory, &backup)`
removes the key file for a directory, then that directory's backup record, then
the staging temps of that record (step 5). The temps are listed and inspected as
a check before anything is deleted (step 3), so a backup folder that cannot be
listed, or a temp name that holds anything but a regular file, refuses with the
key file and the record still in place. It returns nothing on success. The numbering keeps § 8.7 and § 8.8 where other documents cite them.

The removal exception to K-2 (ruling R-33), beside the explicit repair
exception (§ 8.6b, ruling R-79 and ruling R-200). Call remove only when the estate itself is
removed: the elevated `db delete`, and the `fail_closed` cleanup of `db create`
for a directory and key that command made. The caller removes the estate's
files FIRST and calls this afterwards, so a deletion that stops part-way
leaves data that is still readable. A key outlives nothing it protects, and a
stale record would make the next estate created at the same path fail with
`installKeyBackupMismatch`. A recreated estate gets a new key.

A key belongs to a directory, and one directory may hold several estates under
one key: moot-mgr keys its whole estates directory. So the library enforces
"after the estate's files are gone" itself (R-45). R-33 reads "when the
estate's directory is otherwise empty".

Every check runs before anything is deleted, in this order, so a refusal
removes nothing:

1. Classify the key path with `lstat` (never followed).
2. List the key directory (R-45). Every entry other than `db.key` counts: an
   estate file of any length, its `-wal`, `-shm` or `-journal`, a dotfile, a
   subdirectory, a link. This includes a `.db.key.repair-*` temp left by a
   crash before repair's rename (§ 8.6b), and a `.db.key.create-*` temp left by
   a crash or a failed temp unlink during a key-file create (§ 8.2), which is
   a second hard link to the key when it outlived a successful link; remove does
   not sweep either kind from the key directory, and deleting it by hand clears
   the refusal. If any is there, the result is
   `installKeyDirectoryInUse(path, entry)`, where `path` is the key path and
   `entry` is the bare file name of the lowest such entry by raw name bytes (so
   the name does not depend on the listing order). A directory that does not
   exist holds nothing. A listing that fails for another reason is
   `installKeyUnavailable` at the directory (`list the key directory: <os>`).
3. Validate the backup folder and read this directory's record, as a load does
   (§ 8.3, § 8.5). Then list the backup folder, if it exists, for this
   directory's staging temps: each entry named exactly
   `.<record name>.<16 lowercase hex>.tmp` (§ 8.3). The listing is a check and
   deletes nothing. A folder that does not exist has no temps, and nothing is
   created. A listing that fails is `installKeyUnavailable` at the record
   (`remove the key backup: <os>`), with nothing removed. Each matching name is
   inspected with `lstat`, never followed. A name that is already gone
   (`ENOENT`) is skipped. A regular file is kept for step 5, and a hard link to
   the record is a regular file, so it is kept too. Anything else (a directory,
   a link dangling or not, a FIFO, a socket, a device) is not an entry this
   library wrote, because it writes only a regular file under a temp name: the
   result is `installKeyUnavailable` at that temp's full path (`the key backup
   staging temp is not a regular file`), with nothing removed. An inspection
   that fails for any other reason is `installKeyUnavailable` at that temp's
   full path (`inspect the key backup staging temp: <os>`), with nothing
   removed.
4. Delete the key file, then the record.
5. Unlink each staging temp listed in step 3, by its own name. A temp already
   gone counts as removed. Unlink never follows a link.

| Key path | Key directory | Backup record | Result |
|---|---|---|---|
| link, directory or other | any | any | `installKeyPathOccupied`; nothing removed |
| cannot be inspected | any | any | `installKeyUnavailable` (`inspect: <os>`); nothing removed |
| regular file or absent | holds an entry other than `db.key` | any | `installKeyDirectoryInUse` naming the lowest entry; nothing removed |
| regular file or absent | cannot be listed | any | `installKeyUnavailable` (`list the key directory: <os>`); nothing removed |
| regular file or absent | holds only `db.key`, or does not exist | folder is a link, not a directory, or reachable by group or other; or the record cannot be inspected or read, is not a regular file, or is shorter than a key | `installKeyUnavailable` naming the folder or the record; nothing removed |
| regular file or absent | holds only `db.key`, or does not exist | the backup folder exists and cannot be listed for staging temps | `installKeyUnavailable` at the record (`remove the key backup: <os>`); nothing removed |
| regular file or absent | holds only `db.key`, or does not exist | the backup folder holds a name `.<record name>.<16 lowercase hex>.tmp` that is not a regular file (a directory, a link, a FIFO or other) | `installKeyUnavailable` at that temp (`the key backup staging temp is not a regular file`); nothing removed |
| regular file or absent | holds only `db.key`, or does not exist | the backup folder holds such a name that cannot be inspected | `installKeyUnavailable` at that temp (`inspect the key backup staging temp: <os>`); nothing removed |
| regular file (any length) or absent | holds only `db.key`, or does not exist | this directory's, or absent | the key file is removed, then the record, then this directory's staging temps |
| regular file (any length) or absent | holds only `db.key`, or does not exist | another directory's | the key file is removed; the record is left; this directory's staging temps are removed |
| absent | empty, or does not exist | absent, with no staging temp of this directory in the folder | success; nothing removed, nothing created |
| absent | empty, or does not exist | absent, with a staging temp of this directory in the folder | the staging temps are removed (step 5); success |

- **R-33 rules.** A regular key file is removed whatever it holds, so a
  wrong-length or truncated file goes too. A record that belongs to another
  directory (an FNV name collision) holds THAT directory's key and is never
  removed. When whose record it is cannot be confirmed, neither the record
  nor the key file is removed. A colliding directory's staging temp carries the
  same record name, so the step-5 sweep removes it too; the colliding record is
  kept.
- **Partial failure.** An entry that is already gone when the delete runs
  counts as removed. If the key file cannot be removed, the result is
  `installKeyUnavailable` at the key file (`remove the key file: <os>`) and the
  record is untouched. If the record cannot be removed after the key file is
  gone, the result is `installKeyUnavailable` at the record (`remove the key
  backup: <os>`). The key file is already removed. If the staging temps cannot be
  listed (step 3), nothing is removed and the result is the same error at the
  record. A staging temp that is not a regular file, or that cannot be
  inspected (step 3), also removes nothing: the key file, the record and every
  temp stay, and the result is `installKeyUnavailable` at that temp's path. The
  entry is neither followed nor deleted. If a listed temp cannot be removed (step 5), the result is the same
  error at the record; the key file and the record are already removed, and the
  temps not yet removed stay in the folder. Removing the record and those temps
  by hand completes the deletion.
- **No lock.** The library takes no lock, and the checks and the deletes are
  not one atomic step. Between the listings in steps 2 and 3 and the unlinks in steps 4 and 5,
  an estate created in the same key directory is not seen, and its key is
  removed under it. The caller serialises estate creation and key removal per
  key directory (one process at a time creates estates in, or removes the key
  of, a given directory); this call does not.
- **Registry form.** The record is removed with `RegDeleteValueW`; a value that
  is already absent is success. Steps 3 and 5 have no folder, so they list and
  unlink no temps. The read in step 3 can leave an empty subkey
  (§ 8.3), created owner-only; if the owner-only list cannot be built, the read
  and the delete each refuse before any registry call (§ 8.7). This code has
  never been compiled (§ 12).
- **Swift.** On macOS the product key is the Keychain's, and PersistenceKit
  disposes it when an estate is removed (K-8). `removeInstallKey` is the file
  custody twin, so it is behind the same fence as `loadInstallKey` and
  `createInstallKey` (§ 8.9).

### 8.6b Repair

`repairInstallKey(_:inDirectory:backup:)` /
`repair_install_key(directory, &backup, key)` explicitly restores the key
held by this directory's backup, without minting a key or changing the
backup record (ruling R-79 and ruling R-200). It is a second exception to
K-2, beside removal under ruling R-33. It returns only an outcome:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKeyRepair { Replaced, Recreated, Unchanged }

pub fn repair_install_key(directory: &Path, backup: &InstallKeyBackup, key: &[u8])
    -> MigrationResult<InstallKeyRepair>
```

```swift
public enum InstallKeyRepair: Equatable, Sendable { case replaced, recreated, unchanged }

public static func repairInstallKey(
    _ key: Data, inDirectory directory: URL, backup: InstallKeyBackup
) throws -> InstallKeyRepair
```

The Rust call and outcome enum are unfenced, on the product path. The
Swift call and enum sit inside `MOOTX01_HARNESS_KEYFILE`, with the same file
semantics as Rust. Swift's product key is owned by PersistenceKit's
`KeychainKeyStore` in the Keychain, which has no unusable-file state. The
fence difference already exists for load, create and remove (K-8, H-1,
H-2); repair follows it under ruling R-79 and ruling R-200.

**Checks, in order.** Every refusal in this table writes nothing. The
error spellings below are Rust's; Swift uses the corresponding lower-camel
cases from § 8.7. No new error variant is introduced.

| Order | Key path (`lstat`, never followed) | Backup / supplied key | Result |
|---|---|---|---|
| 1 | link, directory or other entry | any | `InstallKeyPathOccupied { path, kind }`, with the same kind text as load; the entry is untouched (K-3) |
| 1 | cannot be inspected, other than not found | any | `InstallKeyUnavailable` at the key path, detail `inspect: <os text>` |
| 2 | regular file or absent | unusable backup folder | the same folder checks and errors as load (§ 8.3); nothing written |
| 2 | regular file or absent | record absent, including an empty or missing backup folder | `InstallKeyUnavailable` at the record location, detail `the backup record is absent` |
| 2 | regular file or absent | record unusable | `InstallKeyUnavailable` at the record location, with that record's phrase (§ 8.7) |
| 2 | regular file or absent | record present, but its key bytes differ from the supplied key, including any length mismatch | `InstallKeyBackupMismatch { path: key path, backup: record location }` |
| 3 | absent | record's key equals supplied key | recreate exactly as load's K-6 recreate, using `create_key_file` / `createKeyFile` (staged `0600` temp, no-replace publish, § 8.2); `Recreated` / `.recreated` |
| 3 | regular, readable, 32 bytes, equal to supplied key | record's key equals supplied key | success, `Unchanged` / `.unchanged`; no write, inode and mtime unchanged |
| 3 | regular, readable, 32 bytes, different from supplied key | record's key equals supplied key | `InstallKeyBackupMismatch { path: key path, backup: record location }`; file bytes, mode and inode unchanged |
| 3 | regular, readable, wrong length | record's key equals supplied key | replacement below; `Replaced` / `.replaced` |
| 3 | regular, unreadable | record's key equals supplied key | `InstallKeyUnavailable` at the key path, detail the key-file phrase `the key file cannot be read: <os>` (§ 8.7); file bytes, mode and inode unchanged; nothing written (ruling R-237) |

The backup is read exactly as load reads it, through `read_backup_record` /
`readBackupRecord`: the same folder validation, record validation and
unusable-folder errors. A record is usable only for this directory (§ 8.4).
Thus repair writes only bytes the backup holds for THIS directory (K-1,
K-5), never an arbitrary supplied key. Matching `db.key` alone is not enough:
the backup check still comes first. Load itself still leaves an unreadable
or wrong-length regular key file as found (§ 8.5, K-6).

**A key file repair cannot read is refused.** Repair cannot know what an
unreadable file holds, and it may hold a valid key different from the
backup's, which R-79 forbids discarding. When the key path is a regular file
and reading it fails, repair refuses with `InstallKeyUnavailable` at the key
path, detail the key-file phrase `the key file cannot be read: <os>` (§ 8.7).
It writes nothing: the file's bytes, mode and inode are unchanged. The user
acts first: make the file readable (repair then leaves it, replaces it or
refuses it by its content) or move it aside (repair then recreates it).
Meanwhile load returns the backup key for the same file and the estate opens
(K-6). This is ruling R-237, from security review Finding 1.

**Replacement of a wrong-length regular file.** The guarantees of these steps
are classified after step 5.

1. Create a staging temp in the key directory, named
   `.db.key.repair-<16 lowercase hex random>`, with
   `O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC` and mode `0600` on unix. Set
   `fchmod(fd, 0600)` so the mode is exactly `0600` whatever the umask, before
   any key byte is written.
2. Write all 32 backup key bytes, then `fsync` the descriptor and close it. A
   failed write, fsync or `close(2)` is `InstallKeyUnavailable` with detail
   `repair: <os text>`, in both ports, and step 5 removes the temp; the first
   error wins (close parity, § 8.2). Repair writes no backup record, so the
   backup write's refusal of § 8.3 never arises in repair.
3. Immediately before rename, `lstat` the key path again. If it is now a
   link, directory or other non-regular entry, remove the temp (step 5) and
   refuse with `InstallKeyPathOccupied`, leaving that entry untouched. If the
   key path is now absent, remove the temp (step 5) and refuse with
   `InstallKeyUnavailable` at the key path, detail
   `the key file changed during repair`.
4. Rename the temp to `db.key`. A rename failure is `InstallKeyUnavailable`
   with detail `repair: <os text>`, and step 5 removes the temp. On unix the
   key directory is then `fsync`ed; a failure there is also
   `InstallKeyUnavailable`, even though the rename has already installed the
   complete key. No temp name is left to remove at that point. Off unix the
   directory sync is not performed (see Platform behaviour).
5. Any failure after the temp exists, up to and including the rename, removes
   the temp before returning. The removal is best effort: it is one unlink
   whose result is ignored, and the error returned is the one that stopped
   repair, not the unlink's. If the unlink also fails, the temp stays in the
   key directory as the crash residual described under Residuals. Operational
   failures use `InstallKeyUnavailable` at the key path with detail
   `repair: <os text>`; the classified final-path refusals in step 3 keep
   their specific errors. A failure to create the temp removes nothing,
   because until it is created the temp is not repair's to remove. Repair
   never unlinks the original `db.key`, so a failed repair leaves it as it was.

**Guarantees: by construction, and by test.** Each property is classified
once. No test proves atomicity, and no test proves that the temp is never
wider than `0600`: the tests sample the staged temp before publish and the
final entry after it, not every instant between those points.

- *By construction, POSIX only.* `rename(2)` replaces the directory entry in
  one step, so `db.key` is at every instant either the old entry or the
  complete new key, never absent or partial. The staging temp is created
  `O_EXCL | O_NOFOLLOW` and set to `0600` before any key byte is written, so
  no byte is ever visible at a wider mode, and the rename publishes that same
  inode. Windows makes neither claim; the platform rule below applies.
- *Tested.* On unix (Swift: Darwin), the replaced `db.key` is mode `0600`
  under a new inode and holds
  the 32 backup bytes (the replacement vectors; both ports assert the new
  inode). A publish failure after the temp exists, the one post-staging
  failure the tests inject, removes the temp and leaves `db.key` with its
  bytes and, on unix, inode (`repair_failure_after_staging_removes_the_temp_and_keeps_db_key`
  and `repairFailureAfterStagingRemovesTempAndKeepsKeyFile`, § 10). A successful
  replacement leaves no temp (`repair_leaves_no_staging_temp`). The refusals in
  the checks table above have their own vectors.
- *Injection seam.* Both ports reach the publish step through an internal seam:
  Rust `repair_install_key_with`, and an internal Swift overload of
  `repairInstallKey` that takes `publish:`. Production binds it to rename; the
  failure test injects through it. Neither seam is public API.

**Residuals.** The final `lstat` and rename are separate operations; a
concurrent writer can change the entry between them. Rename replaces a
directory entry and never follows a symbolic link, but that last race is
not closed by the final check. K-3 refuses non-regular entries observed by
either check; it is not a lock across those checks and rename. A crash
between temp creation and rename, or a step 5 unlink that fails, can leave a
`.db.key.repair-*` temp in the key directory. `remove_install_key` / `removeInstallKey` then reports
`InstallKeyDirectoryInUse` / `installKeyDirectoryInUse` under its ruling
R-45 check (§ 8.6a), because it counts every entry other than `db.key`.
That repair temp is not a backup-record temp and is not swept by removal.
The Recreated row's create can leave a `.db.key.create-*` temp after a crash
or a failed temp unlink (§ 8.2), with the same R-45 report.

**Platform behaviour.** Rust on unix creates the staging temp with
`O_NOFOLLOW` and mode `0600` (§ 8.2, K-2), and `fsync`s the key directory
after the rename; that directory-sync failure is reported as
`InstallKeyUnavailable` even though the complete key is in place (step 4).
Rust off unix performs no directory sync, because opening a directory to sync
it is not portable to Windows, so that step cannot fail there. On Windows
the repair temp is created with the key-file create's owner-only list and
checked by its pin step (§ 8.2); a step other than the containing folder's open that cannot give the list is
`repair: owner-only access list: <cause>`, and the containing folder's open or the temp's own create failing
is `repair: <os>`. Rust on Windows publishes with `std::fs::rename`, which replaces an
existing file and fails when
the destination is a directory. A directory at `db.key` is refused before
publish by the checks in steps 1 and 3, so that failure is only a race. No
test exercises the Windows branch. Swift is Apple-only and POSIX throughout: `open`, `rename(2)`, `unlink` and
the directory `fsync` are the Darwin calls, and no Windows behaviour is
defined for Swift. PersistenceKit re-exports the Rust call and
`InstallKeyRepair` (ruling R-34), and `mootx01`'s `provide_install_key` is its
first caller: it calls repair when load reports `RestoredFromBackup`.
Repair replaces only a readable regular `db.key` of the wrong length and
refuses an unreadable file; `mootx01` reports that refusal without a
preliminary key-file read (§ 12, ruling R-237).

### 8.6c Owner-only keys under HKEY_CURRENT_USER (Rust, Windows only)

Two calls give an existing key under `HKEY_CURRENT_USER` the same owner-only
descriptor as the backup subkey (§ 8.3), so that descriptor is built in one
place. PersistenceKit re-exports both (ruling R-34); `mootx01`'s owner-only
upgrade step is their caller. Neither creates a key.

- `restrict_current_user_key_to_owner(subkey)` builds the owner-only
  descriptor, then opens the key once, as the key itself and not a registry
  link the name points through (`REG_OPTION_OPEN_LINK`), with `READ_CONTROL`,
  `WRITE_DAC`, `WRITE_OWNER` and `KEY_QUERY_VALUE`. On that one opened key it
  refuses a registry link, reads the owner, refuses an owner that is not the
  current user, and only then sets the current user as owner and an access
  list with one protected entry, `KA` for that user. It closes the key once.
  A refusal or a failure changes nothing. The results:
  - a failure to build the descriptor, or to read the token user or the
    key's owner, reads `owner-only access list: <call> failed: <os>`;
  - a missing key is `NotFound` (raw code 2), and the key is not created; any
    other failed open is its raw status, including access denied (raw code 5)
    on the user's own key when its access list does not allow the query;
  - a failed read of the key's link value, other than not found, is its raw
    status;
  - a registry link reads
    `owner-only access list: HKEY_CURRENT_USER\<subkey> is a registry link`;
  - an owner that is another account, or no owner, is `PermissionDenied`,
    `owner-only access list: HKEY_CURRENT_USER\<subkey> belongs to another account`;
  - a failed set is its raw status.
- `current_user_key_owned_by_current_user(subkey)` opens the key with
  `READ_CONTROL`: `None` when the key is missing, otherwise
  `Some(owner == current user)`; a key with no owner reads `Some(false)`. Any
  other open failure is its raw status; a failure to read the token user or
  the key's owner reads `owner-only access list: <call> failed: <os>`.

The restrict checks the owner itself, on the key it changes, so a key
swapped in after a caller's own check is never taken over. The link refusal
covers the last part of the name only: a link higher in the path is
followed, and the owner check on the opened key still refuses another
account's key. What remains is a key the same user already owns, in any
hive, receiving the owner-only list: no new right, since that owner can
already change the key's access list, and the same-user case this section's
callers already accept.
There is no Swift counterpart: Swift is Apple-only (§ 8.6b).

### 8.7 Errors

The messages of these cases are the same in both ports. `<path>` is the key
file path; `<backup>` is the backup record's location (a file path, or
`HKEY_CURRENT_USER\<subkey>\<record name>` for the registry form). `<estate>` is
the bare name of the entry that the create scan refused on: `estate.json`, or a
database whose name ends in `.sqlite` (§ 8.6, step 3).

| Case | Message |
|---|---|
| `installKeyPathOccupied(path, kind)` | `install key path <path> is occupied (<kind>), not a key file. MOOTx01 never deletes, replaces or follows what is there: move it aside, then start again.` `kind` is `symbolic link`, `directory` or `other`. |
| `installKeyUnrecoverable(path, backup, detail)` | `the estate key at <path> cannot be read and no usable backup was found at <backup> (<detail>). MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Restore db.key (32 bytes, owner-only) to <path> from your own copy, or restore the backup to <backup>, then start again.` |
| `installKeyBackupMismatch(path, backup)` | `the install key at <path> differs from its backup at <backup>; nothing was changed. Keep the copy that opens your estates, move the other aside, then start again.` |
| `installKeyExists(path)` | `an install key already exists at <path>; MOOTx01 never replaces an existing key` |
| `installKeyMissingForEncryptedEstate(path, backup, estate)` | `the estate key at <path> and its backup at <backup> are both missing, and <estate> in the same directory is an encrypted estate. MOOTx01 will not make a new key: a new key cannot open estates encrypted with the old one. Nothing was written. Restore db.key (32 bytes, owner-only) to <path> from your own copy, or restore the backup to <backup>, then start again.` |
| `installKeyDirectoryInUse(path, entry)` | `install key at <path> was not removed: its directory still holds <entry>. Nothing was changed. Remove the estate's files first, then remove the key.` |
| `installKeyMalformed(path, count)` | `install key at <path> is <count> bytes, expected 32` |
| `installKeyUnavailable(path, detail)` | `install key at <path> is unavailable: <detail>` |

The `installKeyExists` message does not contradict repair: `repairInstallKey` never replaces a valid key, never replaces a key file it cannot read, and replaces only a regular `db.key` of the wrong length, under ruling R-79, ruling R-200 and ruling R-237 (§ 8.6b).

The `detail` of `installKeyUnrecoverable` is `<key file phrase>; <backup
phrase>`. Both come from one phrase table that the two ports hold
identically. `<os>` is the operating system's error text, written
`<strerror> (os error <errno>)` on Darwin in both ports. Two exceptions: an
entry that is not the regular file the open reached gives the fixed text `the
entry changed while it was opened; links are not followed` in both ports, and
Swift falls back to `localizedDescription` for errors that are not POSIX
errors.

| Phrase | Text |
|---|---|
| Key file, absent | `the key file is absent` |
| Key file, wrong length | `the key file is <n> bytes, expected 32` |
| Key file, unreadable | `the key file cannot be read: <os>` |
| Backup, absent | `the backup record is absent` |
| Backup, cannot be inspected | `the backup record cannot be inspected: <os>` |
| Backup, not a regular file | `the backup record is not a regular file` |
| Backup, cannot be read | `the backup record cannot be read: <os>` |
| Backup, too short | `the backup record is <n> bytes, shorter than a key` |
| Backup, another directory's | `the backup record belongs to another directory` |

The `installKeyUnavailable` details that the two ports also share, word for
word:

| Cause | `path` | `detail` |
|---|---|---|
| `HOME` unset or empty | `$HOME/.mootx01-key-backup` | `HOME is not set, so there is no place to keep the install key backup; set HOME to your home directory and start again` |
| `HOME` not an absolute path | `$HOME/.mootx01-key-backup` | `HOME is "<value>", which is not an absolute path, so the install key backup folder would depend on the current directory; set HOME to your home directory and start again` (`<value>` is escaped, below) |
| Backup location is a link or not a directory | the folder | `the key backup location is not a directory (links are not followed); move it aside, or replace it with a folder only you can reach (`chmod 700 <folder>`), and start again` |
| Backup folder reachable by group or other | the folder | `the key backup folder has mode <mmm> and other users can reach it; run `chmod 700 <folder>` and start again` (`<mmm>` is three octal digits) |
| Backup folder cannot be inspected | the folder | `cannot inspect the key backup folder: <os>` |
| Backup folder cannot be made | the folder | `create the parent of the key backup folder: <os>`, `create the key backup folder: <os>` or `chmod 700 the key backup folder: <os>`. A create that finds the folder already there (`EEXIST`) gives `create the key backup folder: <os>` only when the folder is gone again at the re-check: a folder that passes the re-check is used, with no error, and one that fails it gives that check's detail from the rows above (§ 8.6 step 4, § 8.5) |
| Backup folder cannot be made with an owner-only access list (Rust on Windows, directory form) | the folder | `create the key backup folder: owner-only access list: <cause>`, `<cause>` as for the key-file create; a failure of the parent folder's open or of the folder's own create is `create the key backup folder: <os>` |
| Existing backup folder's access list lets other users reach it (Rust on Windows, directory form) | the folder | `the key backup folder's access list lets other users reach it; give it a list that names only you, with inheritance off, and start again` |
| Existing backup folder's access list cannot be read (Rust on Windows, directory form) | the folder | `cannot inspect the key backup folder's access list: <call> failed: <os>` |
| Backup subkey's owner-only access list cannot be built, on a read (load, repair, remove's check) (Rust on Windows, registry form); nothing is created | the record | `the backup record cannot be read: owner-only access list: <call> failed: <os>` (the backup phrase above; inside the `installKeyUnrecoverable` detail when load's key file is unusable too) |
| Backup subkey's owner-only access list cannot be built, on create's check, a backup write or remove's delete (Rust on Windows, registry form); nothing is created or written | the record | `owner-only access list: <call> failed: <os>` |
| Key path, or (create) the backup record, cannot be inspected | the key file or the record | `inspect: <os>` |
| Key directory cannot be made | the key file | `create dir: <os>` |
| Key file cannot be written | the key file | `create: <os>` |
| Key directory cannot hold a hard link (unix `EPERM`, `EXDEV`, `ENOTSUP`, `EOPNOTSUPP`; Rust on Windows, hard link unsupported) (§ 8.2) | the key file | `the key directory cannot hold a hard link, which the atomic key write needs: <os>` |
| Key-file create cannot give the temp an owner-only access list (Rust on Windows) (§ 8.2) | the key file | `create: owner-only access list: <cause>`, where `<cause>` is `the volume keeps no access lists` or `<call> failed: <os>`; a failure of the containing folder's open or of the temp's own create is `create: <os>` |
| Read's key file is absent (§ 8.5, ruling R-266) | the key file | `the key file is absent` |
| Read's key file is a regular file it cannot read (§ 8.5, ruling R-266) | the key file | `the key file cannot be read: <os>` (the key-file phrase above) |
| Repair's backup record is absent or unusable (§ 8.6b) | the record location | `the backup record is absent`, or the unusable record's phrase above |
| Repair's key file is a regular file it cannot read (§ 8.6b, ruling R-237) | the key file | `the key file cannot be read: <os>` (the key-file phrase above) |
| Key path is absent at repair's final `lstat` (§ 8.6b) | the key file | `the key file changed during repair` |
| Repair's temp creation, mode, write, sync, close, final inspection or rename fails (§ 8.6b) | the key file | `repair: <os>` |
| Repair cannot give its temp an owner-only access list (Rust on Windows) (§ 8.6b) | the key file | `repair: owner-only access list: <cause>`, `<cause>` as for the key-file create; a failure of the containing folder's open or of the temp's own create is `repair: <os>` |
| Backup record cannot be written (a failed stage, including its `close(2)`, link or rename) | the record | `write the key backup: <os>`; Rust on Windows, a temp that cannot take the owner-only access list is `write the key backup: owner-only access list: <cause>`; the containing folder's open failing is `write the key backup: <os>` |
| Backup folder can hold neither a hard link nor a no-replace rename (unix: the link fails `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`, then the rename fails `ENOTSUP`, `EOPNOTSUPP`, `EINVAL` or `ENOSYS`) (§ 8.3) | the record | `the key backup folder can hold neither a hard link nor a no-replace rename, which the atomic backup write needs: <os>` (`<os>` is the rename's error text) |
| Backup record appeared during a write | the record | `a backup record appeared while the key was being backed up; it is never overwritten` |
| Key directory cannot be listed (§ 8.6 step 3, § 8.6a) | the key directory | `list the key directory: <os>` |
| Key file cannot be removed (§ 8.6a) | the key file | `remove the key file: <os>` |
| Backup record, or its staging temps, cannot be listed or removed (§ 8.6a) | the record | `remove the key backup: <os>` |
| A name of the form of a staging temp holds anything but a regular file (§ 8.6a, step 3) | that temp's full path | `the key backup staging temp is not a regular file` |
| A staging temp cannot be inspected (§ 8.6a, step 3) | that temp's full path | `inspect the key backup staging temp: <os>` |

The read (§ 8.5, ruling R-266) adds no case and no detail of its own. A
wrong-length regular key file is `installKeyMalformed(path, count)`, with the
message of the table above, and a link, directory or other entry at the key
path is `installKeyPathOccupied(path, kind)`. The `inspect: <os>` row above
covers a failed `lstat` in the read.

The `<value>` of the relative-`HOME` detail is the `HOME` text with each scalar
of the display escape set written as `\u{<hex>}`: a backslash, `u`, `{`, the
scalar's code point in lowercase hexadecimal with no leading zeros, and `}`. The
set is exactly the escape set of § 7.1 (U+0000 to U+001F, U+007F to U+009F,
U+061C, U+200E, U+200F, U+2028, U+2029, U+202A to U+202E, and U+2066 to
U+2069), not a second list, so a bidirectional control or a line separator in
`HOME` cannot reorder the detail or break its line any more than a control
character can. Every other scalar is written as it is, including U+200D (zero
width joiner) and U+2010 (hyphen). The form is not the § 7.1 form: the hex is
lowercase and not padded to four digits, and a backslash in `HOME` is not
doubled. A `HOME` that is not valid UTF-8 is converted lossily first. Examples,
written as Swift string literals, with the text each puts between the quotes of
the detail:

```
"a\u{202E}b"                              -> a\u{202e}b
"x\u{2066}y\u{2069}z\u{200F}\u{061C}"      -> x\u{2066}y\u{2069}z\u{200f}\u{61c}
"p\u{2028}q"                              -> p\u{2028}q
"r\u{200D}s\u{2010}t"                      -> all five scalars as they are, with no escape text
```

The Rust port adds three details that have no Swift twin: a key directory
path that is not valid UTF-8, a relative key directory that cannot be made
absolute, and a failure of the operating system's random source.

No error carries key bytes. `LoadedInstallKey` prints as `key: <32 bytes
redacted>` in both ports (Rust `Debug`; Swift `description`,
`debugDescription` and reflection).

### 8.8 Harness pair

For a benchmark harness that converts a scratch estate, serves it and deletes
it minutes later. A backup record per scratch estate would pile up in the
user's home, so the pair keeps no backup. It holds K-1 and K-2 like the
product custody.

- `loadOrCreateInstallKey` classifies the key path with `lstat`. A link,
  directory or other entry is `installKeyPathOccupied`. A regular file is
  read: a read error is `installKeyUnavailable` (detail `read: <os>`) and a
  wrong length is `installKeyMalformed`. An absent path gets a new key,
  written as § 8.2 writes a key file (a staged `0600` temp, published with no
  replace). No failure falls through to creating a key.
- `writeInstallKey` writes the given key only to an absent path. A key that
  is not 32 bytes is `installKeyMalformed` before the path is looked at. A
  regular file already there is `installKeyExists` and keeps its bytes. A
  link, directory or other entry is `installKeyPathOccupied`. It deletes
  nothing, so a harness that reuses a directory removes its own scratch
  directory first.

The benchmark harness is outside this repository and has not been checked
against this refusal.

A harness server that calls the product custody instead passes a backup
location inside its scratch directory. The default location writes a record
into the user's home.

### 8.9 Fence and test lanes

- **H-1. Swift fence.** Under the compilation condition
  `MOOTX01_HARNESS_KEYFILE`: `InstallKeyBackup`, `InstallKeySource`,
  `LoadedInstallKey`, `InstallKeyRepair`, `loadInstallKey`, `readInstallKey`
  (ruling R-266), `createInstallKey`,
  `repairInstallKey`, `removeInstallKey`, `loadOrCreateInstallKey` and
  `writeInstallKey`. Not fenced:
  `installKeyByteCount`, `installKeyFileName`, `installKeyURL(inDirectory:)`,
  `encryptedEstate(in:)` (§ 8.6 step 3)
  and every error case. The macOS product key does not use this code (K-8).
  No shipping target defines the condition. Ruling R-211 registers this fence
  beside K-8 and H-2.
- **H-2. Rust fence.** Under the feature `harness-keyfile`: only
  `load_or_create_install_key` and `write_install_key`. The product custody
  (`load_install_key`, `create_install_key`, `repair_install_key`,
  `remove_install_key`, `read_install_key` (ruling R-266), `InstallKeyBackup`,
  `InstallKeyRepair`, `InstallKeySource`, `LoadedInstallKey`, `fnv1a64_hex`,
  `install_key_path` and the constants) is not fenced. `encrypted_estate_in`, the scan of § 8.6 step 3, is not fenced either.
  Ruling R-211 registers the Swift fence beside K-8, H-1 and H-2.
- **R-33 and "both ports".** R-33 asks for the removal call in both ports.
  Both have it. The Rust call is unfenced, like the rest of the Rust product
  custody. The Swift call is fenced (H-1) like load, create and repair,
  because the Swift product key is the Keychain's (K-8) and the Swift
  file custody is not a product path. A Swift product caller removes its key
  through PersistenceKit's Keychain disposal, not through this call.
- **Repair and "both ports".** Under ruling R-79 and ruling R-200,
  `repair_install_key` is unfenced and `repairInstallKey` is fenced, exactly
  as load, create and remove already are (H-1, H-2, K-8). Swift's product
  custody is PersistenceKit's `KeychainKeyStore`, whose Keychain has no
  unusable-file state; the fenced Swift file repair has Rust's semantics.
  The twelve repair vectors (§ 10) run in Rust's default and flagged lanes,
  and only in Swift's `MOOTX01_HARNESS_KEYFILE` lane; the repair failure-path
  test follows the same split.
- **Swift test lanes.** The default lane compiles `EstateFileStateTests` and
  `InstallKeyTextTests`: classification, error texts, record naming and the
  known vectors. The published scan's vectors V1 to V12 (§ 8.6 step 3) run in `EncryptedEstateScanTests` in the default lane. The phrase table
  (`InstallKeyPhrase`) is behind the `MOOTX01_HARNESS_KEYFILE` fence and runs
  only in the flagged lane, which selects the key custody suites, one per file in
  `Tests/EstateEncryptionTests/` (`LoadInstallKeyTests.swift` and the others the Swift key custody row of § 10 names).
  The opt-in `HarnessKeyfile` trait defines the condition (§ 10).
- **Rust test lanes.** `install_key_tests` and `encrypted_estate_scan` (`rust/tests/encrypted_estate_scan.rs`, a module of the unit program `rust/tests/main.rs`) run in every build. The `harness`
  module of `install_key_tests` needs the feature `harness-keyfile`. The custody tests that stage, link or rename real files run in the integration group (§ 10).

---

## 9. Port parity

- **P-1.** Same names, types, field sets, failure semantics and order of
  operations in both ports. When one port changes, the other changes in
  the same commit.
- **P-2.** Spelling differences that are language idioms are listed in
  ESTATEENCRYPTION_INTERFACE.md (concordance). Everything else is
  name-for-name.
- **P-3.** Two outputs of one conversion are never byte-equal. SQLCipher
  writes a random salt on page 1 and a random IV per page. Parity is
  therefore checked on content: each port's output opens with the other
  port, and the content digest (§ 10.1) of both outputs equals the source's.
  The digest folds rowids (R-76), so a conversion that renumbers the rowids of a
  rowid table fails this check. Both exports keep the rowids of a rowid table that
  has no INTEGER PRIMARY KEY and no index: the ROWID PASS (§ 5.1 step 8, § 10.1)
  writes each such table back with its source rowids. The residuals that remain
  are in § 12. The digest is not weakened to pass it.
- **P-4. Display escape.** `escapedForDisplay` and `escaped_for_display` are
  one function in two spellings: the same escape set, the same `\u{XXXX}` form,
  the same order (§ 7.1). `quotedForDisplay` and `quoted_for_display` (R-67) are
  one function in two spellings too, built on the escape. The escape vectors and
  the quoting vectors in § 7.1 are asserted in both ports.
- **P-5. Path types.** Swift paths are `String`s and Rust paths are `Path`s, so
  a non-UTF-8 destination exists only in Rust. The Rust export refuses it with
  `sqlite(step: "attach")` before anything is created (§ 5.1). `sql_quoted`
  takes `&str` in Rust and `String` in Swift, so the Rust export converts the
  destination first. Swift has no counterpart refusal. A NUL in the destination
  fails at `attach` with the same detail in both ports: Rust's ATTACH stops at
  the NUL, and Swift refuses the path before opening the source (§ 5.1, § 12,
  ER-1). Both path quoters double every single quote, in Swift by Unicode
  scalar rather than by Character, so a quote followed by a combining mark
  (U+0301) is doubled in both ports and a Prepend character (U+0600) before the
  NUL stays in the detail. The side effects before the error differ, for a NUL only: Rust has
  already opened the source and run the WAL checkpoint (§ 5.1 steps 6 and 8)
  when its ATTACH fails, and a failure there reports `open` or `checkpoint`;
  Swift refuses before opening the source. An empty destination path is refused
  before the source is opened in both ports (§ 5.1 step 3). The trailing NUL
  that Foundation drops from a Swift URL is a difference that remains (§ 12).
- **P-6. Descriptor and link gates.** Both ports apply the same classification
  gates: the `lstat` record and its failure rule (C-4 step 1), the `fstat`
  regular-file gate (C-4 step 5), and the sibling link count on unix (C-3). On
  Windows the OS reports not found for a path under a regular file, so the
  failure rule gives `absent` there. Both open the header with `O_NONBLOCK` and
  `O_NOCTTY` (R-67), and both open the header and key file with `O_CLOEXEC`.
  Swift names the flags (`estateHeaderOpenFlags`, `keyFileOpenFlags`) and tests
  them, the header's `O_NOCTTY` included. Rust names the header flags
  (`ESTATE_HEADER_OPEN_FLAGS`) and tests them; std adds `O_CLOEXEC` to every
  open. Swift `writeBackupRecordFile`'s open of the backup record temp does
  not pass it (§ 12). Windows Rust checks sibling type and length
  only (C-3).
- **P-7. Orphan guard.** `checkPreEncryptionOrphan(at:)` and
  `check_pre_encryption_orphan` run the same steps, the same refusal and the same
  message (§ 4.1). Both build the aside with the public aside builder (§ 4.1, ADR 0102): Swift
  `EstateEncryptionMigrator.preEncryptionAsidePath(for:)` on the path text as given, Rust
  `pre_encryption_aside(path)`. Neither uses `standardizedFileURL`, and
  neither uses the private Rust `sibling` for the guard. Both probe the canonical
  path with a followed `stat` and the aside with `lstat` (Rust `symlink_metadata`),
  and both join a relative path to the current directory before the builder's
  rules. The builder's rules and vectors B1 to B11 and B13 to B15 (§ 4.1) hold in both ports: a trailing `/`, a trailing `/.`
  (T12), a `.` component (T16), a `..` after a symbolic link (T17), a relative
  path (B11, B13 to B15) and the empty path (B10) give the same aside text in both ports. B12
  is Rust only (§ 4.1). The link cases (T6, T15, the non-empty link T20 and the
  symbolic loop T21) resolve the same way in both
  ports. On Windows the OS's not-found answer is used as P-6 says,
  so a path under a regular file goes on to the aside probe. Both ports carry the
  same vector names, T1 to T22, and the same builder vectors, B1 to B11 and B13 to
  B15, with B12 in Rust only (§ 10).
- **P-8. Encrypting path guard.** The directory refusal of § 5 M-4 and the
  `removeDatabase` / `remove_database` rule of § 7 are the same in both ports: the
  case name (`encryptingPathIsDirectory` / `EncryptingPathIsDirectory`), the
  message, the check order (`<estate>.encrypting`, then `<estate>.encrypting-journal`,
  then `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` and
  `<estate>.pre-encryption-shm`), the `lstat` test, and the entries removed. Both
  ports carry the same vector names, T1 to T11 and W1 to W3 (§ 10), the same three
  R-243 no-sibling vectors, and the same Extra symlink case. The swap's pre-cleans
  follow the same removal rule (§ 5.3).
- **P-9. Engine check and fixture gate.** The engine check of § 5.0 has the
  same case names (`sqliteVersionBelowFloor` / `SqliteVersionBelowFloor`,
  `cipherNotLinked` / `CipherNotLinked`), the same two messages, the same order
  (version, then cipher, before the entry point's first step), and the same
  vectors F1 to F9 (§ 10). The two floors are equal, 3053001 in both ports, because
  both link the same engine (§ 5.0); they remain two constants, one named place
  per port. The fixture gate of § 10.2 pins the same values in both
  ports: the wrong-key refusal (G6) and the tamper detail at offset 6144 (G7).
- **P-10. SQLite initialisation.** Both ports record the first
  `sqlite3_initialize()` return code once per process and read it before every
  routed open: Swift `sqliteInitializeResult` (`static let`) through
  `sqliteOpenV2`; Rust `sqlite_initialize_result()` (`OnceLock<i32>`) through
  `sqlite_open_v2` (§ 5.0, § 7). A recorded code other than `SQLITE_OK` refuses
  before any handle or connection is made, as `sqliteInitializeFailed(rc:)` /
  `MigrationError::SqliteInitializeFailed { rc }` (§ 6), and every later routed
  open is refused until the process restarts. The refusal propagates unchanged
  through the linked-engine check, raw open and encrypted-estate manifest scan
  in both ports. The pinned message names the Swift entry point in both ports,
  byte-identical by rule. All Rust connection opens in the zone, including tests
  and `rust/examples/digest.rs` with its modules under `rust/examples/digest/`,
  use `sqlite_open_v2`.

  rusqlite 0.31 runs `sqlite3_config(SQLITE_CONFIG_MULTITHREAD)` and
  `sqlite3_initialize()` in its own initialisation. On SQLite 3.7.0 and later,
  including the linked 3.53.1, `inner_connection.rs:429-461` checks only
  single-thread mode, not the return code of `sqlite3_initialize()`. When no
  initialisation has run, `sqlite3_open_v2` calls `sqlite3_initialize()` itself
  and returns its code, which rusqlite surfaces as an error. A later initialise
  call can mask a failed SQLCipher extra initialisation (K-294), so Rust's entry
  point records the first result independently rather than relying on rusqlite.
  The test seams are Swift `SQLiteInitializeOverride` / `sqliteInitializeOverride`
  (internal, `@TaskLocal`, inherited by child tasks) and Rust
  `SqliteInitializeOverride` / `with_sqlite_initialize_override` (`cfg(test)` in
  unit tests; public API only under the opt-in, dev-only feature `test-init-seam`,
  § 10, S-84). Rust's override is thread-local and is not inherited by spawned
  threads; that is the port difference. Both ports read the production recorded
  result before the override.
  The seven tests T1 to T7 have snake_case Rust twins (§ 10). The remaining
  non-zone routing work in both ports is listed in § 12.
  Both entry points then disable double-quoted string literals for DML and DDL
  on the new connection, after a successful open and before the connection is
  returned (§ 5.0, § 7). Swift makes the two calls through the package-private C
  shim `ee_sqlite_disable_dqs` in `EstateEncryptionSQLiteConfig`, because Swift
  cannot call the variadic `sqlite3_db_config`. Rust calls rusqlite's
  `set_db_config` with `DbConfig::SQLITE_DBCONFIG_DQS_DML` and
  `SQLITE_DBCONFIG_DQS_DDL`, each set to `false`. Each leg reads back the
  effective value and fails closed when a setting is still enabled. The test
  seams are Swift `SQLiteDQSOverride` through `$sqliteDQSOverride`, which
  replaces the configuration call and observes the close, and Rust
  `SQLITE_DQS_CONFIG_OVERRIDE`, a `cfg(test)` thread-local that supplies the
  effective value the readback reads. The DQS vectors are D1 to D7 in Swift
  (`SQLiteDQSTests`). The Rust port twins them with `dqs_` tests in
  `rust/src/sqlite_init_once_tests.rs` (§ 10).
- **P-11. Install key read.** `readInstallKey(inDirectory:)` and
  `read_install_key(directory)` take the key directory and no backup, return
  the same 32 bytes, and classify the key path with the same `lstat` rule and
  the same phrases and cases (§ 8.5, § 8.7). The Swift call is fenced (H-1) and
  the Rust call is not (H-2). PersistenceKit's Swift custody is the Keychain
  and does not call the Swift read; PersistenceKit's Rust re-export is a later
  request, on the R-34 pattern (ruling R-266).

---

## 10. Conformance

| Gate | Where | Covers |
|---|---|---|
| Rust unit tests | `rust/src/tests.rs` and its modules under `rust/src/tests/` | classification, export, verification (including a dropped index), swap and unwind, migrate refusals, trash-seam reporting; daemon stop before export and restart after swap, restart over the original after a post-stop failure, failed restart reported without failing migration, and preservation of four sensitivity-tier bitmap values; the zero-length file classifying `empty` and a link to an empty file classifying `ciphertext` (`detection_names_a_zero_length_file_empty`, R-46); a link to `/dev/null` classifying `ciphertext` (`detection_names_a_link_to_dev_null_ciphertext`, a regression scenario that more than one check guards); a FIFO classifying `ciphertext` and the call returning (`detection_names_a_fifo_ciphertext_and_returns`; it does not check whether the entry was opened, because an `O_NONBLOCK` open closed again leaves nothing to observe, and removing the `lstat` refusal of a non-regular entry fails no test in either port, so that refusal is not test-gated); a link to a FIFO classifying `ciphertext` without blocking (`detection_classifies_a_link_to_a_fifo_without_blocking`, unix, R-55; the gate for `O_NONBLOCK`: dropping the flag makes the open block, and the 5 s watchdog fails the test); an empty file with a second hard link classifying `ciphertext` (`detection_names_an_empty_file_with_a_second_hard_link_ciphertext`, R-55); a link added after `lstat`, refused by the `fstat` record (`empty_file_test_refuses_a_link_added_after_lstat`, unix, R-55); a `-wal` or `-journal` sibling that holds anything, is a directory, or is a link to an empty file, making a zero-length file `ciphertext` (`detection_names_an_empty_file_with_a_live_sibling_ciphertext`, C-3 item 3); table-name quoting (V-4): the quoter, a name with a double quote, a crafted name that would blind the count, a NUL name failing closed, an invalid-UTF-8 name failing closed (with the conversion detail), canonically equivalent names counted separately, an index renamed to its canonically equivalent spelling failing verification, the mismatch description in byte order; display escape (§ 7.1): `escaped_for_display_matches_every_contract_vector`, `count_rows_escapes_a_missing_table_name_once` (the `step` and `detail` carry the name escaped once), `table_counts_description_sorts_raw_names_then_escapes`, `schema_mismatch_escapes_each_missing_object`, the quoting of § 7.1 (R-67): `quoted_for_display_matches_every_contract_vector`, `table_counts_description_quotes_a_name_with_space_and_equals`, `integrity_findings_description_quotes_each_finding_escaped_once`, `assert_integrity_escapes_each_finding_once` (drives `assert_integrity` on a corrupt-index database; the Swift twin is `integrityFindingsAreQuotedAndEscapedOnce`); `sql_quoted_takes_a_str_and_doubles_single_quotes` (including a quote beside U+0301 or U+0600); `export_writes_a_destination_with_a_quote_before_a_combining_mark`; the non-UTF-8 destination refusal, `export_refuses_a_non_utf8_destination_before_creating_anything` (unix; four legs, see below); a NUL in the destination, `export_refuses_a_destination_with_a_nul_and_leaks_no_key` (four paths: plain, a single quote before the NUL, a Prepend character U+0600 before the NUL, and a quote followed by U+0301; each fails at `attach` with the path up to the NUL quoted as the literal spells it, no key text, no file; § 12, ER-1); and the classification tests `classify_a_link_to_a_fifo_holding_the_magic_as_ciphertext` (unix), `classify_an_empty_estate_with_a_hard_linked_wal_as_ciphertext`, `classify_an_empty_estate_with_a_hard_linked_journal_as_ciphertext`, `classify_a_dangling_link_as_ciphertext`, `classify_a_link_to_a_directory_as_ciphertext`, `classify_a_link_to_a_plaintext_database_as_plaintext`, `classify_an_empty_estate_with_a_single_link_journal_as_empty` and `classify_a_real_directory_and_a_missing_path_as_absent`; the header open flags, `header_open_flags_carry_o_noctty` (unix, R-67); the `lstat` failure rule (C-4 step 1): `classify_a_path_behind_an_unsearchable_directory_as_ciphertext` (unix; EACCES from a directory with mode 0o000, skipped when the entry stays visible, as for root) and `classify_a_path_under_a_regular_file_as_ciphertext` (unix; ENOTDIR); the ER-1 message, `exec_reports_sqlites_message_and_never_the_sql`; the headline-count read error deletes the copy (V-3, layer 4: `a_headline_count_read_error_deletes_the_copy`), and `migrate_leaves_no_encrypting_copy_when_the_headline_count_read_fails` leaves no `.encrypting` copy |
| Encrypted-estate scan tests (Swift) | `Tests/EstateEncryptionTests/PublicEncryptedEstateScanTests.swift` | § 8.6 step 3, R-78, R-92: suite `Public encrypted-estate scan (R-78, contract V1 to V12)` (`PublicEncryptedEstateScanTests`, 13 tests and 15 cases, default lane, no flag). V1 to V7 and V9 to V11 check the scan's result against the contract vectors: an empty directory, `db.key` and `notes.txt`, an `estate.json` recording `encrypted` or `plaintext`, a ciphertext, plaintext or zero-length `estate.sqlite`, the lowest blocking name by raw bytes, and a missing path. V8 is parameterized over `estate.sqlite3`, `estate.db` and `estate.sqlite.encrypting`, and runs again with all three together; none of them blocks. V12 (skipped under euid 0) checks that an unlistable directory at mode `0o000` throws `installKeyUnavailable` at the path as given, with the detail prefix `list the key directory: `. The detailed R-78 suites stay in `EncryptedEstateScanTests.swift` and `CreateInstallKeyEncryptedEstateTests.swift` (with its `+NonBlocking` and `+OtherRefusals` extensions), which are flagged. |
| Encrypted-estate scan tests (Rust) | `rust/tests/encrypted_estate_scan.rs` | § 8.6 step 3: 12 tests (`v01_*` to `v12_*`) of the unit program `rust/tests/main.rs` through the crate-root `encrypted_estate_in`, run by `cargo test` with and without `harness-keyfile`. The same vectors as the Swift suite. V12 is `#[cfg(unix)]` and skips under euid 0 (`running_as_root`). |
| Rust key custody tests | `rust/src/install_key_tests.rs` and its modules under `rust/src/install_key_tests/` (unit, 144 `#[test]`) and `rust/tests/integration/install_key_tests.rs` and its modules under `rust/tests/integration/install_key_tests/` (integration group, 10) | § 8: the load table, read (§ 8.5; ten paired vectors V1, V2, V2b and V3 to V9 below, no feature gate), create, repair (§ 8.6b; twelve paired vectors below, no feature gate), record naming and vectors, backup folder checks, link/directory/other at the key path, error texts, the relative-`HOME` detail escape (`a_relative_home_with_control_characters_is_escaped_in_the_detail` for the C0 and C1 controls, and `a_relative_home_with_bidi_controls_is_escaped_in_the_detail` for the bidirectional controls and the line and paragraph separators, with U+200D and U+2010 written as they are); removal (§ 8.6a): `remove_deletes_the_key_then_its_record_and_a_new_key_follows`, `remove_with_nothing_present_succeeds_and_creates_nothing`, `remove_deletes_a_wrong_length_key_file_and_the_record`, `remove_refuses_a_link_at_the_key_path_and_removes_nothing`, `remove_leaves_another_directorys_record`, `remove_refuses_an_unconfirmable_record_and_removes_nothing`, `remove_refuses_a_backup_folder_others_can_reach_and_removes_nothing`; the staging-temp sweep (step 5): `remove_sweeps_this_directorys_staging_temps` (a hard link and a plain file), `remove_sweeps_a_staging_temp_when_no_record_is_left`, `remove_leaves_other_directorys_temps_and_near_misses`, `remove_sweeps_a_valid_temp_and_leaves_an_uppercase_near_miss`, `remove_refuses_an_unlistable_backup_folder_at_the_record_location` (mode 0300, skipped under euid 0), `remove_refuses_an_undeletable_staging_temp_at_the_record_location` (mode 0500, skipped under euid 0), and `remove_refuses_a_staging_temp_that_is_not_a_regular_file` (a directory and then a dangling symbolic link at a temp name: removal is refused at that temp's path with the fixed detail, and the key file, the record and the planted entry all stay); the directory check (R-45): `remove_refuses_while_the_directory_holds_an_estate`, `remove_counts_wal_and_journal_files`, `remove_names_the_lowest_entry_and_counts_dotfiles_and_directories`, a key directory that cannot be listed (`remove_refuses_a_key_directory_it_cannot_list_and_removes_nothing`, mode 0300, skipped under euid 0); the order guards `remove_reports_an_occupied_key_path_before_a_busy_directory` (key path before listing) and `remove_reports_the_key_path_before_an_unstandardizable_directory` (key path before the record name, Rust only: a Swift path is always a string); and the message (`install_key_directory_in_use_text_renders_the_full_message`); the R-78 create refusal (§ 8.6 step 3): an encrypted manifest or a ciphertext `*.sqlite` database (a flat estate with no manifest, and the queue and import-shard stores included) refuses and writes nothing (`create_refuses_when_the_manifest_records_encrypted_and_writes_nothing`, `create_refuses_over_a_ciphertext_estate_database`, `create_refuses_over_a_flat_ciphertext_estate_without_a_manifest`, `create_refuses_over_a_ciphertext_queue_or_import_shard_sqlite_file`); a ciphertext `.sqlite3` or `.db` name (including a `Thumbs.db`), the geometry-normalization sibling, a stale `.sqlite.encrypting` copy, strays, non-store siblings, plaintext, empty and directory-named database candidates, subdirectories and an empty or absent directory do not block (`create_keys_a_directory_whose_sqlite3_and_db_files_hold_ciphertext`, `create_keys_a_directory_whose_geometry_sibling_holds_ciphertext`, `create_keys_a_directory_whose_stale_encrypting_copy_holds_ciphertext`, `create_keys_a_directory_whose_stray_entries_hold_non_sqlite_bytes`, `create_keys_a_directory_whose_non_candidate_names_hold_ciphertext`, `create_keys_a_directory_whose_non_store_siblings_hold_ciphertext`, `create_keys_a_directory_whose_database_candidates_are_plaintext_empty_or_directories`, `create_keys_a_directory_whose_subdirectory_holds_ciphertext_database_candidates`); the existing key and record errors win, an unlistable directory and an unreadable manifest refuse as unavailable, the lowest blocking name is reported by raw bytes (`create_names_the_lowest_blocking_entry_by_name_bytes`, `the_scan_names_the_lowest_sqlite_candidate_and_skips_sqlite3_and_db_files`), the manifest tables (what blocks, what does not, a leading byte-order mark, the size limit), the escaped member name and nesting past 1000 levels refuse as unavailable, `read_no_follow` reads at most its limit, and the empty path scans as `.`; the `harness` module covers the harness pair and needs the feature `harness-keyfile`. The backup record write (§ 8.3) and the relative-HOME refusal (§ 8.7) are covered in `rust/src/install_key_tests/write_backup_record_file.rs` and `rust/src/install_key_tests/platform_default.rs`: the record write leaves only the record in the backup folder, a pre-existing record or dangling link is refused and left as it was, a failed publish leaves nothing under the record name, and a relative HOME is refused with its detail while an absolute one is used. The no-replace rename and its refusal (§ 8.3) have six tests, F1 V1 to V6, unix only, that pass the stage, the link and the rename as seams of `write_backup_record_file`: `rename_publishes_on_unsupported_link` (V1: a link failing with each of `EPERM`, `EXDEV`, `ENOTSUP` and `EOPNOTSUPP` is followed by exactly one production `rename_no_replace` from the staged temp to the record name; the record keeps the staged temp's device and inode, read by `lstat` just before the rename, so the temp itself was moved and not copied or written in place; a sentinel the rename seam plants at the temp's old path after the rename survives the call, so the consumed temp name is never unlinked; the folder holds the record and the sentinel only, and the record has the bytes given, mode `0600`, a regular file with one link), `link_exists_tries_no_rename` (V2: a link failing with `EEXIST` is `Exists`, the rename is never reached, the record name stays absent and no temp is left), `other_link_error_tries_no_rename` (V3: `EACCES` and `EIO` from the link are `Io` with that errno, no rename, the record name absent and no temp), `rename_refuses_existing_record` (V4: with the link failing `EPERM`, the production rename refuses a regular record with other bytes and a dangling link at the name as `Exists`, and leaves both as they were, the link's target not created), `refuses_without_an_atomic_publish` (V5: the link failing `EPERM` and the rename failing `ENOTSUP`, `EOPNOTSUPP`, `EINVAL` or `ENOSYS`, the list deduplicated because `ENOTSUP` and `EOPNOTSUPP` are one value on Linux, is `NoAtomicPublish` with that errno, and through `write_backup_record_with` `InstallKeyUnavailable` at the record path with the pinned phrase over the rename's OS text; no record and no temp) and `rename_io_error_is_failed` (V6: a rename failing with `EIO` is `Io(EIO)`, not a refusal, and through `write_backup_record_with` the detail `write the key backup: <os>`; no record and no temp). `ENOTSUP` and `EOPNOTSUPP` are one value on Linux, so V1 names the four and does not assert four distinct values. Close parity (§ 8.2) has four tests, unix only. Three pass as the stage seam the production `stage_temp_with` with a close step that runs the real `close_observed` and then reports `EIO`, as a close that reported a deferred write error would, so the write, the fsync and the handling of the close's result are production's: `staging_close_error_is_reported` (C1: `Io(EIO)`, neither the link nor the rename is reached, no record and no temp; through `write_backup_record_with`, `InstallKeyUnavailable` at the record path, `write the key backup: <os>`, the link again never reached), `repair_staging_close_error_keeps_key_file` (C2: repair of a 5-byte `db.key` is `InstallKeyUnavailable` at the key path, `repair: <os>`, the publish is never reached, `db.key` keeps its 5 bytes and no `.db.key.repair-*` remains) and `create_staging_close_error_leaves_no_key_and_no_temp` (K3b: the key-file create through `create_key_file_with` is `InstallKeyUnavailable` at the key path, `create: <os>`, the publish is never reached, and the key directory is empty: no `db.key` and no `.db.key.create-*`). `fill_temp_first_error_wins` (C3) pins that the first error wins: a file opened read-only fails the write with `EBADF`, the close step still runs and reports `EIO`, and the result is `EBADF`; the file stays empty. `every_temp_name_taken_is_exists` (A8, every platform) gives `create_backup_temp_with` a suffix source that returns eight zero bytes on every draw, with that one temp name planted: the result is `Exists`, never `Io`, after exactly `BACKUP_TEMP_ATTEMPTS` draws, and the planted entry keeps its bytes as the folder's only entry. `backup_links_unsupported_phrase_is_pinned` (P1) pins the refusal phrase byte for byte. `errno_constants_match_the_platform_headers` (unix only) pins `link_errno`'s `EPERM`, `EXDEV`, `ENOTSUP` and `EOPNOTSUPP` and `rename_errno`'s `EINVAL` and `ENOSYS` to the numbers in the OS headers (macOS and iOS `<sys/errno.h>`; Linux `asm-generic/errno-base.h`, `asm-generic/errno.h` and glibc's `ENOTSUP`), since the integration vectors inject those constants through `test-seams`; Swift has no twin, as it compares the SDK's own errno names. The staged, no-replace key-file create (§ 8.2) has ten tests, K1 to K9 with K6 in two, no feature gate; K3 to K5 and the first K6 test are unix only, and K2 to K5 and the first K6 test pass the fill and publish through the `create_key_file_with` seam: `create_leaves_only_the_key_file_owner_only` (K1: after `create_install_key` the key directory lists exactly `db.key`, mode `0600`, 32 bytes, equal to the returned key), `create_stages_a_private_temp_before_publish` (K2: when publish runs, the temp is in the key directory, named `.db.key.create-` and 16 lowercase hex, mode `0600`, holding the key, with `db.key` absent; afterwards only `db.key` remains), `create_staging_failure_leaves_no_key_and_no_temp` (K3: a fill that writes 5 bytes and fails with `EIO` is `InstallKeyUnavailable` at the key path with detail `create: ...`, and the key directory is empty), `create_publish_failure_leaves_no_key_and_no_temp` (K4: a publish failing with `EIO`, the same error, and the directory is empty), `create_refuses_an_entry_that_appears_before_publish` (K5: a regular file, a dangling symbolic link and a directory planted at `db.key` before the real link are refused as `InstallKeyExists`, `InstallKeyPathOccupied` kind `symbolic link` and kind `directory`, each left as it was, and no create temp remains), `create_refuses_when_the_key_directory_cannot_hold_a_hard_link` (K6: for each of `EPERM`, `EXDEV`, `ENOTSUP` and `EOPNOTSUPP`, in a fresh key directory, a publish failing with that errno is `InstallKeyUnavailable` at the key path with detail `key_links_unsupported` over that errno's OS text, exactly, and the key directory is empty: no `db.key` and no create temp; `ENOTSUP` and `EOPNOTSUPP` are one value on Linux), `key_links_unsupported_phrase_is_pinned` (K6: the phrase over `X` is `the key directory cannot hold a hard link, which the atomic key write needs: X`, byte for byte), `remove_reports_a_stale_create_temp_as_in_use` (K7: a planted `.db.key.create-0123456789abcdef` makes remove `InstallKeyDirectoryInUse` naming it with `db.key`, the record and the temp kept, and remove succeeds once it is deleted by hand), `load_ignores_a_stale_create_temp` (K8: with `db.key` deleted and a stale temp of other bytes planted, load recreates `db.key` from the backup and leaves the temp unchanged) and `repair_recreate_leaves_no_temp` (K9: repair on an absent `db.key` with a matching record is `Recreated`, and the directory lists exactly `db.key`, `0600`, 32 bytes). `staging_close_error_is_reported`, `fill_temp_first_error_wins`, `every_temp_name_taken_is_exists`, `rename_publishes_on_unsupported_link`, `link_exists_tries_no_rename`, `other_link_error_tries_no_rename`, `rename_refuses_existing_record`, `refuses_without_an_atomic_publish`, `rename_io_error_is_failed` and `repair_staging_close_error_keeps_key_file` stage, link or rename real files, so they are in `rust/tests/integration/install_key_tests.rs` and its modules under `rust/tests/integration/install_key_tests/`, a module of the integration program (Rust integration group row), through the `test-seams` seams; the other tests of this row are in `rust/src/install_key_tests.rs` and its modules under `rust/src/install_key_tests/`. | <!-- external -->
| Swift unit tests | `Tests/EstateEncryptionTests/MigrationLifecycleTests.swift`, suite `Migration lifecycle` (`MigrationLifecycleTests`, 8 tests, default lane) | verification rejects a missing-row mismatch and deletes the copy while preserving the original; daemon stops before export and restarts after swap; a failed stop aborts; a post-stop failure restarts over the original; a failed restart is reported and non-fatal; four sensitivity-tier bitmap values survive; a ciphertext source is refused with restart; a read-only directory causes aside-link failure and swap unwind to plaintext (skipped under euid 0) |
| Swift openRaw key refusal tests | `Tests/EstateEncryptionTests/OpenRawKeyHexTests.swift` | § 6 ER-1, § 7: suite `openRaw keyHex refusal` (10 test cases, default lane): a quote injection refused with nothing created, and refused with a plaintext table `t` left in place; 64 non-hex characters refused; lowercase hex of 63 and of 65 characters refused (one parameterized test); an empty key, a fullwidth `Ａ` before 63 `0`, and `e` with a combining acute before 63 `0` refused with nothing created (one parameterized test; the guard checks UTF-8 bytes, not `Character`); a valid lowercase key creates a file that reopens with the same key; an uppercase key opens the file created with the lowercase key |
| Swift raw key literal tests | `Tests/EstateEncryptionTests/RawKeyLiteralTests.swift` | § 6 ER-1, § 7: suite `rawKeyLiteral keyHex refusal and wrapping` (`RawKeyLiteralTests`, 2 tests and 14 cases, default lane). Eleven inputs are refused with the keying error and the fixed detail, and the error text does not contain the refused input (`malformedKeyHexIsRefusedWithTheKeyingErrorAndNotEchoed`, one case each): the empty string; 63 and 65 hex digits; 64 `g`; 63 hex digits then a single quote; 62 hex digits then a single and a double quote; 64 fullwidth zeros (U+FF10); 32 pairs of `0` and U+0301; 64 hex digits with the first replaced by U+0660; 63 hex digits then a space; 63 hex digits then a NUL. Three inputs return `"x'<hex>'"` with the digits unchanged and the case kept (`validKeyHexIsWrappedInQuotedRawKeyLiteralWithCasePreserved`, one case each): 64 lowercase digits, the same in uppercase, and `keyHex` of a 32-byte key |
| Rust export key length tests | `rust/src/export_key_tests.rs` | § 5.1 steps 2 and 3, § 6 ER-1: 7 tests. A key of 31 bytes, 33 bytes and none is refused with the keying error, with nothing created at the destination or its siblings, the directory unchanged, and no key hex in the error (`thirty_one_byte_key_is_refused_with_the_keying_error`, `thirty_three_byte_key_is_refused_with_the_keying_error`, `empty_key_is_refused_with_the_keying_error`); a 32-byte key exports a ciphertext copy (`thirty_two_byte_key_exports_a_ciphertext_copy`); a source that is not plaintext is refused before the key is checked (`non_plaintext_source_is_refused_before_the_key_length_is_checked`); a 31-byte key with an empty destination gets the keying error (`wrong_length_key_is_refused_before_an_empty_destination_is_read`); an empty destination is refused with the `attach` error before the source is opened, and the source's live `-wal` keeps its size (`empty_destination_is_refused_with_the_attach_error_before_the_source_is_opened`) |
| Swift export key length tests | `Tests/EstateEncryptionTests/ExportKeyLengthTests.swift` | § 5.1 steps 2 and 3, § 6 ER-1: suite `Export key length` (`ExportKeyLengthTests`, 6 tests and 14 cases, default lane). A key of 31, 33 or 0 bytes is refused with the keying error, with nothing created and no key byte in the error text (`aKeyOfTheWrongLengthIsRefusedWithTheKeyingError`, `aRefusedExportLeavesNoDestinationOrSiblingBehind`, `theRefusalTextNamesNoKeyByte`, one case per length); a 32-byte key still exports a ciphertext copy (`aThirtyTwoByteKeyStillExportsACiphertextCopy`); a source that is not plaintext is refused before the key is checked (`aSourceThatIsNotPlaintextIsRefusedBeforeTheKeyIsChecked`, one case per source kind); a short key with an empty destination reports the keying error (`aShortKeyWithAnEmptyDestinationReportsTheKeyingError`) |
| Rust export destination tests | `rust/src/export_destination_tests.rs` and its modules under `rust/src/export_destination_tests/` | § 5.1 steps 4, 5 and 7 to 9, § 6 ER-1: 22 tests. A destination equal to the source is refused with the same-file error, and the source keeps its bytes (`destination_equal_to_source_is_refused_and_source_is_untouched`); a symbolic link to the source (`symlink_to_source_is_refused_and_the_link_and_source_survive`) and a hard link to it (`hard_link_to_source_is_refused_and_source_is_untouched`) are refused, and the source survives; an existing plaintext database, an existing ciphertext database, a text file and a directory are each refused with the already-exists error and kept (`existing_plaintext_database_destination_is_refused_and_kept`, `existing_encrypted_database_destination_is_refused_and_kept`, `existing_text_file_destination_is_refused_and_kept`, `existing_directory_destination_is_refused_and_kept`); a dangling symbolic link is refused without being followed, and its target stays absent (`dangling_symlink_destination_is_refused_and_its_target_stays_absent`); a destination the export created is removed when the export fails (`destination_created_by_a_failed_export_is_removed`); a stale `-wal`, `-journal` or `-shm` beside an absent destination is refused with the already-exists error and kept, and no destination is created (`stale_wal_file_beside_an_absent_destination_is_refused`, `stale_journal_file_beside_an_absent_destination_is_refused`, `stale_shm_file_beside_an_absent_destination_is_refused`); a destination naming the source's `-wal`, `-shm` or `-journal` is refused with the same-file error, and no sibling is created (`a_destination_naming_the_sources_wal_is_refused_and_no_sibling_is_created`, `a_destination_naming_the_sources_shm_is_refused_and_no_sibling_is_created`, `a_destination_naming_the_sources_journal_is_refused_and_no_sibling_is_created`); a dot-segment spelling of the source (`a_dot_segment_spelling_of_the_source_is_refused`) and of a sibling of the source (`a_dot_segment_spelling_of_a_sibling_of_the_source_is_refused`) are refused; a destination inside a read-only directory is refused with the could-not-be-created error and nothing is created (`a_destination_in_a_read_only_directory_is_refused_as_not_created`, unix; a root process ignores the mode, so this test assumes an ordinary user); a destination whose parent is a regular file is refused with the could-not-be-checked error (`a_destination_under_a_regular_file_is_refused_as_not_checked`); a wrong-length key with the destination equal to the source reports the keying error (`wrong_length_key_with_destination_equal_to_source_is_a_keying_error`); a non-plaintext source is refused before an existing destination is checked (`non_plaintext_source_with_an_existing_destination_is_source_not_plaintext`); on a case-insensitive volume the case variants `estate.sqlite-WAL`, `-SHM`, `-JOURNAL`, `ESTATE.sqlite-wal`, `ESTATE.SQLITE-shm` and `Estate.sqlite-Journal` of an absent source sibling are refused with the same-file error by the device and inode check after the create (step 7), the source keeps its bytes, and no file is left at the source's `-wal`, `-shm` or `-journal` (`a_case_variant_of_an_absent_source_sibling_is_refused_and_nothing_is_left`; the test probes the temp directory and returns early, saying so on stderr, when the volume is case-sensitive) |
| Swift export destination tests | `Tests/EstateEncryptionTests/ExportDestinationTests.swift` and its `ExportDestinationTests+*.swift` extensions | § 5.1 steps 4, 5 and 7 to 9, § 6 ER-1: suite `Export destination guard` (`ExportDestinationTests`, 22 tests and 36 cases, default lane; the run summary counts each parameterized test once). The same-file refusals and the source kept (`aDestinationThatIsTheSourceIsRefusedAndTheSourceIsKept`, `aSymbolicLinkToTheSourceIsRefusedAndTheLinkAndSourceAreKept`, `aHardLinkToTheSourceIsRefusedAndTheSourceIsKept`); an existing plaintext database, ciphertext estate, text file and directory refused and kept (`anExistingPlaintextDatabaseIsRefusedAndKept`, `anExistingCiphertextEstateIsRefusedAndKept`, `anExistingTextFileIsRefusedAndKept`, `anExistingDirectoryIsRefusedAndKept`); a dangling symbolic link refused and not followed (`aDanglingSymbolicLinkIsRefusedAndNotFollowed`); a failed export removing the destination it created (`aFailedExportRemovesTheDestinationItCreated`); a stale `-wal`, `-journal` or `-shm` beside an absent destination refused and kept, with no destination created (`aStaleWalBesideAnAbsentDestinationIsRefusedAndKept`, `aStaleJournalBesideAnAbsentDestinationIsRefusedAndKept`, `aStaleShmBesideAnAbsentDestinationIsRefusedAndKept`); a destination naming the source's `-wal`, `-shm` or `-journal` refused with the same-file detail and no sibling created (`aDestinationNamingASiblingOfTheSourceIsRefusedAndNoSiblingIsCreated`, 3 cases); the dot-segment spellings of the source (`aDotSegmentSpellingOfTheSourceIsRefusedAndTheSourceIsKept`) and of a sibling of it (`aDotSegmentSpellingOfASiblingOfTheSourceIsRefusedAndNoSiblingIsCreated`) refused; a destination in a read-only directory refused with the could-not-be-created detail and nothing created (`aDestinationInAReadOnlyDirectoryIsRefusedAsNotCreated`, which assumes an ordinary user, because a root process ignores the mode); a destination whose parent is a regular file refused with the could-not-be-checked detail (`aDestinationUnderARegularFileIsRefusedAsNotChecked`); a fresh destination that opens with the same rows (`aFreshDestinationExportsACopyThatOpensWithTheSameRows`); a destination path with a space and a percent escape written at its decoded path (`aDestinationPathWithASpaceAndAPercentEscapeIsWrittenAtItsDecodedPath`, 4 cases, Swift only: the Rust path is a string, not a URL); a wrong-length key with the source as destination reporting the keying error (`aWrongLengthKeyWithTheSourceAsDestinationReportsTheKeyingError`, lengths 31, 33 and 0); a non-plaintext source refused before an existing destination is checked (`aNonPlaintextSourceIsRefusedBeforeAnExistingDestinationIsChecked`, 3 cases); on a case-insensitive volume the six case variants of an absent source sibling (`estate.sqlite-WAL`, `-SHM`, `-JOURNAL`, `ESTATE.sqlite-wal`, `ESTATE.SQLITE-shm`, `Estate.sqlite-Journal`) refused with the same-file detail by the device and inode check after the create (step 7), the source keeping its bytes and no file left at the source's `-wal`, `-shm` or `-journal` (`aCaseVariantOfAnAbsentSourceSiblingIsRefusedAndNothingIsLeft`, 6 cases; each case probes the temp directory and returns early when the volume is case-sensitive). |
| Rust openRaw key length tests | `rust/src/open_raw_key_tests.rs` | § 6 ER-1, § 7: 5 tests: a key of 31 bytes, 33 bytes and none is refused with nothing created; a 32-byte key round-trips; `key_hex` is lowercase; the refusal text carries no key hex |
| Rust raw key literal tests | `rust/src/raw_key_literal_tests.rs` | § 6 ER-1, § 7: 14 tests, each pure (no file, connection or directory). Three accepted inputs return the quoted literal with the digits unchanged: lowercase (`lowercase_64_hex_yields_the_quoted_literal`), uppercase (`uppercase_64_hex_yields_the_literal_with_uppercase_digits`) and `key_hex` of a 32-byte key (`key_hex_of_a_32_byte_key_yields_its_quoted_literal`). Eleven inputs are refused with the keying error, and neither the Display nor the Debug text of the refusal contains the input (`refuses_*`): the empty string; 63 and 65 hex digits; 64 `g`; 63 hex digits then a single quote; 62 hex digits then a single and a double quote; 64 fullwidth zeros; `0` and U+0301 repeated 32 times; 64 hex digits with the first replaced by U+0660; 63 hex digits then a space; 63 hex digits then a NUL |
| Swift cipher status check tests | `Tests/EstateEncryptionTests/CipherStatusCheckTests.swift` and `Tests/EstateEncryptionTests/CipherKeyingFailureTests.swift` | § 5.0, § 5.1 step 8, § 6 ER-1, § 7: suite `Keyed-open cipher check` (`CipherStatusCheckTests`, 10 test functions) and suite `Keying failure detail` (`CipherKeyingFailureTests`, `.serialized`, 2 test functions), 12 test functions in all, in the default and flagged lanes (neither file has an `#if` gate). The status `1` passes. Every other status (nil, `0`, the empty text, ` 1`, `01`, `true`) refuses with `cipherInactive("main")`, and the pinned message is byte-exact; the schema name is escaped (a newline between `ma` and `in` is written `ma\u{000A}in`). A fresh keyed connection passes the live query, and an unkeyed one is refused by it. The seam at `1` decides without running the live query (an unkeyed connection passes, and the live answer is restored after). `openRaw` refuses with no database page written when the seam reports `0`: the main file is absent or zero bytes, and no `-wal` or `-journal` sibling is created. `exportEncryptedCopy` refuses when `encrypted` reports `0`, leaves no destination, `-wal`, `-shm` or `-journal` behind, and the source bytes are unchanged. `openRaw` succeeds when the seam reports `1`. A `PRAGMA key` denied by an authorizer throws `keying` with `rc=23 extended=23`, no key hex and no SQL, and a reopen after the denial succeeds. A `PRAGMA cipher_status` denied by an authorizer, with `key` allowed (V10), throws `sqlite` at step `cipher status` with `rc=23 extended=23` and no key hex. Each test has a Rust twin named the snake_case form of its Swift name (R-14), and the vector id appears in the doc comment on both sides. |
| Rust cipher status check tests | `rust/src/cipher_status_tests.rs` and its modules under `rust/src/cipher_status_tests/` | § 5.0, § 5.1 step 8, § 6 ER-1, § 7: 12 tests, not feature-gated (default lane and harness-keyfile lane). The status `1` passes, and the other statuses refuse with `CipherInactive { schema: "main" }`. The message is exact and escapes the schema (`ma\nin` becomes `ma\u{000A}in`). A keyed connection passes the live query, and an unkeyed one is refused. `open_raw` refuses before any write when the seam reports `0`. `export_encrypted_copy` refuses before `sqlcipher_export` and leaves nothing behind. The seam at `1` lets the keyed open succeed, and the decision runs without the query. A `PRAGMA key` denied by an authorizer ends with `; rc=23 extended=23`, with no key hex and no `PRAGMA`. A `PRAGMA cipher_status` denied by an authorizer, with `key` allowed (V10), ends with `; rc=23 extended=23` and no key hex. Each test is named the snake_case form of its Swift twin (R-14), so no test is one-sided; the escape and seam-decides tests are the twins of `theMessageEscapesTheSchemaName` and `theSeamAtOneDecidesWithoutRunningTheQuery`. |
| Swift SQLite init once tests | `Tests/EstateEncryptionTests/SQLiteInitOnceTests.swift` | § 5.0, § 6, § 7: suite `SQLite init once` (`SQLiteInitOnceTests`, 7 test functions, default and flagged lanes; the file has no `#if` gate). The entry point's refusal and its pass-through, through the internal `sqliteInitializeOverride` seam (`@TaskLocal`), which substitutes a recording initialiser run at most once and replaces the code the entry point refuses on. The recorded `sqliteInitializeResult` is read first under the seam too, so the live initialisation runs before every open, seam or not; the pinned `sqliteInitializeFailed` message, byte-exact; the refusal reaching the caller unchanged from each of the three EstateEncryption opens, `liveCipherVersion`, `manifestRecordsEncrypted` and `openRaw`. The production `sqliteInitializeResult` `static let` cannot be reset in one process, so the seam does not replace it: the live test covers its value alone. Each test has the snake_case Rust twin named in the next row. |
| Rust SQLite init once tests | `rust/src/sqlite_init_once_tests.rs` and its modules under `rust/src/sqlite_init_once_tests/` | § 5.0, § 6, § 7: 14 tests, the T1 to T7 twins below and the seven `dqs_` tests of the Rust DQS row, default and harness-keyfile lanes, no feature gate. The T1 to T7 twins of Swift `SQLiteInitOnceTests` are `t1_refuses_after_a_recorded_failure`, `t2_initialises_before_it_opens`, `t3_message_is_pinned`, `t4_live_sq_lite_opens`, `t5_open_raw_routes_through_the_refusal`, `t6_linked_engine_check_routes_through_the_refusal`, and `t7_manifest_check_routes_through_the_refusal`. The seam `SqliteInitializeOverride` / `with_sqlite_initialize_override` (`cfg(test)` in these unit tests; public under the feature `test-init-seam`, the row after this one) drives the recorded failure and the init-before-open ordering; the pinned message is byte-exact, and refusals propagate unchanged from `open_raw`, `check_linked_engine` and `encrypted_estate_in` through the manifest check. The production `sqlite_initialize_result()` is read before the override and its `OnceLock<i32>` cannot be reset in one process; the live test covers its value. |
| Rust init seam feature tests | `rust/tests/init_seam_feature.rs` (module `init_seam_feature` of `main`), and one doctest on `sqlite_open_v2` | § 5.0, § 6, § 7, § 9 P-10, S-84: the external-crate tests run with the feature `test-init-seam`, which `[package.metadata.moot-test] test-features` enables for `make test-one` and `make zone-test`; `make test-one-no-features` drops it. They cover the typed refusal through `sqlite_open_v2` and `open_raw` (`SqliteInitializeFailed { rc }`, nothing opened), the initialiser running once, restoration of the previous override after return, after nesting and after a panic unwind, and thread scope (a spawned thread does not see the override). The doctest on `sqlite_open_v2` compiles and refuses with the feature and is `compile_fail` without it (`make test-one DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--doc sqlite_open_v2"` and `make test-one-no-features` with the same arguments). The release guard is a compile error by design: a build with the feature and debug assertions off fails with a `compile_error!` naming the feature, shown by `make test-one DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--release --test main init_seam_feature::"`, which is expected to fail at compile. The guard keys on debug assertions, not on a profile named release. |
| Rust public display helper tests | `rust/tests/display_helpers_public.rs` (module `display_helpers_public` of `main`) | § 7.1, § 8.7, ADR 0267: the crate-root exports are reachable from outside the crate: `escaped_for_display_public_path`, `is_escaped_scalar_public_path` and `platform_default_from_home_public_path` (not on Windows). The Swift twins are `isEscapedInDisplayPublicPath` in `DisplayEscapeTests` and the `PlatformDefaultTests` suite, which import the module without `@testable`. |
| Rust integration group (test-seams) | `rust/tests/integration/backup_folder_adopt_tests.rs`, `rust/tests/integration/backup_folder_concurrent_create_tests.rs`, `rust/tests/integration/owner_only_seams_tests.rs`, `rust/tests/integration/create_key_file_seamed_tests.rs`, `rust/tests/integration/install_key_tests.rs` with its modules under `rust/tests/integration/install_key_tests/`, `rust/tests/integration/encrypting_dir_guard_tests.rs` with its modules under `rust/tests/integration/encrypting_dir_guard_tests/`, `rust/tests/integration/pin_owner_only_tests.rs` and `rust/tests/integration/create_new_owner_only_windows_tests.rs`, modules of the integration-group program `rust/tests/integration/main.rs` (`[[test]] name = "integration"`, `test = false`, `required-features = ["test-seams"]`) | § 5 M-4, § 8.2, § 8.3, § 8.6 step 4, § 8.6b: 50 tests, most through the seams the test-only feature `test-seams` makes public at the crate root. `backup_folder_adopt_tests` has 3 (2 unix only), through `ensure_backup_folder_with` with a folder create that answers `AlreadyExists`: a folder only the owner can reach is adopted and keeps its mode, with no chmod; a folder at mode 755, or a file, is refused with the folder check's detail; and an entry gone again returns `create the key backup folder: <os>` with nothing created. `backup_folder_concurrent_create_tests` has 1, on every platform: 32 threads run `create_install_key` at once against one missing backup folder, for eight rounds, and every create succeeds, leaving one folder (mode 0700 on unix) that holds 32 records. `owner_only_seams_tests` has 12 (2 unix only): the owner-only create (a new file, an existing name kept, a link not followed, a failed pin removes the file), the repair pin failure, the backup folder create and access check, the backup record's pin failure and its temp names all taken. `create_key_file_seamed_tests` has 4, on every platform: an opener failure stops before the pin, a pin failure removes the temp without stage or publish, a pin failure keeps an existing key, and the seams run in order and publish. `install_key_tests` has 10 (9 unix only): the ten tests the Rust key custody row names as being in that module. `encrypting_dir_guard_tests` has 19 (4 unix only), through the public API: the Rust guard row's vectors but T4's refusal text. `pin_owner_only_tests` has 1, unix only: `pin_owner_only` sets mode 0600 on a wider file. `create_new_owner_only_windows_tests` has 1, Windows only: `create_new_owner_only` in a missing folder fails with the OS code (2 for a missing containing folder, 3 for a missing folder above it) and creates nothing. `[package.metadata.moot-test] test-features` enables `test-seams` for the crate's own test build; no production dependency enables it. The runner puts the program in the integration group because its source is under `tests/integration/`, so a unit run leaves it out; run it with `make test-one DIR=packages/libs/EstateEncryption/rust GROUP=integration`, Jin's check `estate-encryption-integration` (50 tests on unix, 33 elsewhere). The release guard is a compile error by design: a build with the feature and debug assertions off fails with a `compile_error!` naming the feature, shown by `make test-one DIR=packages/libs/EstateEncryption/rust GROUP=integration CARGO_TEST_ARGS="--release"`, which is expected to fail at compile. The guard keys on debug assertions, not on a profile named release. |
| Swift integration group | `Tests/Integration/EstateEncryptionIntegrationTests/EncryptingDirGuardTests.swift` with its `EncryptingDirGuardTests+*.swift` extensions, and `Tests/Integration/EstateEncryptionIntegrationTests/BackupRecordPublishTests.swift`, `BackupRecordPublishTests+RenamePublish.swift`, `RepairInstallKeyTests.swift`, `BackupFolderConcurrentCreateTests.swift` and `BackupFolderAdoptTests.swift`, target `EstateEncryptionIntegrationTests`, which `Package.swift` declares only when `GROUP=integration` | § 5 M-4, § 8.2, § 8.3, § 8.6 step 4, § 8.6b: `EncryptingDirGuardTests.swift` and its extensions have 19 functions and 39 cases, no flag (the Swift guard row); the five custody files have 14 functions and 27 cases in the suites `BackupRecordPublishTests`, `RepairInstallKeyTests`, `BackupFolderConcurrentCreateTests` and `BackupFolderAdoptTests`, compiled only under `MOOTX01_HARNESS_KEYFILE` (the Swift key custody row). The runner puts the target in the integration group because its path is under `Tests/Integration/`, so a unit run leaves it out. `make test-one DIR=packages/libs/EstateEncryption GROUP=integration` (Jin's check `swift-EstateEncryption-zone`) runs the 19 guard tests; the custody tests need the trait: `make test-one DIR=packages/libs/EstateEncryption GROUP=integration SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]BackupRecordPublishTests/ --filter [./]RepairInstallKeyTests/ --filter [./]BackupFolderConcurrentCreateTests/ --filter [./]BackupFolderAdoptTests/"` (Jin's check `swift-EstateEncryption-harness-zone`, 14 tests). |
| Swift classification tests | `Tests/EstateEncryptionTests/EstateFileStateTests.swift` with `EstateFileStateTests+EmptyFile.swift` and `EstateFileStateTests+LinksAndLstatFailures.swift`, and `Tests/EstateEncryptionTests/SQLiteErrorTextTests.swift` | § 4, C-3, C-4: absent, plaintext and ciphertext are classified; a zero-length file is `empty`, a file of 1 or 15 bytes is `ciphertext`, and a link to an empty file is `ciphertext` (R-46); a link to `/dev/null` (regression scenario) and a FIFO are `ciphertext` (`aFifoIsCiphertextAndDetectionReturns` shows that outcome and that the call returns, not whether the entry was opened; removing the `lstat` refusal fails no test, see the Rust row); a link to a FIFO is `ciphertext` without blocking (`aLinkToAFifoIsClassifiedWithoutBlocking`, R-55; the gate for `O_NONBLOCK`); an empty file with a second hard link is `ciphertext` (`anEmptyFileWithASecondHardLinkIsCiphertext`, R-55); a link added after `lstat`, refused by the `fstat` record (`emptyFileTestRefusesALinkAddedAfterLstat`, R-55); a `-wal` or `-journal` sibling that holds anything, is a directory, or is a link to an empty file makes a zero-length file `ciphertext`; an empty file is refused as a conversion source; the cases `aDanglingLinkIsCiphertext`, `aLinkToADirectoryIsCiphertextAndADirectoryIsAbsent`, `aLinkToAFifoHoldingTheMagicIsCiphertextAndIsNotRead`, `aLinkToAPlaintextDatabaseIsPlaintext`, `anEmptyEstateWithAHardLinkedWalIsCiphertext`, `anEmptyEstateWithAHardLinkedJournalIsCiphertext` and `anEmptyEstateWithASingleLinkJournalIsEmpty`; the header and key-file open flags carry `O_CLOEXEC` (`theHeaderAndKeyFileOpensAreCloseOnExec`); the header open carries `O_NOCTTY` (`theHeaderOpenCarriesNoCtty`, R-67); no flag needed (20 tests in `Estate file state`): two are the `lstat` failure cases, `aFileBehindAnUnsearchableDirectoryIsCiphertextNotAbsent` (EACCES from a directory with mode 0o000; skipped when the entry stays visible, as for root) and `aPathUnderARegularFileIsCiphertextNotAbsent` (ENOTDIR, with an ENOENT control); suite `SQLite error text` (`SQLiteErrorTextTests`, 3 tests: `aSyntaxErrorReportsSQLitesMessageNotTheStatement`, ER-1, `aDestinationWithANulIsRefusedAndLeaksNoKey`, the Swift refusal of a NUL destination for an emptied path, a path that keeps the NUL, a single quote, a Prepend character U+0600 and a quote followed by U+0301 before it, each with Rust's detail, § 5.1, § 12; and `aDestinationWithAQuoteBeforeACombiningMarkExports`, the export to a name holding a quote followed by U+0301) |
| Swift display escape tests | `Tests/EstateEncryptionTests/DisplayEscapeTests.swift` and `Tests/EstateEncryptionTests/EscapedErrorTextTests.swift` | § 7.1: suite `Display escape` (`DisplayEscapeTests`, 17 tests: `isEscapedInDisplayPublicPath` (the set test through the public path, parameterized over the set boundaries and a backslash, ADR 0267), the contract vectors, the quoting vectors (`quotedForDisplayMatchesEveryContractVector`, R-67), the doubled backslash, the set boundaries including U+2028 and U+2029, the form, a decomposed mark copied unchanged, escape text escaped again); suite `Escaped error text` (`EscapedErrorTextTests`, 7 tests: the `sqlite` step and detail escaped once, the table-count sort order, absent names, a name with a space and `=` cannot pose as two entries (`aNameWithSpaceAndEqualsCannotPoseAsTwoEntries`, R-67), both schema-mismatch lists, the integrity findings quoted and escaped once (`integrityFindingsAreQuotedAndEscapedOnce`, R-67)); no flag needed (24 tests) |
| Swift key text tests | `Tests/EstateEncryptionTests/InstallKeyTextTests.swift` | the five case messages, record naming and the known vectors (§ 8.4, § 8.7); no flag needed. The phrase table runs only in the flagged lane |
| Swift table-name quoting tests | `Tests/EstateEncryptionTests/TableNameQuotingTests.swift` | V-4: the quoter, a name with a double quote, a crafted name that would blind the count, a NUL name failing closed, an invalid-UTF-8 name failing closed, canonically equivalent names counted separately, an index renamed to its canonically equivalent spelling failing verification, the mismatch description in byte order; the headline-count read error deletes the copy (V-3, layer 4: `aHeadlineCountReadErrorDeletesTheCopy`), and `migrate` leaves no `.encrypting` copy after it (`migrateLeavesNoEncryptingCopyWhenTheHeadlineCountReadFails`); no flag needed. The NULL branch of the strict text read and the `SQLITE_DONE` check are not tested: SQLite rejects a schema with a NULL name as malformed before any read, and a failure in the middle of a result loop has no constructible fixture |
| Swift key custody tests | the fourteen suite files in `Tests/EstateEncryptionTests/`, `LoadInstallKeyTests.swift`, `ReadInstallKeyTests.swift`, `CreateInstallKeyTests.swift`, `RepairInstallKeyTests.swift`, `RemoveInstallKeyTests.swift`, `AtomicKeyCreateTests.swift`, `BackupRecordPublishTests.swift`, `BackupFolderAfterProductPathTests.swift`, `CreateInstallKeyEncryptedEstateTests.swift`, `EncryptedEstateScanTests.swift`, `PlatformDefaultTests.swift`, `HarnessPairTests.swift`, `InstallKeyParityTests.swift` and `ReadNoFollowTests.swift`, with their `+` extensions (unit, 140 `@Test`), and `Tests/Integration/EstateEncryptionIntegrationTests/BackupRecordPublishTests.swift`, `BackupRecordPublishTests+RenamePublish.swift`, `RepairInstallKeyTests.swift`, `BackupFolderConcurrentCreateTests.swift` and `BackupFolderAdoptTests.swift` (integration group, 14 `@Test`, 27 cases) | § 8 load, read (§ 8.5; suite `readInstallKey (R-266)`, ten paired vectors V1, V2, V2b and V3 to V9 below), create, repair (§ 8.6b; twelve paired vectors below), removal and the harness pair; compiled only under `MOOTX01_HARNESS_KEYFILE`. The suite `removeInstallKey (R-33)` holds 19 tests that mirror nineteen of the twenty Rust removal tests: key then record removed and a new key follows, nothing present, a wrong-length key file, a link at the key path, another directory's record, a record shorter than a key, a backup folder others can reach; the staging-temp sweep (step 5): `sweepsStagingTemps` (a hard link and a plain file), `sweepsTempWithNoRecord`, `sweepLeavesOthers`, `sweepLeavesUppercaseNearMiss`, `unlistableFolderRefused` (mode 0300, skipped under euid 0) and `undeletableTempRefused` (mode 0500, skipped under euid 0); `nonRegularStagingTempRefused` (parameterized over a directory and a dangling symbolic link at a temp name: removal is refused at that temp's path with the fixed detail, and the key file, the record and the planted entry all stay); and for R-45 a directory holding an estate, WAL and journal files, the lowest entry with dotfiles and directories, a key directory that cannot be listed (mode 0300, skipped under euid 0), and the order guard for an occupied key path before a busy directory. The one Rust removal test not mirrored, `remove_reports_the_key_path_before_an_unstandardizable_directory`, needs a non-UTF-8 path, which a Swift URL cannot carry. The suite `InstallKeyBackup.platformDefault (R-12 K-9)` gains `relativeHomeControlCharactersEscaped`, which mirrors `a_relative_home_with_control_characters_is_escaped_in_the_detail`, and `relativeHomeBidiControlsEscaped`, which mirrors `a_relative_home_with_bidi_controls_is_escaped_in_the_detail`. The suites `createInstallKey refuses over an encrypted estate (R-78)` and `encryptedEstate: the R-78 directory scan` mirror the Rust R-78 tests, with the divergent-manifest, byte-order-mark and shape cases parameterized, and `readNoFollow` gains the limit test. The R-78 create suite also holds the queue and import-shard refusal (`queueAndImportShardStoresRefuse`) and four link cases (`danglingLinkNamedSqliteRefuses`, `linkToDirectoryNamedSqliteRefuses`, `linkToEmptyFileNamedSqliteRefuses`, `linkToPlaintextDatabaseDoesNotBlock`). Their Rust twins are `create_refuses_over_a_ciphertext_queue_or_import_shard_sqlite_file`, `create_refuses_over_a_dangling_directory_or_empty_link_named_sqlite` and `create_keys_a_directory_whose_link_named_sqlite_points_at_plaintext`. Counts after 1.2.0: the default lane gains the 13 functions of `PublicEncryptedEstateScanTests`, and the Rust crate gains the 12 `encrypted_estate_scan` tests of the unit program (11 off unix, where V12 is compiled out). The run sets the new totals. Totals at 1.1.0: Swift default lane 113 and flagged lane 200, each parameterized test counted once; Rust 266 default (191 library tests, 13 `convert_cli` tests and 62 `digest` example tests), 271 with harness-keyfile (196, 13 and 62) (the escape, classification, swap outcome, key refusal and raw key literal suites above are included). The backup record write (§ 8.3) and the relative-HOME refusal (§ 8.7) are covered in `BackupRecordPublishTests.swift` and `PlatformDefaultTests.swift`: the record write leaves only the record in the backup folder, a pre-existing record or dangling link is refused and left as it was, a failed publish leaves nothing under the record name, and a relative HOME is refused with its detail while an absolute one is used. The no-replace rename, its refusal and the backup staging's close (§ 8.3, § 8.2) are covered in the suite `BackupRecordPublishTests`, `writeBackupRecordFile: temp, then link or no-replace rename (A8, C1, C3, F1 V1-V6)` in the integration files (`BackupRecordPublishTests.swift` and `BackupRecordPublishTests+RenamePublish.swift`) and `(A1-A5, P1)` in the unit file (`Tests/EstateEncryptionTests/BackupRecordPublishTests.swift`), where the fill, the link, the rename and the temp suffix are passed in: `everyTempNameTakenIsExists` (A8: a `tempSuffix` that returns sixteen zeros on every draw, with that one temp name planted, makes all eight `O_EXCL` opens fail with `EEXIST`; the outcome is `exists`, never `failed(EEXIST)`, after exactly eight draws, the link is never tried and the planted entry keeps its bytes as the folder's only entry; through `writeBackupRecord` with the same suffix source, `installKeyExists` naming the record, again after eight draws, with the folder unchanged), `stagingCloseErrorIsReported` (C1: the production `fillTemp` whose close step closes the descriptor and then reports `EIO`, as a failed close would, is `failed(EIO)`, the link is never tried, no record and no temp; through `writeBackupRecord`, `installKeyUnavailable` at the record path, `write the key backup: <os>`), `fillTempFirstErrorWins` (C3: a descriptor opened read-only fails the write with `EBADF`, the close step still runs and reports `EIO`, and `fillTemp` returns `EBADF`), `renamePublishesOnUnsupportedLink` (V1, parameterized over `EPERM`, `EXDEV`, `ENOTSUP` and `EOPNOTSUPP`: exactly one production `renamex_np(RENAME_EXCL)` of the temp the link was given to the record name; the record has the device and inode the recorder read from the staged temp by `lstat` just before the rename, so the temp itself was moved and not copied or written in place; a sentinel the recorder plants at the temp's old path after the rename survives the call, so the consumed temp name is never unlinked; the folder holds the record and the sentinel only, and the record has the bytes given, mode `0600`, a regular file with one link), `linkExistsTriesNoRename` (V2: a link failing with `EEXIST` is `exists`, no rename, the record name absent and no temp), `otherLinkErrorTriesNoRename` (V3, parameterized over `EACCES` and `EIO`: `failed` with that errno, no rename, the record name absent and no temp), `renameRefusesExistingRecord` (V4, parameterized over a regular record and a dangling link at the name: with the link failing `EPERM`, the production rename refuses as `exists` and the entry is left as it was, the link's target not created), `refusesWithoutAnAtomicPublish` (V5, parameterized over `ENOTSUP`, `EOPNOTSUPP`, `EINVAL` and `ENOSYS` from the rename, `ENOTSUP` (45) and `EOPNOTSUPP` (102) being distinct on Darwin: `noAtomicPublish` with that errno, and through `writeBackupRecord` `installKeyUnavailable` at the record path with the pinned phrase over the rename's OS text; no record and no temp), `renameIOErrorIsFailed` (V6: a rename failing with `EIO` is `failed(EIO)`, not a refusal, and through `writeBackupRecord` the detail `write the key backup: <os>`) and, in the unit file, `backupLinksUnsupportedPhraseIsPinned` (P1: the refusal phrase byte for byte). The integration target's suite `repairInstallKey` (`Tests/Integration/EstateEncryptionIntegrationTests/RepairInstallKeyTests.swift`) holds `repairStagingCloseErrorKeepsKeyFile` (C2: the production `fillTemp` whose close step closes the descriptor and then reports `EIO` is `installKeyUnavailable` at the key path, `repair: <os>`; the publish never runs, `db.key` keeps its 5 bytes and no `.db.key.repair-*` remains). Their Rust twins are the A8, F1 V1 to V6, C1, C2, C3 and P1 tests of the row above. The staged, no-replace key-file create (§ 8.2) is covered in the suite `Atomic key create (K1-K9)`, where K2 to K5 and the first K6 test pass the fill or the publish to `createKeyFile(_:inDirectory:fill:publish:)`: `createLeavesOnlyTheKeyFileOwnerOnly`, `createStagesAPrivateTempBeforePublish`, `createStagingFailureLeavesNoKeyAndNoTemp`, `createPublishFailureLeavesNoKeyAndNoTemp`, `createRefusesAnEntryThatAppearsBeforePublish` (parameterized over a regular file, a dangling symbolic link and a directory), `createRefusesWhenTheKeyDirectoryCannotHoldAHardLink` (parameterized over `EPERM`, `EXDEV`, `ENOTSUP` and `EOPNOTSUPP`: `installKeyUnavailable` at the key path with detail `InstallKeyPhrase.keyLinksUnsupported(osErrorText(code:))`, exactly, and no `db.key` and no temp), `keyLinksUnsupportedPhraseIsPinned`, `removeReportsAStaleCreateTempAsInUse`, `loadIgnoresAStaleCreateTemp` and `repairRecreateLeavesNoTemp`. Their Rust twins are the ten K1 to K9 tests of the row above, with the same vectors. The same suite holds the key create's close parity test, `createStagingCloseErrorLeavesNoKeyAndNoTemp` ("C1 create": the production `fillTemp` whose close step closes the descriptor and then reports `EIO`, passed to `createKeyFile(_:inDirectory:fill:publish:)`, is `installKeyUnavailable` at the key path, `create: <os>`; the publish never runs, and neither `db.key` nor a `.db.key.create-*` temp remains), whose Rust twin is K3b. The backup folder adopt (§ 8.6 step 4) is covered in the suite `BackupFolderAdoptTests` (integration, four cases), which passes `ensureBackupFolder(_:makeDirectory:)` a folder create that answers `EEXIST`: a folder only the owner can reach is adopted and keeps its mode, with no `chmod`; a folder at mode 755, or a file, is refused with the folder check's detail; and an entry gone again throws `create the key backup folder: <os>` with nothing created. The suite `BackupFolderConcurrentCreateTests` (integration, five cases) runs 32 `createInstallKey` calls at once against one missing backup folder, and every call succeeds, leaving one folder at mode `0700` that holds 32 records. Their Rust twins are the four tests of `backup_folder_adopt_tests` and `backup_folder_concurrent_create_tests` in the Rust integration group row. |
| Swap outcome tests (both ports) | `rust/src/tests/swap_outcomes.rs`, `rust/src/tests/migrate_outcomes.rs`, `rust/src/tests/swap_seam_answers.rs` and `rust/src/tests/export_verify_swap.rs` (modules of `rust/src/tests.rs`), and `Tests/EstateEncryptionTests/SwapOutcomeTests.swift` with `SwapOutcomeTests+UnmovedAnswers.swift` | § 5.3, S-2a, S-3, the reporting form. Vectors T1 to T4 call the reporting form on plain files, in both ports. T1: a retaining seam with `-wal` and `-shm` present; the original is untrashed at the aside path, both siblings are untrashed at their sidelined paths, and the files still exist. T2: a seam that throws on the aside original and moves every other path into a graveyard; the original is untrashed, both siblings are trashed into the graveyard, and the sidelined paths no longer exist. T3: a seam that moves the aside original into a graveyard and throws on the siblings; the original is trashed, both siblings are untrashed at their sidelined paths, and the files still exist. T4: a moving seam with no siblings; `siblings` is empty and the original is trashed. T5: `migrate` on a plaintext estate with a retaining seam, in both ports; `trashedOriginalURL` is nil, `untrashedOriginalPath` is the aside path, and `siblings` is empty, because the export checkpoints the WAL (§ 5.1) and no sibling is set aside. T7, both ports: a retaining seam is given `<estate>.pre-encryption` with `-wal` and `-shm` present. It returns a spelling of the same path that differs from its input under the port's own comparison (the test asserts that first), and it moves nothing. The original is untrashed at the aside path, and `trashedOriginalURL` is nil. Each sibling is untrashed at its sidelined path, so `siblings` is `-wal` then `-shm`, each with `trashedURL` nil. All three files still exist. T8, both ports (Rust `#[cfg(unix)]`): `<original>-wal` is a symbolic link to itself, so `stat` fails with a loop and `lstat` succeeds. There is no `-shm`, and the seam retains. The link is moved as a sibling, so `siblings` is `-wal` untrashed at its sidelined path. `lstat` of the original `-wal` path fails with not found. The original is untrashed at the aside path. T9, both ports (Rust `#[cfg(unix)]`): the estate sits in a folder reached through a symbolic link, with `-wal` and `-shm` present, and the seam answers with the canonical path of each item (Rust `std::fs::canonicalize`, Swift `realpath(3)`) and moves nothing. The canonical path differs from the input under the port's own comparison (the test asserts that first). The original is untrashed at the aside path, each sibling is untrashed at its sidelined path, `trashedOriginalURL` and every `trashedURL` are nil, and all three files still exist. T7 and T9 fail when step 4 rule 3 (the `lstat` after an `Ok` answer) is disabled. T10, both ports (Rust `#[cfg(unix)]`; skipped under euid 0): no siblings; the seam sets the folder holding the estate to mode 000, so the `lstat` of the input path fails with a permission error, not with not found, and answers with another path while moving nothing. The original is untrashed at the aside path and `trashedOriginalURL` is nil. T10 fails when that `lstat` arm reports trashed. T8 fails when step 1 checks presence with `Path::exists` / `fileExists`. T6 is removed. The Rust tests `swap_places_ciphertext_at_canonical_path_and_retains_plaintext_aside` and `failed_swap_unwinds_to_the_plaintext_original` call the reporting form. Test functions are named for their behaviour. |
| Swap seam tests (Rust) | `rust/src/swap_seam_tests.rs` | § 5.3 step 3 and S-1: five failure-injection vectors through `swap_files_in_place_with`, run by `cargo test` in every build, with no feature and no SQLite. The vectors are the step-3 rename failure (the original is byte-identical at the canonical path, both siblings are back, and the detail is the cause alone); the canonical path holds the original's bytes when the step-3 rename runs; a failed sibling move-back (the kept list names the aside link first, then the sidelined sibling, and both are named); a failed copy removal (the copy is named in the failures, and the kept list names the aside link); and a failed aside-link removal (the kept list names the aside link, which still holds the original, and the `-wal` and `-shm` are back at their names). No test runs on Windows here (`make check-windows` type-checks only), so the Windows rename rests on std's documented replace behaviour. The Swift twins are in the next row. |
| Swap seam tests (Swift) | `Tests/EstateEncryptionTests/SwapSeamTests.swift` with `SwapSeamTests+CanonicalWatch.swift` | § 5.3 step 3 and S-1: the five Swift twins of the Rust swap seam tests in the row above, through `swapIntoPlace(original:encryptedCopy:ops:)` with the internal `SwapOps` seam, in the default lane: `step3RenameFailureLeavesTheOriginalByteIdenticalAtTheCanonicalPath`, `canonicalPathHoldsTheOriginalWhenTheStep3RenameRuns`, `failedSiblingMoveBackKeepsTheAsideAndTheSidelinedSiblingAndNamesThem`, `failedCopyRemovalIsReportedAndKeepsTheAside` and `failedAsideRemovalIsReportedAndKeepsTheAside`, each paired with the Rust test of the same name in snake_case. |
| Digest tests | `rust/examples/digest.rs` (`mod tests`, in `rust/examples/digest/tests.rs` and its modules under `rust/examples/digest/tests/`; run by `cargo test`, because `rust/Cargo.toml` declares `[[example]] name = "digest"` with `test = true`; the key-hex parse tests are in `rust/examples/common/key_hex.rs`, which `digest` includes) | § 10.1: the vectors of `encode_value` (INTEGER 1 and -1, REAL 1.0 and -0.0, TEXT `1`, BLOB `x'31'`, NULL); five one-value databases whose table digests are pairwise distinct and equal literal hex; REAL 1.0 against INTEGER 1, and TEXT `1` against BLOB `x'31'`; a two-table database with literal SCHEMA, per-table, SEQUENCE and TOTAL digests; an AUTOINCREMENT database with literal table, SCHEMA, SEQUENCE and TOTAL digests; a WITHOUT ROWID table read in key order; a WITHOUT ROWID table whose primary key collates BINARY on a NOCASE column, equal with and without an index; a descending primary key; sensitivity pairs for a changed rowid, a changed CREATE sql, a changed `sqlite_sequence` and an added index; the shadowed rowid aliases (`_rowid_`, the ASCII case of the column names, and the error when `rowid`, `_rowid_` and `oid` are all columns); reserved names (`sqlite1` and `SQLiteCache` are listed, `sqlite_sequence` and `sqlite_stat1` are not); the known internal objects against writable_schema files and rows that carry other reserved-name objects (an error naming the object, escaped), including `sqlite_stat4(payload)`, `sqlite_stat1` and `sqlite_sequence` with an extra column, the legacy `sqlite_stat2` and `sqlite_stat3`, and a canonical table with a foreign `tbl_name`, and the real AUTOINCREMENT and ANALYZE objects with their `sql` read back (ANALYZE creates `sqlite_stat1` and no `sqlite_stat4`), and a canonical `sqlite_stat4` built through writable_schema, which is skipped whatever its rows hold; reads pinned to `main` against `temp` tables of the same name, the primary-key index included; a table row typed `TABLE` or `Table`, a type stored as a BLOB and a `sqlite_sequence` name stored as a BLOB, each under writable_schema, failing the digest; non-UTF-8 index, reserved and table names; the key-hex parse, tested in `rust/examples/common/key_hex.rs` (exactly 64 hex digits in either case; the empty, odd, other even, non-hex and non-ASCII values rejected without a panic) |
| Export rowid tests (Swift) | `Tests/EstateEncryptionTests/ExportRowidTests.swift` and its `ExportRowidTests+*.swift` extensions | § 5.1 step 8, § 10.1: suite `Export keeps rowids (R-76)`, 23 tests. The R-76 set is `v01_*` to `v10_*`, with two `v06`: `v06_triggerLogRowsEqualTheSource` is the trigger tripwire (§ 10.1), and `v06_keylessTableWithTriggersKeepsItsRowids` is the trigger table. The eleven added by A1 to A3 and the pins of § 10.1 are `v06b_triggerTripwireFailsWhenTheCopySchemaIsAlreadyLoaded` (the broken-precondition tripwire), `v11_forgedIntegerAffinityOverTextRowsFailsTheExport`, `v11b_indexedForgedTableExportsItsRawRows` (the indexed control; Rust `export_rowid_af2_*`), `v11q_quotedForgedNameFailsWithTheDisplayQuotedName`, `v12_forgedNotNullIgnoreFailsTheExport`, `v13_forgedNotNullReplaceFailsTheExport`, `v14_checkViolatingRowsCopyWithTheirValuesAndRowids`, `v15_analyzedStatTableIsNeverRewritten`, `v15b_upperCaseSqlitePrefixIsRefusedForAUserTable`, `v15c_writableSchemaSqlitePrefixReachesTheExclusion`, and `v16_autoincrementCopyKeepsItsIdsAndHighWaterMark` (Rust `export_rowid_d_*`), and `v17_writableSchemaUpperCaseTableTypeFailsAndLeavesNoCopy` (the C pin of § 12: a forged `type='TABLE'` fails at step `rowid` and leaves no copy; Rust `export_rowid_v17_*`). Each exports a source with rowid gaps and compares the copy's rowids and values with the source's. |
| Export rowid tests (Rust) | `rust/src/export_rowid_tests.rs` and its modules under `rust/src/export_rowid_tests/` | § 5.1 step 8, § 10.1: 23 tests. The R-76 set is `export_rowid_v01_*` to `export_rowid_v10_*`, with two `v06`; `export_rowid_v06_trigger_log_is_copied_exactly` is the trigger tripwire (§ 10.1), and `export_rowid_v06_tripwire_reports_a_difference_when_the_copy_triggers_fire` is its broken-precondition twin (Swift `v06b`). The eleven added by A1 to A3 and the pins of § 10.1 are `export_rowid_v11_affinity_forgery_is_refused_not_rewritten`, `export_rowid_v11q_affinity_forgery_on_a_quoted_name_is_refused`, `export_rowid_v12_not_null_ignore_forgery_is_refused_not_dropped`, `export_rowid_v13_not_null_replace_forgery_is_refused_not_replaced`, `export_rowid_v14_check_violation_in_the_source_is_copied_as_it_stands`, `export_rowid_v15_statistics_table_gap_is_renumbered_by_the_engine_not_rewritten`, `export_rowid_v15_sqlite_prefix_is_refused_for_user_tables` (Swift `v15b`), `export_rowid_v15c_writable_schema_sqlite_prefix_reaches_the_exclusion`, `export_rowid_af2_indexed_forgery_is_copied_as_it_stands` (Swift `v11b`), and `export_rowid_d_autoincrement_ids_and_sequence_are_kept` (Swift `v16`), and `export_rowid_v17_writable_schema_upper_case_table_type_fails_and_leaves_no_copy` (the C pin of § 12; Swift `v17`). |
| Export rowid digest test | `rust/examples/digest/tests/export_rowid_tests.rs` (`export_rowid_source_digest_equals_copy_digest`, in the `mod tests` of `rust/examples/digest.rs`) | § 10.1: the source of an export with rowid gaps and its copy have equal digests, over a source with keyless, indexed, WITHOUT ROWID, quoted-name and trigger tables among others (`r`, `ipk`, `idx`, `wr`, `"ds_""x y"`, `trg`). |
| Convert CLI tests | `rust/tests/convert_cli.rs` and its modules under `rust/tests/convert_cli/` (a module of the unit program `rust/tests/main.rs`; run by `cargo test` with and without `harness-keyfile`, 15 tests in both lanes); `Tests/EstateEncryptionTests/ConvertCLITests.swift` and its `ConvertCLITests+*.swift` extensions (suite `Convert CLI`, 22 tests, default lane, no flag) | the built `convert` binary run as a child process. The pin test `a_missing_binary_message_names_the_make_target` requires the missing-binary message to name `make test-convert-cli`. Six refusal tests (the empty key, odd lengths, even lengths of the wrong size, a 64-character key with a non-hex final character, 64 bytes of multi-byte text, a key argument that is not UTF-8) require exit 2, exactly the fixed stderr line, no `panicked` in stderr, empty stdout, and no destination created. Five export refusal tests require exit 1 (the export's failure, not the key refusal's exit 2), empty stdout, no key hex on stderr, and the fixed stderr line: `a_destination_that_is_the_source_exits_1_and_leaves_the_source_plaintext` (the same-file refusal; the source keeps its bytes and still classifies as plaintext) and `an_existing_text_file_destination_exits_1_and_is_left_intact` (the already-exists refusal; the text file is left byte-identical). `a_wal_destination_naming_the_source_exits_1_and_leaves_the_source_plaintext` (the destination is `<source>-wal`; the same-file refusal, and the source keeps its bytes); `a_relative_spelling_of_the_source_exits_1_and_leaves_the_source_plaintext` (source and destination both spelled `./<name>` from the scratch directory; the same-file refusal). `a_case_variant_of_an_absent_source_sibling_exits_1_and_leaves_no_file` (the destination is a case variant of the source's absent `-wal` and then of its absent `-shm`; the same-file refusal, the source keeps its bytes, and no file is left; on a case-sensitive volume the test returns early and reports a `SKIPPED` line on stderr). A failed count after a successful export exits 1 with the error's text on stderr, the destination the export created is removed, and the source keeps its bytes (`a_failed_count_after_export_exits_1_and_removes_the_destination`; Swift `aFailedCountAfterExportExits1AndRemovesTheDestination`). Two success tests (a valid key, and upper and mixed case hex) require exit 0, a ciphertext destination, and the destination's counts printed. The Swift suite runs the `EstateEncryptionConvert` executable the same way: it finds the binary beside the `.xctest` bundle that runs the tests, and a missing binary fails with a message naming `make build-one DIR=packages/libs/EstateEncryption` (it never skips). It mirrors the Rust refusal and success vectors and their assertions, and adds the `--verify` mode: usage for an argument count other than three (exit 2, the usage line); verify ok (the counts, exit 0); a wrong key and a plaintext file (exit 1); a missing path (exit 1, the fixed line, no file created); a malformed key (exit 2, the fixed line); and the key never on stdout or stderr in any mode. |
| Pre-encryption orphan tests (Swift) | `Tests/EstateEncryptionTests/PreEncryptionOrphanTests.swift` and its `PreEncryptionOrphanTests+*.swift` extensions | § 4.1, R-93: suite `Pre-encryption orphan guard (R-93, contract T1 to T22, B1 to B11 and B13 to B15)`, default lane, no flag. The contract vectors are T1 to T22. T1: an aside alone refuses, names the aside, and the listing is unchanged. T2: an aside beside a canonical file passes. T3: neither file passes, and the listing is empty. T4: the aside's `-wal` and `-shm` siblings alone pass. T5: a dangling symbolic link at the aside refuses. T6: a dangling symbolic link at the canonical path, with the aside present, refuses with the R-93 error. T7: a directory at the canonical path passes. T8: a canonical `stat` failure other than not found passes, and the classifier reports `ciphertext`. T9: an aside `lstat` failure refuses, and the listing is unchanged. T10: the message is pinned in full in both ports and holds no key material. T11: refusals compare by recovery path. T12: a canonical path given with a trailing `/.` or `/` refuses, naming the aside, and the listing is unchanged. T13: a zero-length canonical file with the aside present refuses, names the aside, and the listing is unchanged. T14: a zero-length canonical file with no aside passes. T15: a symbolic link to a zero-length file, with the aside present, refuses with the R-93 error. T16: a canonical path with a `.` component refuses, naming the aside without the dot. T17: a canonical path through a symbolic directory component, with `..` kept, refuses, naming the aside as written. T18: the empty path passes. T19: a canonical path ending in `..` passes. T20: a symbolic link to a non-empty regular file, with the aside present, passes. T21: a symbolic loop at the canonical path, with the aside present, passes. T22: a relative canonical path refuses with an absolute aside, the current directory joined. B1 to B11 and B13 to B15: the aside builder (§ 4.1); B12 is Rust only. `PreEncryptionAsidePublicNameTests.swift` calls the builder through its public name with B1, B2, B5, B7 and B9 (ADR 0102), and `preEncryptionAsideFiles(for:)` with B1 and B5 (the aside, `-wal` and `-shm`, byte-exact) and B7, B9 and B10 (none) (ADR 0116). The file has no platform condition, so T5, T6 and T9 run on every platform. |
| Pre-encryption orphan tests (Rust) | `rust/src/pre_encryption_orphan_tests.rs` and its modules under `rust/src/pre_encryption_orphan_tests/` | § 4.1, R-93: vectors T1 to T22 through `check_pre_encryption_orphan`, and B1 to B15 (B12 Rust only) through `pre_encryption_aside`, run by `cargo test` in every build, with no feature. `rust/tests/pre_encryption_aside_public.rs` (in the `tests/main.rs` target) calls the builder through the crate's public name with B1, B2, B5, B7 and B9 (ADR 0102), and `pre_encryption_aside_files` with B1 and B5 (the three paths compared as `OsString`) and B7, B9 and B10 (none) (ADR 0116); both are `#[cfg(unix)]`. T6 and T13 to T22 are as the Swift row describes. T5, T6, T9, T15, T17, T20, T21 and B12 are `#[cfg(unix)]`. T12 covers a trailing `/.` and a trailing `/`. On Windows a path under a regular file fails with `ERROR_PATH_NOT_FOUND`, which Rust maps to `NotFound`, so T8's canonical probe takes the aside path and reaches `Ok` there; T8 then does not exercise the non-NotFound arm on Windows. This revision does not run the tests on Windows (`make check-windows` type-checks only). |
| Encrypting path directory guard tests (Swift) | `Tests/Integration/EstateEncryptionIntegrationTests/EncryptingDirGuardTests.swift` and its `EncryptingDirGuardTests+*.swift` extensions (integration group) and `Tests/EstateEncryptionTests/EncryptingDirGuardTests.swift` (unit, T4's text) | § 5 M-4, § 7: suite `Encrypting path directory guard (contract T1 to T11, W1 to W3)` in the integration files, no flag, 19 functions and 39 cases; the unit file's suite `Encrypting path directory guard (contract T4, the refusal text)` holds `t04RefusalMessageIsPinnedVerbatim`, default lane. T1: a directory at `<estate>.encrypting` refuses and is left in place, and a regular file holding known bytes at `<estate>.encrypting-wal` survives the refusal. T2: a directory at `<estate>.encrypting-journal` refuses and is left in place, and a regular file holding known bytes at `<estate>.encrypting` survives the refusal. T3: directories at both names refuse, naming `<estate>.encrypting`. T4: the refusal message is pinned verbatim (unit), and `migrate` returns it for a directory at `<estate>.encrypting` (`t04MigrateReturnsThePinnedRefusal`). T5a: `removeDatabase` leaves a directory at the path and its contents in place. T5b (parameterized over `-journal`, `-wal` and `-shm`): `removeDatabase` removes the regular file and keeps a directory at a sibling name. T6: `removeDatabase` unlinks a symbolic link to a directory without following it. T7: a regular stale copy at `<estate>.encrypting` is cleared and the migration succeeds. T8 (parameterized over `-wal` and `-shm`): a directory at `<estate>.encrypting-wal` or `-shm` refuses the export as already existing, and the directory is kept. Extra: a symbolic link to a directory at `<estate>.encrypting` is unlinked, not refused. T9 (three cases, one per swap name): a directory at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` refuses `migrate` with the M-4 message and nothing changes; the directory and its contents are intact. T10 (four cases): with directories at several of the five names, `migrate` names the first in check order. All five name `<estate>.encrypting`; `<estate>.encrypting-journal` with `<estate>.pre-encryption` names `<estate>.encrypting-journal`; `<estate>.pre-encryption` with `-shm` names `<estate>.pre-encryption`; `<estate>.pre-encryption-wal` with `-shm` names `<estate>.pre-encryption-wal`. T11 (three cases): a symbolic link at a swap name to a real directory is not refused, `migrate` succeeds, and the directory the link names is intact. W1 (five cases): the reporting swap, called directly with a directory at a swap name, throws `swapFailed` and keeps every file. Three cases (`<estate>.pre-encryption`, `-wal` and `-shm`) have a regular file at each sibling. The detail names the failed step (`could not link the original aside` for `<estate>.pre-encryption`, `could not clear {sidelined}: it is a directory` for `-wal` and `-shm`) and says the unwind completed. Two cases (`-wal` and `-shm`) plant an empty directory at the swap name and a directory holding an inner file at that sibling, so the sibling is a directory source; step 1 refuses before the sibling is probed or moved, so the empty directory stays empty and the sibling directory is intact. In every case the swap-name directory is intact, the original and both siblings are at their names, the encrypted copy is removed, and the trash seam is not called. W2 (three cases): a regular file with stale bytes at a swap name is removed by the pre-clean and the swap lands. W3 (three cases): a symbolic link at a swap name to a real directory is unlinked, not followed, and the swap lands; the swap name is then a regular file holding the displaced bytes, and the directory is intact. R-243 vectors, for a sidelined name the original has no sibling for. `noSiblingDirectoryAtSidelinedNameFailsTheReportingSwap` (two cases, `-wal` and `-shm`): the original has no sibling for that suffix, and a directory holding an inner file is at `<estate>.pre-encryption{suffix}`. The reporting swap, called directly with a retaining seam, throws `swapFailed` with the detail exactly `could not clear {sidelined}: it is a directory`. The directory and its contents are intact, the original is byte-identical at the canonical path, and the trash seam is not called. `noSiblingStaleFileAtSidelinedNameIsRemovedBySwap` (two cases, `-wal` and `-shm`): the original has no sibling for that suffix, and a regular file with stale bytes is at the sidelined name. A swap that lands removes it. `directoryAtEstateWalIsMovedAndReportedKept` (one case): a directory holding an inner file is at the original's own `-wal`, and nothing is at `<estate>.pre-encryption-wal`. With the retaining seam the swap lands, the directory is at `<estate>.pre-encryption-wal` with its contents, nothing is at the original's `-wal`, and `siblings` reports it as kept. These vectors are not the R-93 vectors of § 4.1 and § 10. |
| Encrypting path directory guard tests (Rust) | `rust/tests/integration/encrypting_dir_guard_tests.rs` and its modules under `rust/tests/integration/encrypting_dir_guard_tests/` (integration group) and `rust/src/encrypting_dir_guard_tests.rs` (unit, T4's text) | § 5 M-4, § 5.3, § 7: vectors T1 to T11 and W1 to W3 with the three R-243 vectors, 19 `#[test]` functions in the integration module (`t01_*` to `t04_*`, `t05a_*`, `t05b_*`, `t06_*` to `t11_*`, `w1_*` to `w3_*`, the Extra case, and the three R-243 functions `no_sibling_directory_at_sidelined_name_fails_the_reporting_swap`, `no_sibling_stale_file_at_sidelined_name_is_removed_by_swap` and `directory_at_estate_wal_is_moved_and_reported_kept`) through `migrate`, `swap_in_encrypted_copy_reporting` and `remove_database`, run by the integration program; the unit file holds `t04_refusal_message_is_pinned_verbatim`, `#[cfg(test)]` with no feature gate. T6, the Extra symlink case `symlink_to_directory_at_encrypting_is_unlinked_not_refused` (the Rust twin of the Swift `Extra` test), T11 and W3 are `#[cfg(unix)]`. T1 and T2 also plant a regular file beside the directory and assert it survives the refusal. T4 is two tests: the unit test pins the refusal's text for a fixed path, and `t04_migrate_returns_the_pinned_refusal` pins the text `migrate` returns for a directory at `<estate>.encrypting`. T5b is one `#[test]` that loops over `-journal`, `-wal` and `-shm`, the three cases of its Swift twin. T6 covers a link at the path and a link at `-journal` beside a regular file, the two cases of its Swift twin. W1 is one `#[test]` that loops over the five shapes of the Swift W1 row above, in the same order, and asserts the same results in each. The first two R-243 functions each loop over `-wal` and `-shm`, the two cases of their Swift twins, and `directory_at_estate_wal_is_moved_and_reported_kept` is the one case of its twin. |
| Swift DQS tests | `Tests/EstateEncryptionTests/SQLiteDQSTests.swift` | § 5.0, § 7, P-10: suite `SQLite DQS off on routed opens` (`SQLiteDQSTests`, default lane, no flag). Each of D1 to D3 runs on the in-memory connection and on two fresh files in a temporary directory. D1 refuses a double-quoted name in a SELECT, and D2 refuses one in a CHECK constraint on CREATE TABLE, both with `no such column`, and D2 leaves no table; D3 keeps single-quoted values and quoted identifiers working. D4 is the ordinary open failure: `SQLITE_CANTOPEN` and nothing created. D5 and D6 run on each leg (DML and DDL) through the `$sqliteDQSOverride` seam. D5 sends an unsupported operation in place of that leg's call, which SQLite refuses with `SQLITE_ERROR`. D6 runs that leg's real call and then reports its setting as still enabled. Each closes the connection, returns no handle and returns `SQLITE_ERROR`, and the test pins which legs ran and that the close returned `SQLITE_OK`. D7 runs the init seam and proves that no configuration call and no close happens. D5 to D7 are the seam vectors and have no SQL probe. |
| Rust DQS tests | `rust/src/sqlite_init_once_tests/dqs_sql_guards.rs` and `rust/src/sqlite_init_once_tests/dqs_configuration.rs` | § 5.0, § 7, P-10: `dqs_` tests in modules of the init-once twins. `dqs_dml_refuses_double_quoted_literal_on_every_open` (D1), `dqs_ddl_refuses_double_quoted_literal_in_check_on_every_open` (D2), `dqs_guard_single_quotes_and_quoted_identifiers_still_work` (D3), `dqs_guard_ordinary_open_failure_stays_inner` (D4, the inner `CannotOpen` and no file), and `dqs_configuration_failures_close_connection_and_stay_inner` (D5: the injected configuration failure on each leg, DML and DDL, observed closed through a function destructor, with the inner error returned). D6 (an enabled readback on each leg) is `dqs_effective_value_mismatches_close_connection_and_stay_inner`, and D7 (the initialisation refusal configures and closes nothing) is `dqs_initialization_refusal_precedes_configuration_and_close`. |
| SQLite floor and cipher check tests (Swift) | `Tests/EstateEncryptionTests/SQLiteFloorTests.swift` with `SQLiteFloorTests+Wiring.swift` | § 5.0, contract F1 to F9: suite `SQLite floor, cipher check and entry-point wiring (contract F1 to F9)`, default lane, no flag. F4 pins the floor literal and asserts that the live linked version equals it. F7 and F8 throw at all three entry points with the copy, the destination and the estate unchanged. |
| SQLite floor and cipher check tests (Rust) | `rust/src/sqlite_floor_tests.rs` and its modules under `rust/src/sqlite_floor_tests/` | § 5.0, contract F1 to F9 (`f01_*` to `f09_*`), `#[cfg(test)]`, run by `cargo test` in every build. F7 and F8 run through `migrate`, `export_encrypted_copy` and `verify_encrypted_copy` under the test override. |
| Encrypted-format fixture gate (Swift) | `Tests/EstateEncryptionTests/EncryptedFormatFixtureTests.swift` and `Tests/EstateEncryptionTests/EncryptedFormatFixtureGeneration.swift` | § 10.2, G1 to G8 on both pairs, each on a temp copy, in the default lane. The Rust pair is the cross-port case; suite `EncryptedFormatFixtureGeneration` writes the Swift pair only under `ESTATE_ENCRYPTION_WRITE_FIXTURES=1`. |
| Encrypted-format fixture gate (Rust) | `rust/tests/encrypted_format_fixtures.rs` and its modules under `rust/tests/encrypted_format_fixtures/` | § 10.2, G1 to G8 on both pairs, each on a temp copy, in every `cargo test`. The Swift pair is the cross-port case; `write_fixtures` writes the Rust pair only under `ESTATE_ENCRYPTION_WRITE_FIXTURES=1` and prints `SKIPPED write_fixtures` otherwise. |
| Cross-port | `conformance/cross-port.sh` | P-3: each port converts the same sources; counts, cross-opens and content digests must agree. The script is self-contained: it builds both converters (`make estate-encryption-examples` for the Rust `convert` and `digest`, `make build-one` for `EstateEncryptionConvert`) and reads no other repository tree. For each source it counts the rows with sqlite3, checks that each port's `convert` prints the expected counts line, cross-opens each output with the other port (Swift `--verify` of the Rust output; Rust `digest` of the Swift output, with its `rows=` counts), and compares the full `digest` of each port's output with the source's. It exits 0 when every source passes, 1 when a check fails, and 2 when the run cannot proceed. With no arguments it uses the fixture `source.sql` and `key.hex` (§ 10.2). |

**Install key read test pairs (§ 8.5, ruling R-266).** The ten tests below
are twinned: Rust in `rust/src/install_key_tests/read_install_key.rs` and
`rust/src/install_key_tests/read_install_key_refusals.rs`, Swift in the suite
`readInstallKey (R-266)` in
`Tests/EstateEncryptionTests/ReadInstallKeyTests.swift`. Rust runs them
in the default and `harness-keyfile` lanes; Swift compiles them only under
`MOOTX01_HARNESS_KEYFILE`. Rust V4, V5 and V9 are `#[cfg(unix)]`; V4 and
V9 are skipped under euid 0 in both ports. There are no one-sided read tests.

The shared vectors use the same states and error fields. V2 pins the
verbatim message `install key at <path> is unavailable: the key file is absent`
in both ports, and V2b asserts the same unavailable case and absent-file
detail with no key directory created. V3 pins
`install key at <path> is 5 bytes, expected 32` in both ports. Here `<path>`
is the key-file path. V4 and V9 pin the detail prefixes
`"the key file cannot be read: "` and `"inspect: "`, respectively (including
the trailing space in each). V5 and V6 pin the occupied kinds `symbolic link`
and `directory`. V1, V7 and V8 return the key-file bytes unchanged; V7 also
checks that no backup folder or record is created where load would create
them, and V8 checks that a differing record stays unchanged where load
would report a mismatch.

| Vector | Rust test | Swift `@Test` title (verbatim) |
|---|---|---|
| V1 | `read_returns_a_regular_32_byte_key_unchanged` | `V1 regular 32-byte key: returns the bytes, file unchanged` |
| V2 | `read_with_an_absent_key_file_is_unavailable_and_writes_nothing` | `V2 key absent, directory exists: installKeyUnavailable 'the key file is absent', tree unchanged` |
| V2b | `read_with_an_absent_key_directory_is_unavailable_and_creates_no_directory` | `V2b key directory absent: same installKeyUnavailable; directory still absent` |
| V3 | `read_with_a_five_byte_key_file_is_malformed_and_keeps_the_file` | `V3 5-byte key: installKeyMalformed(count: 5), description 'is 5 bytes, expected 32', file unchanged` |
| V4 | `read_with_an_unreadable_key_file_is_unavailable_and_changes_nothing` | `V4 key file mode 000: installKeyUnavailable 'the key file cannot be read: ...'; file unchanged` |
| V5 | `read_refuses_a_symbolic_link_at_the_key_path_and_never_follows_it` | `V5 symlink to a valid key elsewhere: installKeyPathOccupied 'symbolic link'; link and target untouched` |
| V6 | `read_refuses_a_directory_at_the_key_path_and_leaves_it` | `V6 directory at the key path: installKeyPathOccupied 'directory'; left intact` |
| V7 | `read_with_a_good_key_and_no_backup_writes_no_record_or_folder` | `V7 good key, no backup record: returns the key; tree unchanged, no record or backup folder` |
| V8 | `read_with_a_good_key_and_a_differing_record_returns_the_key_and_changes_nothing` | `V8 good key, record holds another key: returns the key file's key; record unchanged` |
| V9 | `read_with_an_uninspectable_key_directory_is_unavailable_with_an_inspect_detail` | `V9 parent of the key path mode 000: installKeyUnavailable 'inspect: ...'` |

Repair's twelve paired tests and its failure-path test (§ 8.6b, ruling R-79
and ruling R-200) are in `rust/src/install_key_tests/repair_install_key.rs` and
`Tests/EstateEncryptionTests/RepairInstallKeyTests.swift`. Rust runs them
in both its default and `harness-keyfile` lanes; Swift runs them only in
the `MOOTX01_HARNESS_KEYFILE` lane. Each uses a fresh key directory and an
explicit directory backup. Create seeds `db.key` and its backup record
before the file is changed for the vector (the absent-record vector has no
record). Mode and inode assertions in the rows below are unix only (Rust on
unix, Swift on Darwin).

| Rust test | Swift test (`MOOTX01_HARNESS_KEYFILE` only) | Contract assertion |
|---|---|---|
| `repair_replaces_wrong_length_key_file` | `repairReplacesWrongLengthKeyFile` | A 7-byte regular `db.key` becomes the backup key; result Replaced, mode `0600`, then load reports KeyFile. |
| `repair_refuses_unreadable_key_file` | `repairRefusesUnreadableKeyFile` | A regular `db.key` at mode `0000` holding a valid 32-byte key different from the backup's refuses with InstallKeyUnavailable at the key path, detail the key-file phrase `the key file cannot be read: <os>` (§ 8.7); bytes, mode and inode unchanged (ruling R-237); skipped under euid 0. |
| `repair_refuses_valid_differing_key_file` | `repairRefusesValidDifferingKeyFile` | A readable differing 32-byte key refuses with InstallKeyBackupMismatch; bytes, mode and inode unchanged. |
| `repair_result_is_mode_0600_from_wider_file` | `repairResultIsMode0600FromWiderFile` | A 5-byte regular file at mode `0644` is replaced at exactly `0600`; result Replaced. |
| `repair_leaves_equal_key_file_unchanged` | `repairLeavesEqualKeyFileUnchanged` | Equal key succeeds as Unchanged, with no write; inode and mtime unchanged. |
| `repair_recreates_absent_key_file` | `repairRecreatesAbsentKeyFile` | Absent `db.key` is recreated from the backup with mode `0600`; result Recreated. |
| `repair_refuses_symlink_at_key_path` | `repairRefusesSymlinkAtKeyPath` | A symlink to a 7-byte target refuses with InstallKeyPathOccupied; link and target bytes untouched. |
| `repair_refuses_directory_at_key_path` | `repairRefusesDirectoryAtKeyPath` | A directory at `db.key` refuses with InstallKeyPathOccupied and stays a directory. |
| `repair_refuses_fifo_at_key_path` | `repairRefusesFifoAtKeyPath` | A FIFO at `db.key` refuses with InstallKeyPathOccupied and stays a FIFO. |
| `repair_refuses_key_differing_from_backup_record` | `repairRefusesKeyDifferingFromBackupRecord` | A supplied key different from the backup refuses with InstallKeyBackupMismatch; the 7-byte `db.key` stays unchanged. |
| `repair_refuses_absent_backup_record` | `repairRefusesAbsentBackupRecord` | An empty or missing backup folder refuses with InstallKeyUnavailable at the record location, detail `the backup record is absent`; the 7-byte `db.key` is unchanged. |
| `repair_leaves_no_staging_temp` | `repairLeavesNoStagingTemp` | After wrong-length replacement succeeds, and after valid-differing refusal, the key directory lists exactly `db.key`. |
| `repair_failure_after_staging_removes_the_temp_and_keeps_db_key` (unfenced in Rust; not one of the twelve) | `repairFailureAfterStagingRemovesTempAndKeepsKeyFile` (harness lane only; not one of the twelve) | A publish failure after the staging temp exists, injected through the publish seam (§ 8.6b), is reported as `InstallKeyUnavailable` with detail `repair: <injected os text>`. On unix, the staged temp is checked when publish runs: Rust asserts a regular `0600` file, and Swift asserts an existing `0600` file without checking its file type. The temp is gone afterwards; `db.key` keeps its wrong-length bytes and inode; the key directory lists exactly `db.key`. |

`export_refuses_a_non_utf8_destination_before_creating_anything` (Rust, unix)
runs four legs. (1) It tries to create a destination named `dest` followed by
the byte `0xFF` and `.db`, holding `keep`, and records whether that succeeded.
(2) It asserts that the export returns exactly `sqlite(step: "attach", detail:
"the destination path is not valid UTF-8")`. (3) It asserts that the directory
holds no new entry, so no lossily named file such as `dest\u{FFFD}.db` is
created. (4) It asserts that the file survives holding `keep`, and runs only
when leg (1) succeeded. APFS refuses a non-UTF-8 name with `EILSEQ`, so on
macOS leg (1) fails and leg (4) does not run. A file system that accepts the
name, such as ext4, runs all four. `make check-linux` runs this test in Linux
containers and so runs leg (4), but it is run by hand and is in neither
`test-checks` nor `test-full` (§ 12), so no default gate runs leg (4).

Commands:

```bash
make test-one DIR=packages/libs/EstateEncryption/rust CARGO_TEST_ARGS="--features harness-keyfile"
make test-one DIR=packages/libs/EstateEncryption
make test-one DIR=packages/libs/EstateEncryption SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]LoadInstallKeyTests/ --filter [./]RepairInstallKeyTests/ --filter [./]CreateInstallKeyTests/ --filter [./]BackupRecordPublishTests/ --filter [./]BackupFolderAfterProductPathTests/ --filter [./]CreateInstallKeyEncryptedEstateTests/ --filter [./]EncryptedEstateScanTests/ --filter [./]PlatformDefaultTests/ --filter [./]HarnessPairTests/ --filter [./]InstallKeyParityTests/ --filter [./]ReadNoFollowTests/ --filter [./]RemoveInstallKeyTests/ --filter [./]ReadInstallKeyTests/ --filter [./]AtomicKeyCreateTests/"
make test-one DIR=apps/mootx01
make test-one DIR=packages/libs/EstateEncryption/rust GROUP=integration
make test-one DIR=packages/libs/EstateEncryption GROUP=integration
make test-one DIR=packages/libs/EstateEncryption GROUP=integration SWIFT_TEST_ARGS="--traits HarnessKeyfile --filter [./]BackupRecordPublishTests/ --filter [./]RepairInstallKeyTests/ --filter [./]BackupFolderConcurrentCreateTests/ --filter [./]BackupFolderAdoptTests/"
```

The first command is the full Rust unit lane, harness pair included; without
`--features harness-keyfile` the harness tests are not compiled. The second
is the Swift default lane. The third is the Swift flagged lane, a different
configuration through the xcodebuild route. The 14 filters select the top-level suites of the fourteen key custody files in `Tests/EstateEncryptionTests/` (the Swift key custody row), one suite per file: test identifiers are `Target/Suite/test()` under xcodebuild and `Target.Suite/test()` under `swift test`, so a file name selects nothing. The leading `[./]` matches both forms and excludes the default lane’s `PublicEncryptedEstateScanTests`. Add any suite added to those files to the list; running the whole target under the trait would repeat the default lane. The three `GROUP=integration` lines run the integration group: the Rust integration program (50 tests on unix, 33 elsewhere), the Swift integration target without the trait (the 19 guard tests), and its four fenced custody suites with the trait (14 tests). The repository's `jin.toml` runs the seven commands, in order, as the checks `estate-encryption-harness-unit`, `swift-EstateEncryption-unit`, `swift-EstateEncryption-harness-unit`, `swift-mootx01-unit`, `estate-encryption-integration`, `swift-EstateEncryption-zone` and `swift-EstateEncryption-harness-zone`; the first four add `GROUP=unit`.

### 10.1 Content digest

The content digest is the check that P-3 names. `rust/examples/digest.rs`, with its modules under `rust/examples/digest/`, computes it, and no other code does. Any port that computes the digest follows this section. Digests are computed for each check and never stored, so a change to this section needs no migration. The encoding is fixed by the ruling of 2026-10-16 23:59, and extended by ruling R-76, which folds rowids, the `sqlite_master` definitions and `sqlite_sequence`. The digest is Rust-only by design (see Scope below).

**Hash.** 64-bit FNV-1a. The accumulator starts at the offset basis `0xcbf29ce484222325`. Each byte `b` folds as `acc = (acc XOR b) * 0x100000001b3`, modulo 2^64. A digest prints as 16 lowercase hex digits.

**Values.** A column value folds one tag byte and then its payload. The tag is the SQLite fundamental datatype code of the value (`sqlite3_column_type`), so the storage class is part of the digest.

- `0x01` INTEGER: the i64 as 8 bytes, big-endian, two's complement.
- `0x02` REAL: the IEEE-754 binary64 bit pattern as 8 bytes, big-endian.
- `0x03` TEXT: the UTF-8 byte length as u64, 8 bytes big-endian, then the bytes.
- `0x04` BLOB: the byte length as u64, 8 bytes big-endian, then the raw bytes.
- `0x05` NULL: the tag alone.

A REAL folds as its bit pattern, not as display text. The bit pattern is exact, and every port computes the same eight bytes for a given value. Display text is not exact and depends on each port's formatter. SQLite stores NaN as NULL, so NaN never reaches the digest. 0.0 and -0.0 have different bit patterns and fold differently.

**Vectors.** `encode_value` appends these bytes for the listed values, before any hashing:

| Value | Bytes |
|---|---|
| INTEGER 1 | `01 00 00 00 00 00 00 00 01` |
| INTEGER -1 | `01 ff ff ff ff ff ff ff ff` |
| REAL 1.0 | `02 3f f0 00 00 00 00 00 00` |
| REAL -0.0 | `02 80 00 00 00 00 00 00 00` |
| TEXT `1` | `03 00 00 00 00 00 00 00 01 31` |
| BLOB `x'31'` | `04 00 00 00 00 00 00 00 01 31` |
| NULL | `05` |

**Terminators.** 0x1d follows a rowid, 0x1f follows each column value, and 0x1e follows each row. The schema digest and the sequence digest also end each row with 0x1e. The sequence digest starts with the presence byte 0x00 or 0x01 (see Sequence digest).

**Reserved names.** A name is reserved when its first seven bytes are `sqlite_`, compared ASCII case-insensitively. This is SQLite's own rule for object names. A reserved-name row of `sqlite_master` is skipped only when it is a known internal object. There are two shapes. The first is a table named exactly `sqlite_sequence`, `sqlite_stat1` or `sqlite_stat4`, whose `tbl_name` is the same text and whose `sql` is exactly the text SQLite writes for it (the next paragraph). The second is an index whose name begins exactly `sqlite_autoindex_` and whose `sql` is NULL. These names are compared case-sensitively, because SQLite writes them in lowercase. Any other reserved-name row, of any type, makes the digest fail with an error that names its type and name, escaped for display (§ 7.1). A `CREATE` cannot make such an object, but a file built with `PRAGMA writable_schema` can carry one and SQLite loads it, and a digest that skipped it would let its content change without changing TOTAL. The name alone is therefore not enough: a file built with `writable_schema` can declare `sqlite_stat4(payload)`, `sqlite_stat1(tbl,idx,stat,secret)` or `sqlite_sequence(name,seq,secret)`, SQLite loads it, and a skipped row folds nothing. A table with an allow-listed name and any other `tbl_name` or `sql` fails the digest like any other reserved-name object. The known internal objects are skipped by the schema digest and by the table list. The `sqlite_sequence` rows are folded by the sequence digest. The other internal objects are not folded (see What the digest does not fold). A user table named `sqlite1` or `SQLiteCache` is not reserved: it is listed and folded like any table. Only the `main` schema is read: every statement above names `main`, so a `temp` table of the same name is never read in its place, and `temp` and attached schemas are not read.

**Canonical definitions.** The three `sql` texts are those SQLite writes. `sqlite_sequence` and `sqlite_stat1` are created by the linked engine (SQLite 3.53.1 in both ports), and each was confirmed by creating the object and reading `sqlite_master.sql`. `sqlite_stat4` is not created by the linked engine, because the vendored build does not define `SQLITE_ENABLE_STAT4` (neither `Package.swift` nor the `sqlcipher` crate's `build.rs` defines it), so ANALYZE creates only `sqlite_stat1`. Its text is the one SQLite writes when STAT4 is compiled in, which the Rust engine of SQLite 3.39.4 did, and it stays accepted because a file that engine wrote may carry it. SQLite stores the statement without the schema qualifier.

| Table | `sql` | Where it comes from |
|---|---|---|
| `sqlite_sequence` | `CREATE TABLE sqlite_sequence(name,seq)` | `sqlite3EndTable` in `sqlite3.c`: `CREATE TABLE %Q.sqlite_sequence(name,seq)`, run when the first AUTOINCREMENT table is created |
| `sqlite_stat1` | `CREATE TABLE sqlite_stat1(tbl,idx,stat)` | `openStatTable` (`sqlite3.c`), `aTable[0]`, created by the first ANALYZE |
| `sqlite_stat4` | `CREATE TABLE sqlite_stat4(tbl,idx,neq,nlt,ndlt,sample)` | `openStatTable`, `aTable[1]`, in a build that defines `SQLITE_ENABLE_STAT4`. The vendored build does not, and its `aTable[1]` entry has no columns, so ANALYZE creates nothing for it. A file written by an engine that defined it may carry the table |

`sqlite_stat2` and `sqlite_stat3` are not accepted. The linked library never creates either (`aTable` has no entry for `sqlite_stat2`, and its `sqlite_stat3` entry has no columns, so nothing is created), and it never reads either. One in a file was therefore not written by this library, and it is rejected by the reserved-name rule. The historical `sql` of those two tables is not an accepted shape.

**Schema digest.** The schema digest has its own accumulator, which starts at the offset basis. It reads `SELECT type, name, tbl_name, sql FROM main.sqlite_master ORDER BY type, name;` (BINARY collation). A row whose `type` or `name` is not stored as TEXT fails the digest with an error naming it: the Table list and the `sqlite_sequence` presence test compare them in SQL, where a BLOB never equals TEXT, while SQLite's loader reads a BLOB `table` as a table. A row whose `type` is not exactly `table`, `index`, `view` or `trigger` fails the digest with an error naming its type and name: SQLite's loader matches the type ASCII case-insensitively, so a row forged through `writable_schema` with type `TABLE` is a live table that the Table list would not read. A row whose name is reserved is skipped when it is a known internal object and otherwise fails the digest (see Reserved names). For each row that is not skipped, fold the encoding of `type`, `name`, `tbl_name` and `sql`, each followed by 0x1f, then fold 0x1e. Values are read without UTF-8 decoding, so a NULL `sql` folds as the 0x05 tag alone, and an index, trigger or view whose name is not valid UTF-8 is folded as the bytes are stored. The reserved-name test reads the same raw bytes. `objects` is the number of rows folded. It is printed and not folded. The schema digest covers tables, indexes, views, triggers and virtual tables.

**Table list.** Tables come from `SELECT name FROM main.sqlite_master WHERE type='table' ORDER BY name;`, skipping reserved names. A table whose name is not valid UTF-8 fails the digest with an error that names it (escaped, § 7.1): its rows are read with a statement that names the table, and that statement text must be UTF-8. The digest does not skip such a table, because its content would then change nothing. Names are ordered by SQLite's default BINARY collation, which compares the stored bytes in the database's text encoding. For a UTF-8 estate that is UTF-8 byte order (V-4). The list uses the reserved-name rule, not a `LIKE` pattern, so no name is dropped by a wildcard or by case. (The library's own verification keeps its `LIKE` filter, § 12.)

**Table digest.** Each table has its own accumulator, which starts at the offset basis. The table's kind comes from `SELECT wr FROM pragma_table_list WHERE schema='main' AND name=?1;`, where `wr` is 1 for a WITHOUT ROWID table (SQLite 3.37 or later). A listed table that this query does not return is an error.

- A rowid table, virtual tables included (`wr` 0), is read as `SELECT <alias>, * FROM main.<table> ORDER BY <alias>;`, with the table name quoted as an SQL identifier (V-4). The alias is the first of `rowid`, `_rowid_` and `oid` that no column of the table is named. Column names are compared ASCII case-insensitively against `SELECT name FROM pragma_table_xinfo(?1, 'main')`, hidden columns included. For each row, fold the rowid's INTEGER encoding (0x01 and 8 bytes big-endian), then 0x1d; then fold each column's encoding and then 0x1f, in column order; then fold 0x1e. If `rowid`, `_rowid_` and `oid` are all column names, no alias reaches the rowid, and the digest fails with an error. It never skips the rowid.
- A WITHOUT ROWID table (`wr` 1) has no rowid. It is read as `SELECT * FROM main.<table> ORDER BY <terms>;`. The terms come from the table's primary-key index, not from the column declarations. The index is the row of `pragma_index_list(<table>, 'main')` whose `origin` is `pk`, and its key columns are the rows of `pragma_index_xinfo(<index>, 'main')` with `key` 1, in `seqno` order. Each key column gives one term, `"<name>" COLLATE "<coll>"`, with `name` and `coll` quoted as SQL identifiers, followed by ` DESC` when the column's `desc` is 1. The collation is the index's: for `PRIMARY KEY(k COLLATE BINARY)` on a column declared `COLLATE NOCASE` the order is BINARY, where a bare `ORDER BY "k"` would use NOCASE, tie `'a'` with `'A'`, and leave their order to the query plan (an extra index changes it). A descending key column is followed, because the order of the primary-key index is the key order. A collation that the connection does not know makes the query, and so the digest, fail. Each row folds its columns only: each encoding, then 0x1f, then 0x1e. A plain scan is not key order (with a covering index SQLite scans the index), so the ORDER BY is required.

Every table is read with an ORDER BY, so the digest does not depend on the order in which SQLite's scan returns rows. `rows` is the number of rows read. It is printed and not folded.

**Sequence digest.** The sequence digest has its own accumulator, which starts at the offset basis. If `main.sqlite_master` has no row whose name is exactly `sqlite_sequence` (no AUTOINCREMENT table exists), it folds the single byte 0x00, and its `entries` is absent. Otherwise it folds 0x01, then each row of `SELECT name, seq FROM main.sqlite_sequence ORDER BY name, seq;`: the encoding of `name` and then 0x1f, the encoding of `seq` and then 0x1f, then 0x1e. `entries` is the number of rows folded. It is printed and not folded. The `sqlite_sequence` rowid is SQLite's internal bookkeeping and is not folded.

**Total.** The total accumulator starts at the offset basis. Fold the schema digest as 8 bytes big-endian. For each listed table in list order, fold the raw name's byte length as u64, 8 bytes big-endian, then the raw name bytes, then the table digest as 8 bytes big-endian. Then fold the sequence digest as 8 bytes big-endian. Escaping (§ 7.1) applies to printed names only; the folded name is the raw name.

**Output.** Four kinds of line, in this order:

```
SCHEMA objects=<n> digest=<16 hex>
<escaped name> rows=<n> digest=<16 hex>      (one per listed table)
SEQUENCE entries=<n> digest=<16 hex>         (or: SEQUENCE absent digest=<16 hex>)
TOTAL tables=<n> digest=<16 hex>
```

TOTAL is the last line. `conformance/cross-port.sh` compares the whole `digest` output of each port's output with the source's, line for line, and reads the `<table> rows=` lines for its count check.

**Key argument.** The command is `digest <db> [key-hex]`. The key is exactly 64 ASCII hex digits, in either case: the 32 raw bytes of E-2. Any other value (the empty string, any other length, a character that is not a hex digit, a non-ASCII character) prints a fixed message that does not repeat the argument, and the tool exits 2. It does not panic, so the key never reaches stderr. A missing `<db>` also exits 2.

**Digest vectors.** These are the digest literals in the `mod tests` of `rust/examples/digest.rs` (`rust/examples/digest/tests.rs` and its modules under `rust/examples/digest/tests/`), each with the fixture that produces it. All fixtures are in-memory SQLite databases. They were computed by a script that reads this section and not the Rust sources, using Python's `sqlite3` and its own FNV-1a. A port that reproduces every line below has the value encoding, the row framing, the reserved-name rule, the schema and sequence digests and the total right, without reading the Rust source.

**Single-value fixtures.** Each database holds one table, `CREATE TABLE t(v);`, with no declared type on `v`, and one row whose `v` is the value below. The row has rowid 1, which is folded. Each has `rows=1`:

| Value of `v` | Table digest |
|---|---|
| REAL 1.0 | `8bc957f02a382bbe` |
| INTEGER 1 | `fe80eb3f577ffe6b` |
| TEXT `'1'` | `deb07a62022a3042` |
| BLOB `x'31'` | `ed86ad8fbcf96401` |
| NULL | `bfb11a5dc0bac024` |

The five digests are pairwise distinct.

**Two-table database.** It is created as `CREATE TABLE alpha(a, b, c); CREATE TABLE beta(v);`, with no declared type on any column. The rows are inserted in the order listed here, so their rowids are 1, 2 and 3 in `alpha` and 1 to 4 in `beta`. The table digest reads them in rowid order.

- `alpha`, 3 rows, columns `a`, `b`, `c`: (INTEGER 1, TEXT `x`, NULL); (REAL 2.5, BLOB `x'0001'`, TEXT `a`, then byte 0x1f, then `b`); (INTEGER -7, TEXT empty, BLOB empty).
- `beta`, 4 rows, column `v`: REAL 1.0; INTEGER 1; TEXT `1`; BLOB `x'31'`.

The output is:

```
SCHEMA objects=2 digest=323b08d95458a9c2
alpha rows=3 digest=abc66b13c9235944
beta rows=4 digest=64f871fc86cf6527
SEQUENCE absent digest=af63bd4c8601b7df
TOTAL tables=2 digest=2274fb6fd1f81c15
```

**AUTOINCREMENT database.** It is created as `CREATE TABLE a(id INTEGER PRIMARY KEY AUTOINCREMENT, v);`, and then rows `v` = `'x'` and `v` = `'y'` are inserted. The rowids are 1 and 2, and `sqlite_sequence` holds `a` with seq 2. The output is:

```
SCHEMA objects=1 digest=e9097a54baa95547
a rows=2 digest=01ee8b47eb6b7d0a
SEQUENCE entries=1 digest=72a4b25da4fcd026
TOTAL tables=1 digest=cc7a05f3cf5d3b43
```

`objects=1` because `sqlite_sequence` is reserved and is not counted.

**WITHOUT ROWID table.** It is created as `CREATE TABLE w(k PRIMARY KEY, v) WITHOUT ROWID;`, with rows (2, `'b'`) then (1, `'a'`), and an index `CREATE INDEX wv ON w(v DESC);`. The rows fold in key order, 1 then 2, with no rowid byte. Its table digest is:

```
w rows=2 digest=6266df3f1aaf197f
```

**Collated primary key.** It is created as `CREATE TABLE w(k COLLATE NOCASE, v, PRIMARY KEY(k COLLATE BINARY)) WITHOUT ROWID;`, with rows ('a', `'z'`) then ('A', `'b'`). The primary-key index orders BINARY, so the rows fold as 'A' then 'a'. The table digest is the same with and without the extra index `CREATE INDEX wk ON w(k, v DESC);`, whose scan returns 'a' before 'A':

```
w rows=2 digest=565fc26defc0bed7
```

**Descending primary key.** It is created as `CREATE TABLE d(k, v, PRIMARY KEY(k DESC)) WITHOUT ROWID;`, with rows (1, `'a'`), (3, `'c'`), (2, `'b'`) inserted in that order. The rows fold in key order, 3, 2, 1:

```
d rows=3 digest=0c2369069260cb62
```

**Behaviour pairs.** The `mod tests` also assert, on pairs of databases built the same way except for the one thing named, that a digest changes or stays equal. These are not vectors:

- a changed rowid (rows at rowids 1 and 2 against 1 and 3, the same values in the same order): the table digest and TOTAL change;
- a changed CREATE sql (`t(v)` against `t(w)`, one identical row): the table digest is equal, and SCHEMA and TOTAL change;
- a changed `sqlite_sequence` (seq 100 against 2): the table digest is equal, and SEQUENCE and TOTAL change;
- an added index: the table digest is equal, and SCHEMA and TOTAL change;
- two copies built the same way: every digest is equal;
- a table with a column named `rowid` folds its real rowid through `_rowid_`, so changing the real rowid changes its digest; a table with columns `rowid`, `_rowid_` and `oid` makes the digest fail; the column names are matched ASCII case-insensitively, so `ROWID`, and `RoWiD` with `_RowId_`, shadow the aliases in the same way;
- a user table named `sqlite1` or `SQLiteCache` changes TOTAL when its content changes; `sqlite_sequence` and `sqlite_stat1` are not listed as tables;
- a file built with `PRAGMA writable_schema` that carries a table named `sqlite_hidden`, or a trigger named `sqlite_trg`, which SQLite loads, makes the digest fail with an error naming the object; so does a view named `sqlite_sequence`, a table named `SQLITE_SEQUENCE` or `sqlite_stat5`, and an index named `sqlite_autoindex_x` that has sql; a table named `sqlite_stat4` declared as `sqlite_stat4(payload)`, `sqlite_stat1` with an extra column, and `sqlite_sequence(name,seq,secret)` each fail the digest (two files that differ only in the extra column's content no longer share a TOTAL), as do the legacy `sqlite_stat2` and `sqlite_stat3` and a canonical table whose `tbl_name` is another name; the objects SQLite creates itself (`sqlite_sequence` from AUTOINCREMENT, `sqlite_stat1` made by ANALYZE over an index, the autoindex of a UNIQUE column) still digest, and the test reads their `sql` back to confirm the canonical texts above and that ANALYZE creates no `sqlite_stat4`; a `sqlite_stat4` table with the canonical text, built through `writable_schema` the way an engine that defines `SQLITE_ENABLE_STAT4` writes it, is skipped whatever its rows hold, so its digest equals that of the same file without it;
- a `temp` table of the same name as a `main` table, a `temp` table whose columns are named `rowid`, `_rowid_` and `oid`, a `temp` AUTOINCREMENT table, and a `temp` WITHOUT ROWID table of the same name whose UNIQUE column numbers its autoindexes differently change no digest of the `main` schema;
- a table whose name is not valid UTF-8 fails the digest with an error naming it;
- a file built with `PRAGMA writable_schema` whose table row has type `TABLE` or `Table`, which SQLite loads as a table, makes the digest fail with an error naming the type and the object; so does a table whose type is stored as the BLOB `table`, and a `sqlite_sequence` whose name is stored as a BLOB;
- an error for a reserved object prints its name escaped (§ 7.1), and a reserved name that is not valid UTF-8 gives that error, not a decoding failure; an index whose name is not valid UTF-8 digests, and two such names that differ in one byte give different SCHEMA digests.

**What the digest does not fold.** The digest covers the rowid and column values of each table, the `sqlite_master` definitions, the `sqlite_sequence` rows, and the raw table names in the total. It does not fold:

- **`rootpage`.** It is the page where an object's b-tree starts, and it differs between physical copies of one schema.
- **The known internal objects.** `sqlite_autoindex_*` is the index that a UNIQUE or PRIMARY KEY constraint implies, and the table's `sql` already states the constraint. `sqlite_stat1` and `sqlite_stat4` are planner statistics that ANALYZE rebuilds; the linked engine builds only `sqlite_stat1`, and a `sqlite_stat4` appears in a file written by an engine that defines `SQLITE_ENABLE_STAT4`. Only a table whose `sql` is exactly the canonical text (Canonical definitions) is skipped, so the definition is checked even though it is not folded. **The ROWS of a canonical `sqlite_stat1` or `sqlite_stat4` are not folded**: two files that differ only in those rows give the same TOTAL, and an export copies them. They are planner statistics and carry no estate content, but nothing in the digest proves that for a file whose rows were written by hand. This residual is open for an operator ruling. The `sqlite_sequence` rows are folded by the sequence digest; its rowid is internal bookkeeping. Any other reserved-name object is not skipped: it fails the digest (see Reserved names).
- **Temp and attached schemas.** Only `main` is read.
- **Row and object counts as separate numbers.** `rows=`, `objects=` and `entries=` are printed, not folded. The framing makes them implied by the stream: every value ends with 0x1f, every row ends with 0x1e, a rowid ends with 0x1d, and TEXT and BLOB carry their own lengths, so a reader recovers the rows and columns from the bytes.

FNV-1a 64 is not collision-resistant: whoever controls the content can make two different contents digest equal. P-3 therefore shows that two trusted files hold equal content. It does not show resistance to crafted input.

**Rowids through the export.** `export_encrypted_copy` (Rust) and `exportEncryptedCopy` (Swift) both run `sqlcipher_export()`, then the ROWID PASS, then DETACH (§ 5.1 step 8). `sqlcipher_export()` copies each table with `INSERT INTO target.x SELECT * FROM main.x`. `SELECT *` does not carry the rowid, so for a rowid table with no INTEGER PRIMARY KEY and no index, SQLite assigns the copy's rowids in scan order. Measured on SQLite 3.53.1, the engine both ports link (SQLCipher 4.16.0), a source with rowids 1, 3 and 4 copied as 1, 2 and 3, and the table digest changed from 0a6cb88491852764 to c3dbdcf9b520c2ae. The row copy is at `sqlite3.c` lines 114464 to 114473, and the rowid assignment (`OP_NewRowid`) at lines 147496 and 147497. The engine keeps the rowids of a table with an INTEGER PRIMARY KEY, of a table with an index (explicit or autoindex), of a WITHOUT ROWID table, and of an AUTOINCREMENT table, whose `sqlite_sequence` row is copied as well.

The ROWID PASS rewrites a table of the copy with its source rowids when all four of these hold:

- it is a table of `main` (`type = 'table'` and `wr = 0`); views, virtual tables and WITHOUT ROWID tables are not rewritten;
- its name does not begin with `sqlite_` (ASCII case-insensitively), so `sqlite_sequence`, `sqlite_stat1` and `sqlite_stat4` are never rewritten;
- it has no index, explicit or autoindex;
- no column has `pk > 0`.

The pass visits tables in BINARY name order. The alias is the first of `rowid`, `_rowid_` and `oid` that no column of the table names, hidden columns included, compared ASCII case-insensitively (the digest's rule, `rowid_alias` in `rust/examples/digest/rowid_alias.rs`). A table whose three aliases are all taken is left as the engine copied it (§ 12). The columns written are those with `hidden = 0`, in `cid` order. The rewrite is `DELETE FROM encrypted.T` and then `INSERT INTO encrypted.T(alias, c1, ...) SELECT alias, c1, ... FROM main.T ORDER BY alias`, with each identifier through the zone quoter (Swift `sqlIdentifierQuoted`, Rust `sql_identifier_quoted`) and the table name bound as a parameter to the `pragma_*` functions. A failure is an export failure, and step 9 removes the copy. The step name is `rowid`.

**Constraints of the rewrite (A1 to A3).** The pass runs with `PRAGMA ignore_check_constraints = ON`, the flag `sqlcipher_export` copies under, and restores the value it read before the pass on every path, success or failure. No test can observe the restore: the export opens and closes its own connection, and nothing reads that value back after the export returns. The doc comment at the pass states this. The flag is needed because the rewrite's `INSERT ... SELECT` re-applies column affinity, NOT NULL conflict clauses, CHECK and STRICT, and `sqlcipher_export` applies none of them. A source that breaks its own declared schema can therefore change under the rewrite. That source is reachable only through writable_schema forgery or `PRAGMA ignore_check_constraints`. The flag turns off CHECK only, so the other three are caught as follows. Each table the pass rewrote is verified before DETACH, by row count and by `quote()` of every visible column, matched on the rowid alias. A mismatch fails the export at step `rowid` with `the rewritten rows of <name> differ from the source`, where `<name>` is the table name through the display quoter (A2). `quote()` keeps the storage class, so TEXT `'007'` under INTEGER affinity (copied as 7) and a NULL under `NOT NULL ON CONFLICT REPLACE` (copied as the default) both fail that check. Any other constraint error from the INSERT, a NOT NULL ABORT or a STRICT type error, fails the export with SQLite's message at step `rowid` (A3). Vectors 11 to 14 pin these: an affinity forgery (v11), a NOT NULL IGNORE forgery that would drop rows (v12), a NOT NULL REPLACE forgery (v13), and a CHECK violation in the source, which copies as it stands (v14).

**Performance note.** Each eligible table is written twice: once by `sqlcipher_export`, and once by the pass, which deletes the copy's rows and inserts them again with their source rowids. The double write is accepted. It costs one more pass over each rewritten table, and a rewritten table has no index for that pass to maintain.

Measured on SQLite 3.53.1 before the pass, four keyless, index-less cases renumber, each with a gap in its rowids: a table with a quoted name, a table with a trigger, a table with a column named `rowid`, and a table with a VIRTUAL generated column. Four cases keep theirs: an INTEGER PRIMARY KEY table, a table with an index (explicit, or the autoindex of an `id TEXT PRIMARY KEY` table), a WITHOUT ROWID table, and an AUTOINCREMENT table, whose `sqlite_sequence` value also survives. The AUTOINCREMENT case is pinned by `v16_autoincrementCopyKeepsItsIdsAndHighWaterMark` (Swift) and `export_rowid_d_autoincrement_ids_and_sequence_are_kept` (Rust). Each builds `ai(id INTEGER PRIMARY KEY AUTOINCREMENT, v)` with rows, deletes the highest id, and checks that the copy's ids equal the source's and that the copy's `sqlite_sequence` row for `ai` equals the source's, so the deleted high-water mark survives. The pass does not rewrite it, because its INTEGER PRIMARY KEY makes it ineligible. After the pass, each renumbering case has the source's rowids and the source's digest.

The rowid tests that pin this are `Tests/EstateEncryptionTests/ExportRowidTests.swift` with its `ExportRowidTests+*.swift` extensions (suite `Export keeps rowids (R-76)`, 23 tests, § 10) and `rust/src/export_rowid_tests.rs` with its modules under `rust/src/export_rowid_tests/` (23 tests, § 10), and the digest test `export_rowid_source_digest_equals_copy_digest` in `rust/examples/digest/tests/export_rowid_tests.rs`. The pass runs on the export connection, before DETACH. `sqlcipher_export()` writes triggers, views and virtual tables into the copy's schema as raw `sqlite_schema` rows after the rows, and the connection's in-memory schema is not reloaded, so the pass fires no copied trigger. A pass after a DETACH and a re-ATTACH fires them, with 11 trigger log rows against 5. `v06_triggerLogRowsEqualTheSource` (Swift) and `export_rowid_v06_trigger_log_is_copied_exactly` (Rust) are the tripwire for this order. The tripwire is itself checked. Its comparison is one helper (`triggerLogMismatch` in Swift, `trglog_difference` in Rust), applied to the normal case and to a broken one. In the broken case, `v06b_triggerTripwireFailsWhenTheCopySchemaIsAlreadyLoaded` (Swift) and `export_rowid_v06_tripwire_reports_a_difference_when_the_copy_triggers_fire` (Rust) load the copy's schema on a fresh connection, so its triggers are live, run the same rewrite on `trg`, and show that the trigger log gains rows. The helper then reports a difference, so the tripwire would fail if its precondition ever broke. The precondition is that the pass runs before the DETACH, on the connection that has not loaded the copy's schema.

**Scope.** This section binds any port that computes the content digest. The digest is Rust-only by design (R-76): `rust/examples/digest.rs`, with its modules under `rust/examples/digest/`, is the only code that computes it. The P-3 cross-port tool runs that Rust tool over the output of both ports. A Swift port does not compute the digest, and this section binds one only if it does.

### 10.2 The encrypted-format fixture gate

Both ports link the same SQLCipher build, the vendored amalgamation at 4.16.0
(§ 5.0), but they differ in the crypto provider: Swift uses CommonCrypto, Rust
uses OpenSSL. A suite that read only its own port's output would not show that
the other port's crypto provider reads it. So each ordinary suite also reads the
other port's files, and the gate proves that each port reads what the other
writes. This is the cross-port case of
the ordinary suites, not a separate command.

**Location.** `conformance/fixtures/encrypted-format/`, with these files:

| File | What it is |
|---|---|
| `key.hex` | The raw 32-byte key: 64 lowercase hex digits and a newline. It is a test key and protects nothing. |
| `source.sql` | The plaintext estate, run as one batch. It is deterministic: no time or random function, and no REAL whose shortest text differs between SQLite releases. It holds the four counted tables, `drawers`, `kg_facts` (AUTOINCREMENT, with a deleted row), `tunnels` (WITHOUT ROWID), `recall_trace`, the index `drawers_by_wing`, the view `heavy_drawers` and the trigger `drawers_trace`. Every fixture is built from it. |
| `rowid-gap.sql` | The R-76 rowid-gap tables, run after `source.sql` as one batch. `r` and `"ds_""x y"` are keyless and index-less, the two shapes the engine renumbers without the ROWID PASS; each keeps four rows with rowid 2 deleted, and the ROWID PASS keeps that gap. `ipk` (INTEGER PRIMARY KEY) and `ix` (indexed, index `ix_v`) keep their rowids, as controls. `cross-port.sh` builds the `rowid-gap` default source from it. The ordinary suites do not read it. |
| `content-queries.sql` | The content check: one query per line, with empty lines and `--` lines skipped. Each query returns one TEXT column built with `quote()`. |
| `expected-content.txt` | What the rendering below gives for `source.sql`. |
| `swift/estate.sqlite`, `swift/export.sqlite` | The Swift pair: `migrate` of the built source, and `exportEncryptedCopy` of it. |
| `rust/estate.sqlite`, `rust/export.sqlite` | The Rust pair: the same two, through `migrate` and `export_encrypted_copy`. |

Each pair is 28672 bytes (seven pages of 4096 bytes). The gate's size check (G8)
caps each file at 65536 bytes.

**Content rendering.** For each query in file order: the query line as written,
then one line per result row, the row's text indented by two spaces. Lines are
joined with `\n`, and the file ends with one `\n`. `quote()` shows each storage
class. Newlines in stored `CREATE` text become spaces, so every row is one
line. The Rust-only content digest (§ 10.1) is not used for this comparison.

**Checks.** Each suite runs G1 to G8 for each producer (`swift`, `rust`) and each
kind (`estate`, `export`). Each check runs on a temp copy of the file, never the
committed file. A missing fixture fails the check; it never skips.

- **G1. Header.** The first 16 bytes are not `SQLite format 3\0`, and the
  classifier reports `ciphertext`.
- **G2. Integrity.** `assertIntegrity(path, keyHex)` (Rust `assert_integrity`)
  passes with the key.
- **G3. Verification counts.** `verifyEncryptedCopy` of the source built from
  `source.sql`, against the copy, returns `drawers` 5, `kg_facts` 3, `tunnels` 4
  and `recall_trace` 5.
- **G4. Schema and counts.** The table counts of the copy equal those of the
  source and equal `{drawers: 5, kg_facts: 3, recall_trace: 5, tunnels: 4}`. The
  schema objects of both equal `index:drawers_by_wing`,
  `trigger:drawers_trace`, `view:heavy_drawers`.
- **G5. Content.** The copy, opened with the key, renders byte for byte to
  `expected-content.txt`. The plaintext source does too.
- **G6. Wrong key.** Verification with 32 bytes of `0xff` throws exactly
  `sqlite(step: "integrity_check", detail: "file is not a database")`. The
  description is `estate encryption integrity_check failed: file is not a
  database`. Both ports pin this value.
- **G7. Tamper.** XOR `0x01` into the byte at offset 6144, which is in page 2,
  of a temp copy. `assertIntegrity` with the right key throws
  `sqlite(step: "integrity_check", detail: <the engine's error text>)`: the
  query itself fails, so the detail is neither the findings form of
  § 7.1 (**Integrity findings**) nor `no result rows`. The detail is not empty,
  and it is the same for all four fixtures within a port. No test pins its
  text. It is the engine's message for a page whose HMAC check fails, and it
  changes with the SQLCipher version (4.16.0 reports `SQL logic error`). Both
  ports link the same SQLCipher bytes, held to one version by § 5.0 and test
  F4, so they report the same text without a cross-port comparison. An engine
  that answered the tamper with findings, or let the check pass, would fail G7
  in both ports, which is the intended signal.
- **G8. Presence and size.** Each of the four files exists and is under 65536
  bytes.

**Generator.** Each port writes only its own pair, and only when
`ESTATE_ENCRYPTION_WRITE_FIXTURES=1`. Otherwise it returns at once and says so.
Swift's generator is the suite `EncryptedFormatFixtureGeneration`, enabled by
that variable. Rust's is `write_fixtures`, which prints
`SKIPPED write_fixtures: ...` to standard error when the variable is unset. A
generator builds the plaintext source in a temp directory, exports it, builds a
second copy and migrates that copy with a daemon that is not running and the
retain-original trash (`retainOriginal` / `retain_original`, never the system
Trash). It fails if the plaintext source does not render to `expected-content.txt`.
Then it copies both results over its own pair and leaves no `-wal`, `-shm` or
`-journal` file.

**Regenerating.** The files are static binaries. SQLCipher writes a random salt
on page 1 and a random IV on every page, so a regenerated file never equals the
committed one byte for byte. Only its content is the same. Regenerate a port's
pair only when `source.sql` changes or the format is meant to change, and
commit both ports' pairs together:

```bash
ESTATE_ENCRYPTION_WRITE_FIXTURES=1 make test-one DIR=packages/libs/EstateEncryption \
  SWIFT_TEST_ARGS="--filter EncryptedFormatFixtureGeneration"
ESTATE_ENCRYPTION_WRITE_FIXTURES=1 make test-one DIR=packages/libs/EstateEncryption/rust \
  CARGO_TEST_ARGS="--test main encrypted_format_fixtures::write_fixtures"
```

After a change to `source.sql` or `content-queries.sql`, update
`expected-content.txt` to what the rendering gives for the new source. Both
ports' suites check that the plaintext source renders to it.

**Engine changes.** A change of linked engine (§ 5.0) does not change the
committed bytes. The gate reads the committed pairs with the new engine. If the
engine writes or reads a different format, the checks fail until both pairs are
regenerated, as above. The floor constant and that port's row of § 5.0 change in
the same edit.

**Reuse.** `conformance/cross-port.sh` (§ 10) uses this directory's `key.hex` as its
key. Its default sources are two, both built by the script: `encrypted-format` (this
directory's `source.sql`) and `rowid-gap` (`source.sql` followed by `rowid-gap.sql`,
the R-76 rowid-gap case, § 10.1). The content queries and the expected content are
read by the ordinary suites only; the script compares `digest` output.

---

## 11. Invariants

| ID | Invariant |
|---|---|
| I-1 | Every failure path leaves a working estate at the canonical path, on every platform (§ 5.3 step 3, S-1). |
| I-2 | Classification reads bytes and never opens a connection (C-1). |
| I-3 | A file that exists and is not understood is `ciphertext`, never `absent` or `empty`. A path whose `lstat` fails with an error other than not found is `ciphertext` (C-4 step 1). The exceptions are a real directory (`absent`), a path whose `lstat` reports not found (`absent`), and a zero-length regular file with one link at the path itself (unix; C-3 for Windows) whose `-wal` and `-journal` siblings are each absent or a zero-length regular file with one link (`empty`), and neither holds a database (C-2, C-3). |
| I-4 | Only a `plaintext` source is ever converted (§ 5.1). |
| I-5 | The daemon stops before the export (M-1). |
| I-6 | The clone is physical (E-1). |
| I-7 | No copy that failed verification survives (V-3). |
| I-8 | No error carries key material (ER-1). |
| I-9 | The library never touches the macOS Keychain (M-2, K-8). The Swift file custody is absent from every build that does not define `MOOTX01_HARNESS_KEYFILE` (H-1). |
| I-10 | Both ports agree (P-1). |
| I-11 | A key that exists is never regenerated (K-1). K-2 has two explicit exceptions: removal by `removeInstallKey` / `remove_install_key` only when the estate itself is removed, never a non-regular entry or a key whose directory holds anything else (§ 8.6a, ruling R-33, ruling R-45); and repair by `repairInstallKey` / `repair_install_key`, replacing only a regular `db.key` of the wrong length with this directory's backup key at mode `0600`, by renaming a staged temp over it, never a valid differing key and never a key file it cannot read (§ 8.6b, ruling R-79, ruling R-200 and ruling R-237). Observed links, directories and other entries are refused and untouched (K-3); the final-`lstat`/rename race is documented in § 8.6b. |
| I-12 | Loading never creates a key; a key and backup that are both unusable fail loudly with the fix-it message (K-4, K-7). |
| I-13 | The export never writes to an existing entry in its destination family, and never removes a file it did not create. The family is the destination and its `-wal`, `-shm` and `-journal` siblings. A destination that is the source or one of the source's `-wal`, `-shm` or `-journal` siblings (by resolved path, or by device and inode), a link to the source, a link of any kind (a dangling one included, which is not followed), a file, a directory or any other entry already in the family is refused before anything is created (§ 5.1 steps 4 and 5). An entry that cannot be checked is refused as well, not treated as absent (§ 5.1 step 5). A file that appears between step 5 and step 7 is refused at step 7 and never removed. A destination that turns out to be a source file only once it exists, such as a case variant of an absent `-wal` on a case-insensitive volume, is caught by the device and inode check after the create at step 7: the export removes the file it just created, which is the only file it removes outside step 9, and refuses. On a failure after step 7 the export removes only the destination and each of `-wal`, `-shm` and `-journal` that was absent when step 7 created the destination (§ 5.1 step 9). |
| I-14 | On a linked SQLite below the port's floor, or with no linked cipher, `migrate`, `exportEncryptedCopy` and `verifyEncryptedCopy` refuse before they touch the source, the destination, the copy or the daemon. The check opens only a private in-memory connection (§ 5.0). |
| I-15 | Both ordinary suites read the other port's encrypted-format pair on every run, so a file that the other port's engine cannot read fails the run (§ 10.2). |
| I-16 | Every successful open through `sqliteOpenV2` (Swift) or `sqlite_open_v2` (Rust) has `SQLITE_DBCONFIG_DQS_DML` and `SQLITE_DBCONFIG_DQS_DDL` set to off before it returns the connection (§ 5.0, § 7). A configuration failure closes that connection and returns no handle (Swift) or no connection (Rust), with an engine error code, and an init refusal configures and closes nothing. This restricts the SQL the zone's routed connections accept. It is not a guarantee of parser immunity, and it does not relax for legacy stored DDL, which may refuse on replay (§ 5.0). |

---

## 12. Known gaps

These are places where the code does not yet meet this specification.
They stay listed here until the code is fixed. The rows that record
defined behaviour say so, and they are not gaps.

| Gap | Rule | Where |
|---|---|---|
| Swift `systemTrash` returns its input when `FileManager.trashItem` gives no `resultingItemURL` (`(resulting as URL?) ?? url`, `Sources/EstateEncryption/Swap/EstateEncryptionMigrator+TrashSeam.swift`). This is defined behaviour (§ 5.4): the file is reported as untrashed at its input path, so the notice can name a path the trash has already emptied. The same applies to each moved sibling. The row is kept so that a caller knows the report, and it is not a code gap. | S-3, S-2a, § 5.4 | Swift `systemTrash`, `swapInEncryptedCopyReporting` |
| R-89 states that Swift uses the system SQLite. That premise is false: neither port uses a system SQLite (§ 3, § 5.0). The correction is raised with the rulings owner, and the rulings record is not edited by this revision. | § 3, § 5.0 | ruling R-89 |
| The `sqlite_` filter is a `LIKE` pattern, so `_` matches any character and case is ignored. User objects such as `sqlite1` or `SQLiteCache` are left out of the schema and table checks. | § 5.2 layers 2–3 | `schemaObjects`, `allTableCounts`, both ports |
| An all-three-aliases-shadowed keyless table keeps the rowids the engine assigned. The ROWID PASS has no alias to select (§ 10.1), so the table is left as `sqlcipher_export()` copied it. The content digest returns an error on such a table, so `rust/examples/digest.rs` and `conformance/cross-port.sh` detect it, and the conversion does not repair it. The conversion's own verification (§ 5.2) does not detect it: its layers compare the integrity check, the schema objects and the row counts, not rowids or values. A table whose name begins with `sqlite_` (ASCII case-insensitively) is never rewritten, so `sqlite_stat1` and `sqlite_stat4` keep the rowids the engine gave them; the digest does not fold their rows (ruling 07:50). Foreign keys are off in both ports, and such a table has no key that a foreign key could name as its parent, so no reference depends on its rowids. | § 5.1 step 8, § 10.1, P-3 | `export_encrypted_copy`, `exportEncryptedCopy`; `restore_source_rowids`, `runRowidPass` |
| Residual: the export copies byte-faithfully or fails, except a REAL-affinity column forged over integer storage beyond +-2^47 or a -0.0, which SQL cannot observe (writable_schema forgery only). It is the same class as the all-alias row above. | § 5.1 step 8, § 10.1 | `restore_source_rowids`, `runRowidPass`; the per-table verification (A2) |
| A user table renamed to a name that begins `sqlite_` through writable_schema is skipped by the pass, so it keeps the rowids the engine assigned, as the all-alias row above does. Ordinary CREATE TABLE refuses a name that begins `sqlite_` or `SQLITE_`, pinned by `v15b_upperCaseSqlitePrefixIsRefusedForAUserTable` and `export_rowid_v15_sqlite_prefix_is_refused_for_user_tables`. A forged name reaches the exclusion, pinned by `v15c_writableSchemaSqlitePrefixReachesTheExclusion` and `export_rowid_v15c_writable_schema_sqlite_prefix_reaches_the_exclusion`. | § 5.1 step 8, § 10.1 | `restore_source_rowids`, `runRowidPass` (the `sqlite_` exclusion) |
| A writable_schema forgery that sets `type='TABLE'` (uppercase) on a `sqlite_master` row makes the ROWID PASS select a table that `sqlcipher_export` did not copy. The pass selects its tables through `pragma_table_list`, which reports the type as `table`, while `sqlcipher_export`'s selection is case-sensitive (`type='table'`). The pass's DELETE then fails at step `rowid` with the detail `no such table: encrypted.t`, the export fails safe and removes the copy it created, and no copy remains. This is defined behaviour and not a gap. It is an availability loss only: the estate cannot be converted, and no confidentiality or integrity is lost. Pinned by `v17_writableSchemaUpperCaseTableTypeFailsAndLeavesNoCopy` (Swift) and `export_rowid_v17_writable_schema_upper_case_table_type_fails_and_leaves_no_copy` (Rust). | § 5.1 step 8, § 10.1 | `restore_source_rowids`, `runRowidPass` |
| The Windows code path of the key custody has never been compiled or run: the registry backup (`InstallKeyBackup::Registry`, the advapi32 declarations including `RegDeleteValueW`, `windows_ffi::registry_delete` behind `remove_install_key`, `RtlGenRandom`) and the Windows branches of `platform_default` and the key file writes. `make check-windows` type-checks it (`cargo check --all-targets` for `x86_64-pc-windows-gnu`, default and all features), so a type or signature error there fails a gate; nothing runs it. On Windows the key read has no `O_NOFOLLOW` and no check after the open, only the `lstat` before it. | § 8.3, K-5, K-10 | `windows_ffi` and the `cfg(windows)` branches, Rust |
| The Linux `open_flags` values (`O_NOFOLLOW` 0o400000 on x86_64, 0o100000 on aarch64; `O_NONBLOCK` 0o4000; `O_NOCTTY` 0o400 on both) are taken from the kernel headers. Darwin's `O_NOCTTY` (0x0002_0000) is taken from the SDK's `sys/fcntl.h`. The Linux values run on Linux only through `make check-linux` (a maintainer script), and that target is run by hand: it is in neither `test-checks` nor `test-full`, so a change to `cfg(target_os = "linux")` code passes the default gates without it. `detect_estate_file_state`'s header open uses `O_NONBLOCK | O_NOCTTY` (R-55, R-67). | § 4, § 8.2, K-2 | `open_flags`, `read_no_follow`, `detect_estate_file_state`, Rust |
| PersistenceKit's Rust `ensure_install_key` keeps its own key code. It creates a key only when the read fails, nothing is at the path (K-4), and the scan (R-78) finds no encrypted estate in the directory; an encrypted estate there refuses with `BackendUnavailable`. It keeps no backup (K-5). It reads through a link at the key path (K-2, K-3). When the read fails and something is at the path, `O_EXCL` refuses the create, and the user sees the create error instead of the read error. It has no production caller: its only non-test references are its re-exports, in PersistenceKit's `lib.rs`. `mootx01` `db`, `install` and `upgrade` mint through `provide_install_key`, which calls `create_install_key`. GeniusLocusKit `estate_open_posture` calls `create_install_key` too, from `provide_new_estate_key`; § 8.6 defines it. | K-2, K-3, K-4, K-5 | `packages/kits/PersistenceKit/rust/src/encryption.rs`, PersistenceKit |
| Outside this zone, four Rust callers reach the product custody in production, all through PersistenceKit's re-exports of it (R-34, R-37; none has a dependency on this crate). `moot-mgr`'s resident host (`resident_host.rs`, in `start`) calls `load_install_key` at every start and, under R-36, `create_install_key` when the load returns `InstallKeyUnrecoverable` and nothing is at the key path (its tests call `create_install_key` too). `mootx01`'s `provide_install_key` (`db.rs`) calls `load_install_key` and then `create_install_key`, and calls `repair_install_key` (its only production call of it) when load reports `RestoredFromBackup`; repair replaces only a readable regular `db.key` of the wrong length and refuses an unreadable file, and `mootx01` reports that refusal without a preliminary key-file read; `db` and `install` call it. GeniusLocusKit's `provide_new_estate_key` (`estate_open_posture.rs`) calls `load_install_key` and then `create_install_key`, and its `load_existing_key` calls `load_install_key` alone. PersistenceKit's own `load_key` (`encryption.rs`) calls `load_install_key` alone, to key an open. Of these, only the three provisioning paths (the resident host's start, `provide_install_key` and `provide_new_estate_key`) call `create_install_key`. No consumer calls `loadInstallKey`, `createInstallKey` or `removeInstallKey` in Swift, and none calls `remove_install_key` in Rust: R-33 assigns it to the elevated `db delete` and the `fail_closed` cleanup of `db create`, through PersistenceKit. No consumer enables the Rust feature `harness-keyfile` (GeniusLocusKit's feature of that name does not forward to this crate). Only GeniusLocusKit's Swift `harnessInstallKey` calls the harness pair, and only `loadOrCreateInstallKey`, under the flag. | § 8 | consumers |
| `mootx01`'s `provide_install_key` is the first caller of `repair_install_key`, through PersistenceKit's re-export of the call and `InstallKeyRepair` (ruling R-34). It calls repair when load reports `RestoredFromBackup`, to restore a readable wrong-length file from the surviving backup (ruling R-79 and ruling R-200). Repair replaces only a readable regular `db.key` of the wrong length and refuses an unreadable file; `mootx01` reports that refusal without a preliminary key-file read, because EE's refusal is the check (ruling R-237). No consumer calls `repairInstallKey` in Swift. This is an additive public surface, not a change to load. Swift's product custody remains PersistenceKit's `KeychainKeyStore`, which has no unusable-file state; only its fenced file custody exposes repair (K-8, H-1, H-2). | § 8.6b, ruling R-79, ruling R-200 and ruling R-237 | callers / consumers |
| `read_install_key` (ruling R-266) has no production caller in this zone. PersistenceKit's Rust delete read is its intended caller, through a re-export on the R-34 pattern, which PersistenceKit will add in later work; the read must not call `load_install_key`, because load writes a backup record in `$HOME` and can recreate `db.key`. PersistenceKit's Swift custody does not call `readInstallKey`. | § 8.5, § 9 P-11, ruling R-266 | consumers |
| Repair has a residual race between its final `lstat` and rename: a concurrent entry change after the check is not seen, though rename never follows a link. A crash between staging-temp creation and rename can leave `.db.key.repair-*` in the key directory, which removal reports as `InstallKeyDirectoryInUse` under its ruling R-45 check. A crash during a key-file create, before publish or between the link and the temp's unlink, or a temp unlink that fails (the best-effort cleanup or the unlink after publish), can likewise leave `.db.key.create-*` (after a successful link, a second hard link to the key), with the same R-45 report. The key-file create itself never leaves a short key file (§ 8.2). These are documented residuals, not repaired by load or swept by remove. | § 8.2, § 8.6b, K-2, K-3, ruling R-45 | `create_key_file`, `createKeyFile`, `repair_install_key`, `repairInstallKey`, both file-custody ports |
| SQLite's message for a syntax error quotes the token it stopped at. Swift `exec` reports `sqlite3_exec`'s message, Swift keying reports `sqlite3_errmsg(db)`, and Rust `exec` reports the message through `sqlite_message`, so a token from a key-bearing statement could reach an error in either port. The key follows the destination path in the ATTACH, so a parse failure of that statement stops at or inside the path literal, before the key. A destination path with an embedded NUL fails at step `attach` in both ports, with the detail `unrecognized token: "'<path up to the NUL>"`. Rust's `export_encrypted_copy` passes the path to SQLite, which stops reading the statement at the NUL. Swift never hands SQLite the NUL: `exportEncryptedCopy` refuses a destination whose `path(percentEncoded: false)` holds a NUL or is empty before it opens the source, and builds the same detail itself (§ 5.1). Foundation gives such a URL an empty `path` (`appendingPathComponent` on the suite's scratch directory) or one that reads `%00` (`URL(fileURLWithPath:)`), so without the refusal the export would succeed into a private temporary database or create a file named `a%00b.sqlite`. In both ports a single quote before the NUL appears doubled, as the ATTACH literal spells it. The quoted text is that path, escaped for display (§ 7.1), and the library does not treat the path as secret. The statement is cut before the key, or never built, so no key text reaches the detail, Display or Debug, and no file is created (`export_refuses_a_destination_with_a_nul_and_leaks_no_key`; `aDestinationWithANulIsRefusedAndLeaksNoKey`, suite `SQLite error text`). With a path free of NUL the ATTACH parses, and no key token reaches an error today. The `PRAGMA key` statement carries only hex in both ports. Swift `openRaw(path:keyHex:)` is public and takes any `String`, so it refuses a `keyHex` that is not 64 ASCII hex digits before the open, with step `keying` and detail `the key is not a 32-byte raw key`, and runs no SQL (§ 6, ER-1). Rust `open_raw` refuses a key that is not 32 bytes the same way. Both exports refuse a wrong-length key the same way, before the export opens the source (§ 5.1 step 2). Each port writes key hex into SQL through one helper only, Swift `rawKeyLiteral(forKeyHex:)` and Rust `raw_key_literal`, which returns a literal for exactly 64 ASCII hex digits and refuses all else (§ 6, ER-1). Rust `key_hex` emits only hex. Rust keying takes key bytes and reports SQLite's message with `; rc=<primary> extended=<extended>` appended (ER-1, K-334). These guarantees hold by the input, not by filtering the message. | ER-1 | Swift `exec`, `openRaw`, `rawKeyLiteral(forKeyHex:)`, keying and `exportEncryptedCopy`; Rust `exec`, `sqlite_message`, `raw_key_literal`, `export_encrypted_copy` |
| R-55's refusal sentence ("names the path and says it has other links") is the caller's, ruled option (a): `EstateFileState` carries no reason and this document defines no text or API for it (INTERFACE Caller duty 9). The open-time refusal is delivered by GeniusLocusKit's `EstateOpenPosture` (`EstateOpenPosture.swift`, `estate_open_posture.rs`), which calls this classifier and, with a key present, today opens a `ciphertext` file as an existing encrypted estate. | R-55 | GeniusLocusKit `EstateOpenPosture`, both ports |
| A link to the file can be made after classification and before the caller's SQLite open. The `lstat` (C-4 step 1) and the open (step 4) are also separate calls, so the path can be swapped between them. The gates decide the file that is opened. A link at the estate path to a device is opened at step 4 whether it was placed beforehand (no race is needed) or swapped in between step 1 and step 4. The `open(2)` and the `close(2)` of that device both reach the target, with this process's privileges, before `fstat` (step 5) refuses it. No byte is read, but the driver's open and close side effects run, and they are not mitigated: for example a watchdog arming, a rewind-on-close tape, a serial line raising DTR, an automount or a module load. `O_NONBLOCK` and `O_NOCTTY` (R-67) keep that open from blocking and from making a terminal this process's controlling terminal; they do not stop the open. `fstat` (step 5) refuses a swapped-in FIFO, terminal, device, directory or other non-regular file before any read; and step 7 gives `empty` only for the file `lstat` saw, with one link, so a swapped-in link to an empty file is `ciphertext`. A swapped-in regular file is classified by its own bytes, as any link is (§ 4). This is a documented residual, not closed by a check (R-55 follow-up P3, R-67). Its justification assumes that the classifier runs as the owner of the estate directory, so whoever can place a link there already has the owner's write access, and that access already beats any file check; no caller-side check is added. A more-privileged caller is outside that assumption. Root running `mootx01 upgrade` on another user's estate opens a device with root's privileges, and a user other than the owner who can write to that directory can place the link, so for such a caller the residual is wider and no check in this document closes it. | R-55, R-67 | callers of `detectEstateFileState`; `detect_estate_file_state`, both ports |
| The trailing NUL is a difference that remains. `URL(fileURLWithPath: "/d/ab\0")` drops it when the URL is built (`path` and `path(percentEncoded: false)` both read `/d/ab`), so Swift exports to `/d/ab`, while Rust given the same string fails at `attach`, after it has opened and checkpointed the source (§ 5.1 steps 6 and 8). Swift never sees that NUL, so no Swift check can refuse it. An empty destination path is refused before the export opens the source in both ports (§ 5.1 step 3), and `migrate` never passes one, because it derives the destination from the estate path. | § 9 P-5, ER-1 | Swift `exportEncryptedCopy`, destination URL; Rust `export_encrypted_copy` |
| A caller-supplied path in an error is not escaped: the path of `sourceNotPlaintext`, and the `path` and `backup` fields of the install key cases. Only the library's own SQLite text is escaped (§ 7.1, ER-3). | § 7.1, ER-3 | Swift and Rust error construction |
| `InstallKeyDirectoryInUse.entry` and `InstallKeyMissingForEncryptedEstate.estate`, names from a directory listing, are not escaped in either port, so a name with a control character reaches the message as written. | § 7.1, ER-3, § 8.6, § 8.6a | `installKeyDirectoryInUse` / `InstallKeyDirectoryInUse` and `installKeyMissingForEncryptedEstate` / `InstallKeyMissingForEncryptedEstate`, both ports |
| The R-78 scan (§ 8.6 step 3) recognises an estate only by an `estate.json` manifest or by a database whose name ends in `.sqlite`, among the key directory's direct entries. The suffix match is case-sensitive by raw bytes, so on a case-insensitive volume (the APFS default) `X.DB` or `ESTATE.SQLITE` is not a candidate and does not block; no library writes an upper-case name. A name ending in `.sqlite3` or `.db` is not a candidate and never blocks, whatever its bytes: the geometry-normalization sibling `<stem>.geo_normalize_tmp.sqlite3` (an unkeyed plaintext copy while its run exists), any `.db` file (no production writer), and a Windows `Thumbs.db` do not refuse the first key. An encrypted database under another name (no such suffix, for example `estate.bin` or a name with no extension) or in a subdirectory does not block the first key. A migrate working copy `<name>.sqlite.encrypting` holds ciphertext and does not block: it is not a candidate, and a stale copy does not block the first key (ruling R-78, 2026-10-17 06:00, amended 06:30). Nothing is stranded, because the plaintext original stays at `<name>.sqlite`, or in a `.pre-encryption` hard link, until the swap (§ 8.6 (b)). The stores the libraries write under `.sqlite` are GeniusLocusKit's `estate.sqlite` and `<stem>.queue.sqlite`, CorpusKit's `import-shard-<stem>-s<i>.sqlite` (Swift) and `import-shard-<stem>-w<w>.sqlite` (Rust), and moot-mgr's `<uuid>.sqlite`, so every estate either writes is found; a subdirectory estate keeps its own `db.key`. A symbolic link with a candidate name is followed only to classify it: a link to a directory, a dangling link, or a link to a zero-length file refuses, where a real directory with the same name does not block. On unix the manifest is checked with `lstat` and then opened with `O_NOFOLLOW` and an inode match, so a swap between the two fails the read (on Windows, see the next row); the scan as a whole is not atomic, and an estate written into the directory after the scan and before the key is written is not seen. The scan runs as the directory's owner, who could place such a file at any time. | R-78 | `encrypted_estate_in` / `encryptedEstate(in:)`, both ports |
| On Windows the R-78 scan's manifest read goes through `read_no_follow`'s non-unix branch, a plain open with no `O_NOFOLLOW` and no identity check after the open. The `lstat` before it is the only check, so a link placed between the two calls is followed and read. That branch has never been compiled or run (see the Windows key custody row above); `make check-windows` type-checks it. | R-78 | `read_no_follow`, non-unix branch, Rust; `encrypted_estate_in` |
| Swift `writeBackupRecordFile` opens the backup record temp (§ 8.3) without `O_CLOEXEC`, so a descriptor could leak into a child started meanwhile. The record itself is never opened for writing (it is published by a link or a no-replace rename of the temp), and the header read, the key-file read and the key-file create's staged temp carry it (§ 8.2, § 9 P-6). | § 8.3 | Swift `writeBackupRecordFile` |
| The R-93 check runs in these paths today. Swift: GeniusLocusKit `EstateOpenPosture` (`resolveWithKeyOrigin`, `provideKeyWithOrigin`), PersistenceKit `SQLiteShard` (`init`, `mergeShard`) and PersistenceKit `SQLiteConnection` (`init`, `reopen`, `reopenAfterGeometrySwap`), each through `refusePreEncryptionOrphan` and whatever the classification. Rust: PersistenceKit `sqlite.rs` `create`, `merge_shard` and the row-crypto branch of `new`, each through `refuse_pre_encryption_orphan`, whatever the classification; GeniusLocusKit `estate_open_posture.rs` `resolve_file_with_key_origin`, which calls `check_pre_encryption_orphan` directly, whatever the classification. `decide_file_key` (`encryption.rs`) calls it only in its `Absent` arm, and `new` reaches `decide_file_key` for estates that are not row-encrypted, as do `apply_install_encryption_to_conn_with_backup` and `attach_with_install_key` in `encryption.rs`. The `mootx01` commands `preference`, `serve`, `db`, `install` and `upgrade` call `persistence_kit::check_pre_encryption_orphan`, whatever the classification. The maintainer tooling calls it in create mode only. The `Empty` arm gap is open: the `Empty` arm of `decide_file_key` passes straight to `new_database_key`, with no guard. Wiring it belongs to the PersistenceKit and GeniusLocusKit components, and this revision does not do it (INTERFACE caller duty 12). | R-93, § 4.1 | GeniusLocusKit `EstateOpenPosture`; PersistenceKit `SQLiteShard`, `sqlite.rs`, `encryption.rs` (`decide_file_key`); the `mootx01` commands; the maintainer tooling's `SQLiteHandle` |
| A real directory at the canonical path passes the R-93 check (T7), because an entry is there. `detectEstateFileState` classifies a real directory as `absent` (§ 4), so the check is not the refusal that names the aside, and the caller's next step decides the outcome. | R-93, § 4, § 4.1 | `checkPreEncryptionOrphan(at:)`, `check_pre_encryption_orphan`; the classifier, both ports |
| The swap (§ 5.3 step 2) clears an existing `<estate>.pre-encryption` before it hard-links the original, by § 7's removal rule: a regular file, such as an aside left by an earlier swap, is removed; a symbolic link is unlinked; a directory is left in place, so the link fails with `EEXIST` and the swap ends in S-1 with the original at the canonical path. The removal's result is not checked. A directory at a sidelined name is refused at § 5.3 step 1 before anything there is removed or moved, whether or not the original has that sibling (R-243), so no swap name ever loses a directory. An aside left by an earlier swap is the recovery file of R-93 if the canonical entry is also missing, a state no swap now produces (§ 5.3 step 3). The next swap removes a kept aside at its step 2, as S-1 says. Version 1.12.1 changes § 5.3 step 3 and the unwind (S-1), not step 2. | R-93, § 5.3, S-1 | Swift `swapIntoPlace`, Rust `swap_files_in_place` |
| A zero-length regular file at the canonical path, with an aside present, refuses (§ 4.1 step 1, ruling 1, T13). A dangling symbolic link at the canonical path, and a symbolic link to a zero-length file, with an aside present, refuse too (T6, T15), because the open would create the link's target as a new estate beside the aside. The classifier reports a zero-length regular file as `empty` (C-3), not `absent`. An open that built a new estate in that file would sit beside the aside, the case R-93 refuses. The Swift callers reach the guard whatever the classification, so they refuse it. The Rust `decide_file_key` `Empty` arm does not call the guard: that is the open gap in the row above. | R-93, § 4.1, C-3 | `checkPreEncryptionOrphan(at:)`, `check_pre_encryption_orphan`; `decide_file_key`, Rust |
| The check and the caller's create are separate calls. An aside or a canonical entry that appears or disappears between the probes and the create is not seen. The check is read-only and takes no lock, so no order between it and another process is guaranteed. | R-93, § 4.1 | `checkPreEncryptionOrphan(at:)`, `check_pre_encryption_orphan`; each caller's open path, both ports |
| On Linux a file name need not be UTF-8. The Rust recovery text is the aside path through `display()`, which replaces each byte sequence that is not UTF-8 with U+FFFD, so the name the user is told to rename may not match the file. This is accepted for the Rust port. Swift cannot name such a file, because macOS file names are UTF-8 (APFS), so the Swift builder has no non-UTF-8 case (B12 is Rust only). The gap is on Linux only. | R-93, § 4.1, ER-3 | `check_pre_encryption_orphan` recovery text (`display()`) |
| The Rust `mootx01 upgrade` does not call `migrate`. It runs its own sequence in `apps/mootx01/rust/src/commands/upgrade.rs`: it stops the daemon, calls `remove_database` on the `.encrypting` copy, then exports, verifies and swaps. M-4 does not run on that path, so a directory at `<estate>.encrypting` is seen only by the export, after the daemon has been stopped. The export refuses it as an existing destination, and nothing is deleted. The same route reaches the swap without M-4 for a directory at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm`. At the aside name the step 2 link fails. At `-wal` or `-shm` the step 1 refusal fires whether or not the original has that sibling, with the cause `could not clear {sidelined}: it is a directory` (§ 5.3 step 1, R-243). Either way the swap ends in S-1 with the original at the canonical path, and the directory and its contents are kept (§ 5.3, R-213, R-243). A stale regular file or symbolic link at a sidelined name is removed by the next swap on this route too. The Swift `mootx01 upgrade` calls `migrate` (`runEstateEncryptionMigration`, `UpgradeCommand.swift`) and has the guard. The engine check of § 5.0 is not run before that sequence. It runs inside the export, after the daemon has been stopped and the leftover copy removed. On a SQLite below the floor, or with no cipher, the Rust upgrade therefore stops the daemon and removes a leftover `.encrypting` copy before the export refuses. The daemon is restarted over the original and the estate is unchanged, but the rule of § 5.0 that a refusal changes nothing does not hold on this path. Moving the check to the head of the Rust upgrade is a code change, and this revision does not make it. | § 5 M-4, § 5 step 2, § 5.0 | `apps/mootx01/rust/src/commands/upgrade.rs` |
| First-party opens outside Swift `sqliteOpenV2` or Rust `sqlite_open_v2` do not refuse after a recorded failed `sqlite3_initialize()`, so each can open a connection that its port's entry point would refuse. Every first-party open, in every zone, production and tests, must route through its port's entry point, which other zones reach through PersistenceKit's re-export (R-261 items 1 and 2). No Rust site outside this zone is listed in § 12.1, whose two tables are empty, because every site the earlier inventory listed has routed, including the sites closed by K-649 and K-650; every Rust connection open inside EstateEncryption is routed (§ 5.0, § 7). The census finds no Swift `sqlite3_open*` call outside this zone, so § 12.2 lists none; the only `sqlite3_open*` call in EstateEncryption's Swift is the one inside `sqliteOpenV2` (§ 5.0, § 7). SQLCipher's own link tests are exempt (R-261 item 3) and are recorded in § 12.2, outside its tables. The two VaultKit Rust test fixture opens that K-672 and S-114 ordered routed go through `sqlite_open_v2`. The gate is tooling's `make check-sqlite-opens` (R-261 item 5, S-75), a ratchet over this section in both ports. It scans every git-tracked `.swift` and `.rs` file, with comments and string literals blanked, for the search patterns of § 12.1 and § 12.2 and for `sqlite3_auto_extension(`. It allows per file, as a count and never by line number: the one raw open in each entry point's own file; anything under `packages/libs/SQLCipher/`; as many opens as the § 12.1 and § 12.2 tables cite lines for that file, summed when a file is cited in more than one table; and as many registrations as § 12.3 cites for that file. It fails on an open or a registration in a file that is not cited, and on one beyond a cited file's count. A cited file holding fewer than its count is reported as slack, a warning and not a failure, so a site can be routed without editing this document; this document then closes the row, and the gate tightens with no tooling change. When § 12.1 and § 12.2 cite nothing, it admits only the entry points, SQLCipher and the § 12.3 registrations, which is R-261's strict gate. It does not see an open reached through a type alias or a function value, or one in C or Objective-C sources, and it refuses a Rust `Connection as` rename. The target exists and is run by hand; it is not yet in `test-checks`, which the ruling of 2026-10-24 adds once the gate is green. A scan for raw opens alone misses implicit initialisation: `sqlite3_auto_extension` calls `sqlite3_initialize()` itself, unrecorded, when no initialisation has run (§ 5.0), so § 12.3 records each registration with the prime that precedes it. Rust's rusqlite opens route through the entry point; they are not exempt because they are not raw FFI calls. | § 5.0, § 7, K-294, R-261, S-75 | the Swift sites in § 12.2, the Rust sites in § 12.1, the registrations in § 12.3 |

### 12.1 Unrouted Rust connection opens outside EstateEncryption

Any Rust site outside this zone that must route goes through `estate_encryption::sqlite_open_v2`,
reached through PersistenceKit's re-export `persistence_kit::sqlite_open_v2` (R-261
item 2); those sites are other zones' work, not opens inside this zone. The census
below was verified on 2026-10-25 by
`git grep -n -E 'Connection *:: *open[A-Za-z_]* *\(|\. *open_in_memory *\(|sqlite3_open[A-Za-z_0-9]* *\(' -- '*.rs' ':!packages/libs/SQLCipher'`
over the tracked files. Both tables are empty: every site the earlier inventory
listed has routed, including the AriaMcpKit sites closed by K-649 and
the PersistenceKit site closed by K-650. Every hit is accounted for
except four: the entry point's own open in
`packages/libs/EstateEncryption/rust/src/lib.rs`, a doc comment in PersistenceKit's
`rust/tests/common/mod.rs` that names an open, and the two unlisted VaultKit test
opens named above (K-672). CorpusKit,
GeniusLocusKit's `rust` and `rust/schema-migrations` crates (`glk-open-refit-typed-refusal`,
K-644), LocusKit and ObserverSink
have no row: each routes all its Rust opens. VaultKit has no row for
its production opens, which route; its two test opens are the unlisted ones named above.
PersistenceKit has no row: its opens route through `sqlite_open_v2`
(`sqlite-open-routing-step1`, R-261 step 1).
An initialisation refusal must propagate unchanged; only the inner rusqlite open
result is for the caller to map (§ 7).

| Production file | Lines | Dependency and routing owner |
|---|---|---|

Test-module and integration-test opens need the same routing. The table below is
empty: every test-module and integration-test open the earlier inventory listed, in
AriaMcpKit and `apps/mootx01`, has routed. Where a row names paths, the second column
is relative to the first column's root, and every number names an open call,
including in-memory opens, not a prose reference to one.

| Crate root | Test open files and lines |
|---|---|

### 12.2 Unrouted Swift SQLite opens outside EstateEncryption

Any Swift call outside this zone that must route goes through
`EstateEncryptionMigrator.sqliteOpenV2`, reached through PersistenceKit's re-export
(R-261 item 2); those calls are other zones' work, not opens inside this zone. The
census below was verified on 2026-10-25 by `git grep -n -E 'sqlite3_open(_v2|16)? *\(' -- '*.swift' ':!packages/libs/SQLCipher'`
over the tracked files. Both tables are empty: the two production opens and the one
test open the earlier inventory listed, all in `apps/mootx01`, have routed. Every hit
is accounted for except the call inside `sqliteOpenV2` itself. CorpusKit,
GeniusLocusKit (K-644),
LocusKit, VaultKit (including
`SQLiteReadOnly` in `MemPalaceChromaAdapter.swift`), ObserverSink
and `tools/estate-surgery` (`SQLiteHandle.init`,
`EstateSurgeryLib/SQLiteHandle.swift:21`) have no row: each
routes all its Swift opens. PersistenceKit has no row: its opens all route
through `sqliteOpenV2` (`sqlite-open-routing-step1`, R-261 step 1).
The tables count only `sqlite3_open` or `sqlite3_open_v2` calls, not a
comment or message text that names one; no first-party Swift calls `sqlite3_open16`.
The caller duties are in § 7.

SQLCipher is exempt (R-261 item 3). Its own link tests,
`packages/libs/SQLCipher/Tests/SQLCipherTests/SQLCipherLinkTests.swift` lines 25,
39 and 59, sit below EstateEncryption and open the engine directly, so they
cannot route. They are recorded here and not in the tables, and the gate skips
`packages/libs/SQLCipher/`.

| Production file | Lines | Enclosing symbol |
|---|---|---|

Test-target opens need the same routing. The table below is empty: the one test open
the earlier inventory listed, in `apps/mootx01`, has routed. Where a row names paths,
the second column is relative to the first column's root, and every number names an
open call, including `:memory:` opens.

| Package root | Test open files and lines |
|---|---|

### 12.3 Auto-extension registrations and their initialisation primes

`sqlite3_auto_extension` is a separate site class: registration calls
`sqlite3_initialize()` itself, unrecorded, when no initialisation has run, so
each registration must come after the recorded initialisation (§ 5.0). A
registration cannot be routed through an entry point. Each row records one
registration file, its registration lines and the prime that precedes each, and
the gate admits as many registrations in a file as its row cites (§ 12). These
eight are every first-party registration outside `packages/libs/SQLCipher/`,
verified on 2026-10-25 by
`git grep -n -E 'sqlite3_auto_extension *\(' -- '*.swift' '*.rs' ':!packages/libs/SQLCipher'`
over the tracked files; every hit is cited. Four are in
PersistenceKit's tests, routed by R-261 step 1 (K-422).
Four are in EstateEncryption's own tests: the entry-point owner's tests of the
auto-extension hazard (sqlite-init-once; K-651, S-75). All
eight are primed. Each prime runs on the registration's own code path, before
it, and was read from the code, not from its comments.
Paths are relative to `packages/`.

| Registration file | `sqlite3_auto_extension` lines | Primed | Preceding initialisation prime |
|---|---|---|---|
| `kits/PersistenceKit/rust/tests/sqlcipher_key_form_tests.rs` | 172 | Yes | Lines 169–171: `persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())`, with both results required (`expect`) before registration. |
| `kits/PersistenceKit/rust/tests/keyed_open_cipher_check_tests.rs` | 144 | Yes | Lines 141–143, inside the same `Once` closure: the same routed in-memory open, with both results required before registration. |
| `kits/PersistenceKit/Tests/PersistenceKitSQLiteTests/SQLCipherKeyFailureTests.swift` | 44 | Yes | Line 43: reads `EstateEncryptionMigrator.sqliteInitializeResult` before registration. The read records the initialisation; it does not assert `SQLITE_OK`. |
| `kits/PersistenceKit/Tests/PersistenceKitSQLiteTests/KeyedOpenCipherCheckTests.swift` | 332 | Yes | Line 331: the same read of `EstateEncryptionMigrator.sqliteInitializeResult`, with no assertion of `SQLITE_OK`. |
| `libs/EstateEncryption/Tests/EstateEncryptionTests/CipherKeyingFailureTests.swift` | 84, 123 | Yes, both | Lines 83 and 122, in `withKeyPragmaDenied` and `withCipherStatusPragmaDenied`: `liveInitialisationFirst()` (lines 69–73) reads `Migrator.sqliteInitializeResult` (`EstateEncryptionMigrator`) and `#require`s `SQLITE_OK`, so a failed initialisation fails the test before anything is registered. |
| `libs/EstateEncryption/rust/src/cipher_status_tests/keying_error_codes.rs` | 110, 171 | Yes, both | Lines 108–109 and 169–170, in `KeyPragmaDenial::install` and `CipherStatusDenial::install`: `live_initialisation_first()` (lines 78–85) asserts that `sqlite_initialize_result()` is `SQLITE_OK`, and `assert_initialisation_recorded()` (lines 93–98) asserts that `SQLITE_INITIALIZE_RESULT` holds a recorded result, both before registration. |

The inventory searched every tracked `.swift` and `.rs` file. PersistenceKit and
EstateEncryption have no registration in their `Sources` or `rust/src`
production code; `rust/src/cipher_status_tests.rs` is a `#[cfg(test)]` module, a thin parent
of the submodules under `rust/src/cipher_status_tests/`; the registrations are in its
`keying_error_codes` submodule.
The doc-comment mention in `kits/PersistenceKit/rust/tests/keyed_open_cipher_check_tests.rs:27`
and the comments at `libs/EstateEncryption/rust/src/cipher_status_tests/keying_error_codes.rs:22`,
`:27` and `:89` and `libs/EstateEncryption/Tests/EstateEncryptionTests/CipherKeyingFailureTests.swift:65`
are not registration sites.


---
