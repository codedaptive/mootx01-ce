# ESTATEENCRYPTION changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ESTATEENCRYPTION_INTERFACE.md on 2026-11-11

### 2.1.1 -- 2026-11-08

Version follows SPEC 2.1.1 (R-2: one version per kit). Patch. Changelog name `ee-r335-steps`. The SPEC's § 10 names the in-zone migration lifecycle tests (Swift `MigrationLifecycleTests` and its Rust twins). No API change.

### 2.1.0 -- 2026-11-05

Version follows SPEC 2.1.0. Minor. Changelog name `test-migration-audit-custody-trait`. The opt-in Swift package trait `HarnessKeyfile`, twin of Rust `harness-keyfile`, defines `MOOTX01_HARNESS_KEYFILE` on both EstateEncryption and EstateEncryptionTests. The default trait set is empty and the default build is unchanged. R-211/H-1 holds: no shipping target or in-repo dependent enables it. The flagged run uses the 14 `[./]` suite filters documented above to select the fenced tests without repeating the default lane. No test name, body or assertion changed; no public API changed.

### 2.0.0 -- 2026-10-29
Version follows SPEC 2.0.0. A MAJOR, changelog name `estateenc-close-error-parity` (Orc-Moot #3274 (2); class ruled by Orc-Moot #3489): the backup record is never written in place. The class is MAJOR because accepted behaviour is removed (VERSIONING § 3.3): a backup folder that cannot hold a hard link, which could receive a record before this change, is now refused unless it can take a no-replace rename; the same class as K-772. The backup record write's unix exclusive-create fallback is removed in both ports. Where the hard link fails with `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`, the staged temp is published by a no-replace rename (`renamex_np` with `RENAME_EXCL` on macOS and iOS, both ports; `renameat2` with `RENAME_NOREPLACE` on Linux, Rust only). A backup folder that supports neither is refused with the existing `installKeyUnavailable` / `InstallKeyUnavailable` at the record path and the pinned detail `the key backup folder can hold neither a hard link nor a no-replace rename, which the atomic backup write needs: <os>`, byte-identical between the ports; nothing is written at the record name. Windows is unchanged. Every staging temp on a write path (key create, backup record, repair) reports a `close(2)` error as that step's failure in both ports. A pinned phrase rather than a new error case, so public signatures, error cases, enum variants and compile conditions are unchanged; the MAJOR class comes from the removed behaviour, not from the surface. Updated the create signature comments in both ports, the create row of the concordance, the custody behaviour text (the backup refusal, what it means for create, load and repair, and close parity) and caller duty 4's backup sentence. Rework within the same request: the custody behaviour text now states that the first error wins in a staging, and that a backup record write finding all eight temp names taken is `installKeyExists` naming the record in both ports (as before this request; SPEC § 8.3). The close step and the temp suffix are internal test seams (Rust `stage_temp_with`, `create_backup_temp_with`; Swift `fillTemp(_:_:close:)`, `tempSuffix`), not public API; no public signature changes. The custody behaviour text and caller duty 4 now separate a record write that fails before the record is published (no record; later loads retry and report the failure) from one that fails after it (the temp's unlink or the folder fsync; the complete record stays and a later load returns the key file). Both now limit the retry to a failure before the publish that leaves the record name absent, and state that a link or rename finding an entry at the record name keeps it untouched for a later load to read like any record.

Class correction (K-772, Orc-Moot #3489): 1.20.6 is MAJOR, not the PATCH its entry below records. Its key-file refusal removed accepted behaviour: under 1.20.4 key files were written in directories without hard-link support, and the SPEC never excluded them (VERSIONING § 3.3). The 1.20.6 entry is kept unchanged as history.

### 1.20.6 -- 2026-10-29
Version follows SPEC 1.20.6. A PATCH, changelog name `estateenc-key-write-atomic rework 1` (Orc-Moot #3274): a key file is never written non-atomically. The key-file create's in-place fallback on unix is removed in both ports. A key directory that cannot hold a hard link (on unix `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`; in the Rust port on Windows, a hard link reported unsupported) is refused with the existing `installKeyUnavailable` / `InstallKeyUnavailable` at the key path and the pinned detail `the key directory cannot hold a hard link, which the atomic key write needs: <os>`; the temp is removed and nothing is written at the key path. A pinned phrase rather than a new error case, so public signatures, error cases, enum variants and compile conditions are unchanged. Updated the key-file create summary (the exception becomes the refusal, with its phrase under `installKeyUnavailable`) and caller duty 4's short-file sentence. The backup record's own fallback is unchanged (SPEC § 8.3).

### 1.20.5 -- 2026-10-28
Version follows SPEC 1.20.5. A PATCH, changelog name `estateenc-key-write-atomic` (Orc-Moot #3063): the key-file create is now a staged `0600` temp published with no replace by a hard link, atomic except on unix where links are unsupported and the create falls back to an in-place exclusive create, the one non-atomic case. Each step keeps an existing error case (`installKeyUnavailable` with `create dir: <os>` or `create: <os>`, `installKeyExists`, `installKeyPathOccupied`; SPEC § 8.2), a `close(2)` failure of the temp or the fallback file is a failure of that step in both ports, temp removal on failure is best effort, and a `.db.key.create-*` left by a crash or a failed unlink is reported by removal as `installKeyDirectoryInUse`. Public signatures, error cases, enum variants, caller duties and compile conditions are unchanged; the internal seams `create_key_file_with` and `createKeyFile(_:inDirectory:fill:publish:)` are not public API. Updated the repair summary, the repair Recreated wording and caller duty 4's short-file sentence. Goal 2 of the request found no sentence calling install-key custody Rust-only; Swift product custody (PersistenceKit's `KeychainKeyStore`) is already stated, so no custody text changed.

### 1.20.4 -- 2026-10-25
Version follows SPEC 1.20.4. A PATCH clarifying a historical reference. Public signatures, error cases, enum variants, caller duties, compile conditions and the API body are unchanged.

### 1.20.3 -- 2026-10-25
Version follows SPEC 1.20.3. Clarified routing wording in a historical changelog entry; no API or technical requirements changed.

### 1.20.2 -- 2026-10-25
Version follows SPEC 1.20.2. A PATCH with no API change, changelog name `ee-public-doc-references`. Metadata and changelog only: team role names, branch names and workflow-stage wording are removed from this document, and its historical entries are reworded to match, keeping every ruling, finding and version id. No public signature, error case, enum variant, caller duty or compile condition changed, and the API body is unchanged.

### 1.20.1 -- 2026-10-25
Version follows SPEC 1.20.1. A PATCH with no API change, changelog name `ee-k656-rows` (S-121, K-649, K-650, K-672, S-114). Metadata and changelog only. The SPEC's § 12 inventory is synchronized with the tree: the closed AriaMcpKit, PersistenceKit and `apps/mootx01` rows are removed, and two unrouted VaultKit test opens are named as unlisted and not exempt. This document carries no § 12 count, so only its version and this entry change. No public signature, error case, enum variant, caller duty or compile condition changed, and the API body is unchanged.

### 1.20.0 -- 2026-10-25
Version follows SPEC 1.20.0. A MINOR bump for a new opt-in public surface: the Rust feature `test-init-seam`, off by default and for `[dev-dependencies]` only. Changelog name `test-init-seam` (S-84, K-625, closes K-615). Enabled, it makes `SqliteInitializeOverride` (`new`, `result`, `initialiser_runs`) and `with_sqlite_initialize_override` public at the crate root, the seam that `cfg(test)` already compiled for the unit tests. `sqlite_open_v2` still reads the production recorded result first; the seam's result replaces only the refusal decision, and a non-`SQLITE_OK` result returns `SqliteInitializeFailed { rc }` before any open. The override is thread-local to the calling thread and is not inherited by spawned threads (Swift's `@TaskLocal` is inherited by child tasks; that is the port difference). A drop guard restores the previous override on return, on panic unwind and on nesting; the process record is never reset. Without the feature no override name exists and `sqlite_open_v2` reads no override. A build with the feature and debug assertions off fails to compile with a `compile_error!` naming the feature. The DQS configuration override stays unit-test-only and is not exposed. The Swift port adds no public symbol; its seam stays internal. Caller duty 18 distinguishes the dev-dependency caller policy from the exact feature-enabled/debug-assertions-disabled compile guard, which checks neither dependency sections nor profile names, and states the scoped, thread-local replacement of the refusal decision, including `SQLITE_OK` permitting an open despite a recorded failure. This correction is part of the same unmerged 1.20.0 feature change. SPEC is 1.20.0, AGENTS 0.33.0.

### 1.19.1 -- 2026-10-25
Version follows SPEC 1.19.1. A PATCH with no API change, changelog name `ee-section12-rows` (S-75, K-634, K-644, K-651). The SPEC's § 12 inventories of other zones' unrouted SQLite opens are regenerated, with the rows for routed sites closed; § 12 describes the deployed `make check-sqlite-opens` ratchet; § 12.3 records every first-party `sqlite3_auto_extension` registration, this zone's four test registrations included, each with its initialisation prime. No text of this document other than its version and this entry changed.

### 1.19.0 -- 2026-10-25
Version follows SPEC 1.19.0. A MINOR bump from 1.18.0, changelog name `ee-open-dqs-off` (S-74, K-595). No public signature, error case or enum variant changes. `sqliteOpenV2` and `sqlite_open_v2` now turn off double-quoted string literals for DML and DDL on every successful open, after the open and before the connection is returned (SPEC § 5.0, § 7). A configuration failure closes the connection and returns no handle: Swift the failed call's non-OK code, or `SQLITE_ERROR` for a setting still reads enabled, Rust the inner `rusqlite::Error::SqliteFailure`. An initialisation refusal configures and closes nothing. The Swift call goes through the package-private C shim `ee_sqlite_disable_dqs`, in the target `EstateEncryptionSQLiteConfig`, which is not a product and adds no application-facing API (Compile conditions). The raw-helper behaviour and the concordance gain the DQS step. Caller duty 17 is new. Stored DDL that depends on a double-quoted string literal may refuse on replay; the guard is not relaxed.

### 1.18.0 -- 2026-10-24
Version follows SPEC 1.18.0. A MINOR bump from 1.17.3, sitting on `ee-spec12-regenerate`, because the public surface gains one call in each port: `readInstallKey(inDirectory:)` (Swift, fenced by `MOOTX01_HARNESS_KEYFILE`) and `read_install_key(directory)` (Rust, unfenced), returning the key bytes (ruling R-266, changelog name `recover-ee-read-install-key`). The call reads `db.key` only. It takes no backup, creates no key, restores nothing from a backup, and never reads, writes or creates a backup folder or record or a directory; it never follows a link at the key path (SPEC § 8.5). A good key returns its bytes whether or not the backup exists, matches or is usable. With a good key and an absent backup, load writes a backup record and the read does not. No `MigrationError` case was added and no existing case or signature changed: the states reuse `installKeyUnavailable` (`the key file is absent`, `the key file cannot be read: <os>`, `inspect: <os>`), `installKeyMalformed` and `installKeyPathOccupied` (SPEC § 8.7, ER-2). The symbol is added to the Swift fence list (H-1) and to the Rust product custody list (H-2), and to the compile-condition and port-concordance tables. Caller duty 2 names the read as the non-writing call for a read that does not open the estate. Caller duty 8 records that PersistenceKit Swift does not call `readInstallKey` (its custody is the Keychain), and that PersistenceKit Rust will re-export `read_install_key` on the R-34 pattern as a later request. No production code in this zone calls it yet.

### 1.17.3 -- 2026-10-24
Version follows SPEC 1.17.3. A PATCH with no API change: the SPEC's § 12 inventories of other zones' unrouted SQLite opens are regenerated from the tree (PersistenceKit rows removed, counts and lines corrected). Changelog name `ee-spec12-regenerate`.

### 1.17.2 -- 2026-10-24
Version follows SPEC 1.17.2. A PATCH with no API change: the SPEC's § 12 citation of GeniusLocusKit `tests/finisher_wal_bound_tests.rs` moves from line 101 to line 102. Changelog name `ee-glk-citation`.

### 1.17.1 -- 2026-10-24
Version follows SPEC 1.17.1. A PATCH with no API change: the Rust integration tests are one test program, so the fixture-regeneration and `make test-convert-cli` commands name `--test main <file>::` (SPEC 1.17.1). Changelog name `test-migration-EstateEncryption`.

### 1.17.0 -- 2026-10-23
Version follows SPEC 1.17.0. A MINOR bump for the public entry points `sqliteOpenV2` (Swift) and `sqlite_open_v2` (Rust), and `MigrationError` cases `sqliteInitializeFailed(rc:)` / `SqliteInitializeFailed { rc: i32 }` (SPEC § 5.0, § 6, § 7; K-294). Changelog name `sqlite-init-once`. Both ports record the first `sqlite3_initialize()` rc once per process and read it before every routed open, refusing before any handle or connection is made when it is not `SQLITE_OK`; every later routed open is refused until the process restarts. The pinned text names the Swift entry point in both ports, byte-identical by rule (SPEC § 6). Rust's signature returns `MigrationResult<rusqlite::Result<Connection>>`: accepted initialisation returns the rusqlite open result unchanged inside outer `Ok` for the caller to map; the outer refusal propagates unchanged. The linked-engine check, raw open and encrypted-estate manifest scan all propagate it unchanged in both ports. Every Rust connection open in the zone, including tests and `rust/examples/digest.rs`, routes through `sqlite_open_v2`. rusqlite 0.31 does not assert the initialisation rc on SQLite 3.7.0 and later, which is why the Rust entry point exists (SPEC § 9 P-10). The internal test seams and seven T1 to T7 twin tests are described in SPEC § 10; non-zone first-party routing sites and dependency or PersistenceKit re-export decisions for their owning zones and the coordinator are in SPEC § 12 (Rust § 12.1, Swift § 12.2). The `relates_to` entry names the SPEC by bare filename, so the published copy names no private path. Caller duty 16 names both cases, unchanged propagation, no connection to close and no retry before restart. No existing public signature or error case changed. SPEC/INTERFACE stay 1.17.0, AGENTS 0.30.0. Lane totals: Swift 261 default / 384 flagged; Rust 477 default / 482 harness-keyfile. Changelog name `cipher-check-followups` (K-392), folded into this version: Rust `cipher_status_tests` take the snake_case names of their Swift twins, the Swift twins of the two formerly Rust-only tests are added, and V10, a denied `PRAGMA cipher_status` with `key` allowed, is tested in both ports. Each cipher-status file has 12 tests with no one-sided test. No public signature changed in this follow-up.

### 1.16.0 -- 2026-10-22
Version follows SPEC 1.16.0. A MINOR bump, because `openRaw`, `open_raw` and the export refuse an estate whose cipher is not active after keying, with a new `MigrationError` case: `cipherInactive(schema:)` (Swift) and `CipherInactive { schema }` (Rust) (SPEC § 5.0, § 6, K-333, R-245). Changelog name `keyed-open-cipher-check`. Ruling R-245 closes K-333 and K-334: the vendored SQLCipher stays unedited, and the check stays after any SQLCipher upgrade. Two public functions are added, `requireCipherActive(_:schema:)` and `require_cipher_active(conn, schema)`, for callers that key their own connections. No existing public signature changed. The keying detail for a SQLite error is SQLite's message with `; rc=<primary> extended=<extended>` appended (K-334, SPEC ER-1). In Rust, that detail replaces the fixed text `keying failed`, except for a non-SQLite error. Caller duty 14 names the new case in both ports. The SPEC moves to 1.16.0, and the AGENTS moves to 0.29.0 with it.

### 1.15.0 -- 2026-10-22
Version follows SPEC 1.15.0. A MINOR bump, because `migrate` gains a refusal: a directory at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` is refused with `encryptingPathIsDirectory` (Swift) and `EncryptingPathIsDirectory` (Rust), in the five-name order and before the daemon is queried (SPEC § 5 M-4, R-213). Changelog name `ee-swap-no-directory-delete`. The public reporting swap, `swapInEncryptedCopyReporting` and `swap_in_encrypted_copy_reporting`, no longer deletes a directory at a swap name: it ends in `swapFailed` with the original at the canonical path and the directory kept (SPEC § 5.3, S-1). A caller that relied on the Swift swap removing that directory must now handle `swapFailed`. No public signature changed and no error case added. The `encryptingPathIsDirectory` comments and the two `migrate` refusal paragraphs name the five names. Ruling R-243 sets the order of SPEC § 5.3 step 1: for `-wal` and then `-shm`, the swap clears the sidelined name before it probes the original's sibling, so the rule holds whether or not the original has that sibling. A directory at `<estate>.pre-encryption-wal` or `-shm` ends the swap in `swapFailed` with the detail exactly `could not clear {sidelined}: it is a directory`, the same bytes in both ports and no OS error text, which replaces `could not set aside {sibling}: File exists (os error 17)`. A regular file or symbolic link there is unlinked, never followed. A directory at the original's own `-wal` or `-shm` is a sibling: it is moved, handed to the trash seam and reported in `siblings`, and never removed. The Rust `mootx01 upgrade` route through PersistenceKit reaches the swap without M-4, so step 1 is the refusal there. The `swapFailed` / `SwapFailed` comments and the two reporting-swap paragraphs state this. K-265 is closed (R-213, R-243), and K-268 items 1 and 2 are applied in the SPEC.

### 1.14.0 -- 2026-10-22

Version follows SPEC 1.14.0. A MINOR bump. Changelog name `install-key-repair`. Ruling R-237 (security review Finding 1; K-2, R-79): `repair_install_key` / `repairInstallKey` refuses a regular `db.key` it cannot read, with `InstallKeyUnavailable` at the key path and the key-file phrase `the key file cannot be read: <os>` (SPEC § 8.7), and writes nothing: the file's bytes, mode and inode are unchanged, because it may hold a valid key different from the backup's. Repair replaces only a regular `db.key` of the wrong length; an absent file is recreated, an equal file is left, a readable differing key is refused, and load (K-6) is unchanged. No public signature changed and no error case was added. Updated: the `installKeyExists` note, both signature comments, both behaviour paragraphs (Swift and Rust), the port-concordance rows for load and repair, caller duty 4 (the K-2 repair exception) and caller duty 15, which no longer says that no consumer calls repair: PersistenceKit re-exports the Rust call and `mootx01`'s `provide_install_key` is its first caller, calling repair when load reports `RestoredFromBackup`; repair replaces only a readable regular `db.key` of the wrong length and refuses an unreadable file, and `mootx01` reports that refusal without a preliminary key-file read. The call has not been released, and no consumer has to change, so the bump is MINOR (VERSIONING § 1.4; R-231 and R-204 precedent).

### 1.13.0 -- 2026-10-22
Version follows SPEC 1.13.0. A MINOR bump. Changelog name `ee-swap-unwind-parity`. The Swift `swapIntoPlace` now runs the S-1 unwind, and its `swapFailed` detail takes the S-1 form, naming the kept paths, as the Rust port's does. The `swapFailed` comment no longer says Swift's unwind lacks kept paths. The Swift swap's `SwapOps` seam is internal and is not part of this interface. Ruling R-211 is cited in "Compile conditions", beside K-8, H-1 and H-2. K-263 and K-264 are closed. The heading date of 1.12.1 is corrected to 2026-10-22. No public signature changed, no error case added, no caller change.

### 1.12.1 -- 2026-10-22
Version follows SPEC 1.12.1. A PATCH bump. Changelog name `ee-swap-in-place`. The `swapFailed` / `SwapFailed` detail is now specified (SPEC S-1): the cause alone when the unwind completed; otherwise `{cause}; the unwind did not complete: {failures}; kept on disk: {paths}`, with the failed steps and the kept paths in the form S-1 gives. The Rust port's swap step 3 is one `std::fs::rename` on every platform, and the canonical entry is never removed first; the Windows removal is gone, and no test runs on Windows. The Rust unwind attempts every sibling move-back and every removal of the encrypted copy and its `-wal`, `-shm` and `-journal`, even after an earlier one failed, and removes the aside link only when all of those succeeded. When a step fails, the aside link is kept (when step 2 made it and the unwind did not remove it) first, then each sidelined sibling not moved back, in move order, and the detail names the kept paths, or `none` when neither is left; an encrypted copy that cannot be removed is named in the failures, not in the kept list. The Swift port's swap is not changed in this version: its step 3 has no removal to drop, its unwind still discards restore and removal errors, and its detail does not name kept paths (SPEC S-1, § 12). No signature changes, no error case added, no caller change. Cites ruling R-211, which registers the Swift install-key harness fence beside K-8, H-1 and H-2 (no code change).

### 1.12.0 -- 2026-10-21
Version follows SPEC 1.12.0. A MINOR bump. Changelog name `install-key-repair`. Adds `repair_install_key(directory, &backup, key)` / `repairInstallKey(_:inDirectory:backup:)` and `InstallKeyRepair` (Replaced / Recreated / Unchanged) under ruling R-79 and ruling R-200. Records the matching-backup requirement, refusal of a valid differing key or a non-regular entry, `0600` replacement by a rename over `db.key` and its residuals, no new error variants, and the second K-2 exception in the caller duties. Platform rule (SPEC § 8.6b): the rename is atomic on POSIX by construction and proved by no test; the Rust directory fsync is unix only; Windows publishes with `std::fs::rename` and no test exercises it. Best-effort temp cleanup: the unlink result is ignored, the error returned is the one that stopped repair, and a leftover temp is a crash residual refused by removal under ruling R-45. Both ports gained an internal publish seam (Rust `repair_install_key_with`, Swift `publish:` overload), not public API. Adds two failure-path tests: Rust `repair_failure_after_staging_removes_the_temp_and_keeps_db_key` and Swift `repairFailureAfterStagingRemovesTempAndKeepsKeyFile`. Guarantees are classified by construction or by test in SPEC § 8.6b; no test proves atomicity or that the temp is never wider than `0600`. The `installKeyExists` message is unchanged and does not contradict repair. Swift file repair shares the existing K-8 / H-1 / H-2 fence; Swift product custody is the Keychain and has no unusable-file state. Updates concordance and compile conditions; no consumer calls repair yet, PersistenceKit re-exports it next under ruling R-34, and `mootx01` is the first caller. A key minted before a failed manifest write is kept and reused on retry, not discarded (ruling R-200).

### 1.11.3 -- 2026-10-20
Version follows SPEC 1.11.3 (R-2). A PATCH bump. Changelog name `ee-spec-custody-path`. No surface changed and the text is unchanged: the SPEC's § 12 consumer row now names every production Rust caller of the custody.

### 1.11.2 -- 2026-10-20
Version follows SPEC 1.11.2 (R-2). A PATCH bump. Changelog name `ee-spec-custody-path`. No surface changed and the text is unchanged: the SPEC's § 3 and § 12 consumer rows for `moot-mgr` were corrected, and this document names no `moot-mgr` dependency.

### 1.11.0 -- 2026-10-19
Version follows SPEC 1.11.0. A MINOR bump: a requirement tightens. The R-93 guard's canonical probe follows symbolic links (`stat` in Swift, `std::fs::metadata` in Rust), so a dangling symbolic link at the canonical path, and a symbolic link to a zero-length file, now refuse when the aside is present (T6, T15). A link to a non-empty regular file and a symbolic loop pass. The aside builder joins a relative path to the current directory first in both ports, so the recovery text names an absolute path. The refusal text and the error are unchanged. No public signature changed.

### 1.10.1 -- 2026-10-19
Version follows SPEC 1.10.3. A PATCH bump. The `convert` tools (the Rust example `convert` and the Swift executable `EstateEncryptionConvert`) remove the destination the export created when the count after a successful export fails, then exit 1 with the error's text on stderr. The removal is `remove_database` and `removeDatabase(at:)`, which take the destination and its `-wal`, `-shm` and `-journal`, never a directory and never through a link. The source is not touched, and an export failure is unchanged. No public signature changed; the two rows of the example table are updated.

### 1.10.0 -- 2026-10-19
Version follows SPEC 1.10.0. A MINOR bump. The export gains the ROWID PASS, step name
`rowid`, between `sqlcipher_export()` and DETACH, in `exportEncryptedCopy` and
`export_encrypted_copy`. It rewrites each keyless, index-less rowid table of the copy
with its source rowids (SPEC § 5.1 step 8, § 10.1). A failure is `sqlite(step:
"rowid", ...)`, and step 9 removes the destination. The rowid step carries the two details of A2 and A3 (the rewritten-rows mismatch, and SQLite's message for a constraint error), and the pass runs with `ignore_check_constraints` ON and restores the prior value on every path (A1; SPEC § 5.1 step 8, § 6). No public signature changes. The
Clone prose of the Swift and Rust sections describes the step.

### 1.9.0 -- 2026-10-19
Version follows SPEC 1.9.0. A MINOR bump. `checkPreEncryptionOrphan(at:)` / `check_pre_encryption_orphan` now refuse a zero-length regular file at the canonical path when the aside is present, as they refuse a missing canonical path (SPEC § 4.1, T13). A symbolic link to a zero-length file still passes (T15). The aside is built by a guard-only builder in each port, not from `url.standardizedFileURL` (Swift) or the private `sibling` (Rust): a `.` component is dropped in both ports, and a `..` is kept as written (SPEC § 4.1, B1 to B12). The public signatures, the `preEncryptionOrphan` / `PreEncryptionOrphan` case and its message are unchanged. Caller duty 12 now covers the `empty` classification and records the callers that run the check today. No existing signature or case changes; a consumer that relied on a zero-length canonical file passing the check is affected, because it is refused now.

### 1.8.0 -- 2026-10-18
Version follows SPEC 1.8.0. A MINOR bump. `createInstallKey` / `create_install_key`
(and the K-5 load that writes a missing record) publish the backup record by a hard
link and, when the link fails with `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`, by an
exclusive create at the record's name, mode `0600` (Rust: unix only). An entry already
at the name is refused as `installKeyExists` and never replaced, and a failure after
the create removes the record that call created (SPEC § 8.3). The statement in the
1.7.0 entry that a filesystem without hard links fails the record write is superseded
by SPEC § 8.3. `removeInstallKey` / `remove_install_key` inspects each staging-temp
name in its check phase and refuses, with nothing deleted, a name that holds anything
but a regular file (SPEC § 8.6a, step 3). `platformDefault()` / `platform_default()`
escape each scalar of the display escape set in the relative-HOME detail as
`\u{lowercase hex}` (SPEC § 8.7). No signature changes; no requirement is removed.

### 1.7.1 -- 2026-10-18
Version follows SPEC 1.7.1. A PATCH bump. `removeInstallKey` / `remove_install_key`
also deletes this directory's staging temps in the backup folder, by exact name. The
folder is listed for them as a check, before anything is deleted, so a folder that
cannot be listed refuses with the key file and the record still in place (SPEC § 8.6a,
step 3). After the key file and the record, each listed temp is deleted (SPEC § 8.6a,
step 5); an absent folder is success and nothing is created. The relative-HOME detail escapes each control scalar as
`\u{hex}` in both ports (SPEC § 8.7). The create text states the folder check order,
and that a record write which fails after the key file leaves the key file until the
folder can hold the record (SPEC § 8.3, § 8.6). No signature changes; no requirement
is removed.

### 1.7.0 -- 2026-10-18
Version follows SPEC 1.7.0. A MINOR bump. `platformDefault()` (Swift) and
`platform_default()` (Rust, non-Windows builds) now refuse a HOME that is not an
absolute path with `installKeyUnavailable`; no public signature changes. The backup
record is published as a temp file and a hard link that fails on an existing entry
(SPEC § 8.3); the record write is internal. The swap forms named in the 0.10.0 and
1.0.0 entries are not in the library; `swapInEncryptedCopyReporting` and
`swap_in_encrypted_copy_reporting` are the current forms.

### 1.6.1 -- 2026-10-18
Version follows SPEC 1.6.1. A PATCH bump: no signature changes. The value of the
Rust constant `SQLITE_VERSION_FLOOR` changes from `3_039_004` to `3_053_001`
because the Rust port links the vendored SQLCipher 4.16.0 on SQLite 3.53.1, the
engine Swift links (R-100, R-101). The two floors are equal and stay two
constants, one named place per port. The Engine floor doc comment, the F3 text of
the error section, the engine-change paragraph and the concordance row are
updated to match. The 1.6.0 and earlier entries are unchanged and record the
state as of their versions.

### 1.6.0 -- 2026-10-18
Version follows SPEC 1.6.0. A MINOR bump: adds the Swift `EstateEncryptionConvert`
executable (`Examples/EstateEncryptionConvert`), the twin of the Rust `convert`
example, with `convert --verify <db> <key-hex>`. The concordance row for the
converter names both ports. No function signature changes. `digest` stays
Rust-only (SPEC § 10.1).

### 1.5.0 -- 2026-10-18
Version follows SPEC 1.5.0. A MINOR bump: the engine check of SPEC § 5.0 runs first
in `migrate`, `exportEncryptedCopy` / `export_encrypted_copy` and
`verifyEncryptedCopy` / `verify_encrypted_copy`. `MigrationError` gains
`sqliteVersionBelowFloor(linked:floor:)` / `SqliteVersionBelowFloor { linked, floor }`
and `cipherNotLinked` / `CipherNotLinked`. Both ports gain a public floor
(`sqliteVersionFloor`, `SQLITE_VERSION_FLOOR`) and internal checks, documented in the
Engine floor subsections. No existing signature changes. The Clone and Verification
sections, the migrate step lists and the Swap and migration text are updated to match.
Caller duty 14 is new; the concordance gains the two cases, the floor and the check.

### 1.4.0 -- 2026-10-18
Version follows SPEC 1.4.0. A MINOR bump: `migrate` refuses a directory at
`<estate>.encrypting` or `<estate>.encrypting-journal` before it removes or stops
anything (SPEC § 5 M-4). `MigrationError` gains `encryptingPathIsDirectory` (Swift)
and `EncryptingPathIsDirectory` (Rust), and `removeDatabase(at:)` / `remove_database`
leave directories in place (Swift changed; Rust already removed only files). No
existing signature changes. Caller duty 13 is new; the concordance gains the case
and a `removeDatabase` row.

### 1.3.0 -- 2026-10-18
Version follows SPEC 1.3.0. A MINOR bump: `checkPreEncryptionOrphan(at:)` (Swift) and
`check_pre_encryption_orphan` (Rust) are public in both ports and compiled in every build.
`MigrationError` gains the `preEncryptionOrphan` / `PreEncryptionOrphan` case. No existing
signature or case changes. Caller duty 12 is new, and the concordance and compile-condition
rows are added. A consumer that matches `MigrationError` exhaustively must handle the new case. The Swift aside is built from the standardized URL's last component, so a canonical path given with a trailing `/.` or `/` refuses (T12); the signatures are unchanged. (Since 1.9.0 both ports build the aside with the guard-only builder; see the 1.9.0 entry.)

### 1.2.0 -- 2026-10-18
Version follows SPEC 1.2.0. A MINOR bump: `encryptedEstate(in:)` (Swift) and `encrypted_estate_in`
(Rust) are public in both ports and compiled in every build. No existing signature or error case
changes. Caller duty 11 is new.

### 1.1.0 -- 2026-10-18
Version follows SPEC 1.1.0. A MINOR bump: `exportEncryptedCopy` and `export_encrypted_copy`
gain refusals (a destination that is the source database or a sibling of it, a destination
family where anything exists or cannot be checked, and a create that fails), a failed export
removes less than it did, and `removeDatabase` removes one more sibling. No existing signature or
error case changes: the refusals throw the existing `sqlite` case with step `attach`. No key or path text
reaches any of the new details.

- Swift `removeDatabase(at:)` and Rust `remove_database(path)` also remove the `-journal`
  sibling now, beside the file, `-wal` and `-shm`, best effort. Every caller removes a
  database copy the code owns (migrate's stale `<estate>.encrypting` copy, a copy under
  verification, a copy being swapped), so the journal belongs with it. The signatures are
  unchanged.
- Swift `exportEncryptedCopy` and Rust `export_encrypted_copy` refuse a destination that is the
  source database or one of the source's `-wal`, `-shm` or `-journal` siblings (`the destination
  is the source database`), and a destination family where anything exists, including a dangling
  symbolic link (`the destination already exists`). A family entry that cannot be checked is
  refused with `the destination could not be checked`. The destination is created exclusively,
  and a create that fails is refused with `the destination could not be created`. Right after
  the create, a new file that has the device and inode of the source or of its `-wal`, `-shm`
  or `-journal` (a case variant of an absent sibling on a case-insensitive volume) is removed
  and refused with `the destination is the source database` (SPEC § 5.1 steps 4, 5 and 7).
- A failed export removes only the destination and each of `-wal`, `-shm` and `-journal` that
  was absent when its own create ran (SPEC § 5.1 step 9). It no longer removes a file it did not
  create.
- Rust: a destination path holding a NUL is not created at step 7, so SQLite's ATTACH error
  remains the failure, now at step 8, after the source is opened (step 6) and checkpointed.

### 1.0.4 -- 2026-10-18
Version follows SPEC 1.0.4. A PATCH bump: documents and tests only. No public
library signature, library error case or library behaviour change.

The create refusal keeps its fields and message (`installKeyMissingForEncryptedEstate`).
It refuses over an encrypted `estate.json`, or over a top-level database whose
name ends in `.sqlite` and classifies `ciphertext`. A name ending in `.sqlite3`
or `.db`, including a `Thumbs.db`, does not refuse (SPEC § 8.6 step 3, § 8.7,
§ 12, R-78).

### 1.0.3 -- 2026-10-18
Version follows SPEC 1.0.3. A PATCH bump: no public library signature, library
error case or library behaviour change. The `convert` example's key refusal and
exit codes are described in the example table above. The example is a
conformance tool, not library API, so no concordance row changes.

### 1.0.1 -- 2026-10-18
Version follows SPEC 1.0.1. A PATCH bump: no public signature change, no new or
removed error case, and no observable behaviour change. The two key-hex helpers
are not public API (Swift `rawKeyLiteral(forKeyHex:)` is `internal`, Rust
`raw_key_literal` is `pub(crate)`), so neither has a concordance row and no
caller can name them.

Documented behaviour, no code change to a public symbol:
- Swift `openRaw` accepts a `keyHex` of exactly 64 ASCII hex digits, in either
  case, and refuses any other text with `sqlite(step: "keying", detail: "the key
  is not a 32-byte raw key")` before the open. The check is on the UTF-8 bytes,
  so a fullwidth digit or a digit followed by a combining mark is refused.
  Rust `open_raw` takes raw key bytes, not hex; it passes `key_hex(key)` through
  `raw_key_literal` and refuses a key that is not 32 bytes with the same
  `keying` error and the same fixed detail, before the open. The detail is fixed
  and never carries the key (SPEC § 6, ER-1).
- The `PRAGMA key` of both open forms and the `ATTACH ... KEY` of both export
  forms carry the literal that the one key-hex helper of each port builds. The
  wording that said "64 hex characters" now says "64 ASCII hex digits" where it
  describes the accepted form.

### 1.0.0 -- 2026-10-18
Version follows SPEC 1.0.0.

Removed. Two public functions are gone. Removing a public function breaks any
direct caller, so the version is a MAJOR bump (ruling, 2026-10-17
08:19). No caller exists outside the library: PersistenceKit and `mootx01` call
the reporting forms.
- Swift `EstateEncryptionMigrator.swapInEncryptedCopy`, and its concordance row.
- Rust `swap_in_encrypted_copy`, the old form, and its concordance row.

Semantic change:
- `swapInEncryptedCopyReporting` and `swap_in_encrypted_copy_reporting`: step 4
  applies one rule set to the original and to each sibling, in both ports. A
  seam that answers with another path is confirmed by `lstat` of the input path
  before the file counts as trashed (SPEC § 5.3 step 4).
- Step 1 finds siblings with `lstat`. A dangling or looping `-wal` or `-shm`
  link is moved and reported. Before this version it was skipped without a
  report (SPEC § 5.3 step 1).
- `SwapOutcome.siblings` reaches the caller. `mootx01 upgrade` prints one
  `    Also STILL UNENCRYPTED: <path>` line per sibling in both ports, and
  PersistenceKit's Rust `LegacySwap` carries the sibling list (SPEC § 5.3
  consumer effect). Caller duty 10 states what a caller shows.
- `systemTrash` with a nil result URL is reported as untrashed at its input
  path. This is defined behaviour (SPEC § 5.4, § 12).

### 0.14.0 -- 2026-10-18
Version follows SPEC 0.14.0 (numbered after digest-r76 0.12.0 and
export-keyhex 0.13.0). New public error case, so a minor version: no
signature changes. A `switch` or `match` over `MigrationError` that has no
catch-all arm must handle the new case.

New error case:
- `MigrationError.installKeyMissingForEncryptedEstate(path:backup:estate:)`
  (Swift) and `MigrationError::InstallKeyMissingForEncryptedEstate { path,
  backup, estate }` (Rust). `createInstallKey` / `create_install_key` returns it
  when no key file or backup record exists and the key directory holds an
  `estate.json` whose top-level `encryption` member is `"encrypted"`, or a
  `*.sqlite` estate database that classifies `ciphertext` (R-78 as amended
  2026-10-17). Other entries do not block. `estate` names the lowest blocking
  entry. Nothing is written. The message is in SPEC § 8.7 and is identical in both ports.

Semantic change:
- `createInstallKey` / `create_install_key` scan the key directory before they
  make a key (SPEC § 8.6, step 3). A manifest that cannot be read, a link at
  `estate.json`, one over 65536 bytes, one whose member name holds an escape
  sequence, one whose string holds the escape `\u0000`, or one nested deeper
  than 1000 levels is `installKeyUnavailable` at the key directory. A leading
  UTF-8 byte-order mark is dropped before the
  check. An empty directory path is scanned as `.`. Swift now checks the backup record without
  creating the backup folder, as Rust already did (SPEC § 8.6, step 2).
- Caller duty 3 lists the new case with the other create refusals: report the
  text as given and stop.
- The concordance table has a row for the new case.

### 0.13.0 -- 2026-10-18
Version follows SPEC 0.13.0. No signature change and no new error case: the
refusals throw the existing `sqlite` case.

Semantic change:
- `exportEncryptedCopy` (Swift) and `export_encrypted_copy` (Rust) refuse a key
  that is not 32 bytes before the export opens the source or examines the
  destination, with `sqlite(step: "keying")` and the detail `openRaw` and `open_raw`
  give (SPEC § 5.1 step 2, § 6, ER-1). Nothing is created and no key text reaches
  the error. The export no longer passes a wrong-length key to SQLCipher.
- `export_encrypted_copy` (Rust) refuses an empty destination path before the
  source is opened, with `sqlite(step: "attach")` and the detail Swift gives for
  an empty path (SPEC § 5.1 step 3). It no longer ATTACHes a private temporary
  database and reports a copy that was never written.

### 0.12.0 -- 2026-10-17
Version follows SPEC 0.12.0. No signature change.
- `digest` example (SPEC § 10.1, R-76): the output gains a `SCHEMA` line before
  the tables and a `SEQUENCE` line after them. Each rowid, each `sqlite_master`
  definition and the `sqlite_sequence` rows are folded. The tables are listed by
  reserved-name rule, not by a `LIKE` pattern, so `sqlite1` and `SQLiteCache` are
  listed. A reserved-name object that SQLite does not create itself fails the
  digest, and so does an allow-listed name (`sqlite_sequence`, `sqlite_stat1`,
  `sqlite_stat4`) whose `tbl_name` or sql is not the text SQLite writes for it.
  A table whose name is not valid UTF-8 fails the digest, and so does a
  `sqlite_master` row whose type or name is not stored as TEXT, or whose type is
  not exactly `table`, `index`, `view` or `trigger`. Every read names the
  `main` schema. Rows are read with `ORDER BY`; for a WITHOUT ROWID table the
  order is the primary-key index's collation and direction. Key hex must be
  exactly 64 hex digits; anything else exits 2 with a fixed message. Every
  digest value changes. TOTAL is still the last line.

### 0.11.2 -- 2026-10-17
Version follows SPEC 0.11.2. No signature change.

Semantic change:
- `exportEncryptedCopy` (Swift): a destination whose `path(percentEncoded: false)`
  holds a NUL or is empty is refused before the source is opened, with
  `sqlite(step: "attach")` and the detail Rust's ATTACH gives for the same path
  (SPEC § 5.1, § 12, ER-1). It no longer returns without error.
- `sqlQuoted` and `sqlIdentifierQuoted` (Swift) double every quote scalar,
  including one that a following combining mark joins into one Character, as
  Rust's `sql_quoted` and `sql_identifier_quoted` do (SPEC V-4, § 9 P-5).

Documented behaviour, no code change:
- `export_encrypted_copy` (Rust): a destination path holding a NUL fails at
  `attach`, with the path up to the NUL quoted and no key text (SPEC § 12, ER-1).

### 0.11.1 -- 2026-10-17
Version follows SPEC 0.11.1. No signature change and no new error case: the
refusal throws the existing `sqlite` case.

Semantic change:
- `openRaw(path:keyHex:)` and `open_raw(path, key)` refuse a key of the wrong
  form before the open (SPEC § 6, ER-1). A Swift `keyHex` that is not 64 hex
  characters, or a Rust key that is not 32 bytes, throws `sqlite` with step
  `keying` and detail `the key is not a 32-byte raw key`. Nothing is created and
  no SQL runs. This closes a quote in `keyHex` that injected SQL into the
  `PRAGMA key` statement, and a non-hex key that keyed the file as a passphrase
  (SPEC § 12).
- The helpers that open with the key (`verificationCounts`, `schemaObjects`,
  `allTableCounts`, `assertIntegrity`, and their Rust twins) refuse a key of the
  wrong form at their first keyed open with that error: a Swift `keyHex` that is
  not 64 hex characters, or a Rust key that is not 32 bytes. `verifyEncryptedCopy`
  and `migrate` refuse the same way through them. `exportEncryptedCopy` does not
  check the key length.
- The concordance row for `openRaw` and `open_raw` names the refusal.

### 0.11.0 -- 2026-10-17
Version follows SPEC 0.11.0. No signature change.

Semantic change:
- `digest` example (SPEC § 10.1): values fold by SQLite storage class. Integers
  and reals no longer fold as Rust display text. The output format is unchanged.
  Every row changes its fold, so a table with rows has a new digest and TOTAL
  changes with it. Digests are never stored, so no stored value changes.

### 0.10.0 -- 2026-10-17
Version follows SPEC 0.10.0. New public API; no existing signature changes.

New:
- `swapInEncryptedCopyReporting(original:encryptedCopy:trash:)` (Swift) and
  `swap_in_encrypted_copy_reporting(original, encrypted_copy, &trash)` (Rust)
  return `SwapFiles`: the original's outcome and `siblings`, one `SiblingOutcome`
  per moved `-wal` or `-shm` (SPEC § 5.3). `migrate` uses it.
- Types `SiblingOutcome` and `SwapFiles`. `SwapOutcome` gains `siblings`. Code
  that builds a `SwapOutcome` by literal must supply it; code that reads one does
  not change. Swift `SwapOutcome` is `Equatable`, as the Rust one already is.

Semantic changes, no signature change:
- `migrate` / `migrate` (SPEC § 5.3 S-3): a seam that returns its input unchanged
  is untrashed in both ports. Swift `migrate` with a retaining seam now sets
  `untrashedOriginalPath` and leaves `trashedOriginalURL` nil. Before, it set
  `trashedOriginalURL`. `mootx01 upgrade` (Swift) prints its STILL UNENCRYPTED
  notice for that case.
- `SwapOutcome.siblings` (SPEC § 5.3 S-2a): one entry per moved sibling, in moved
  order. It is empty when no sibling was moved.

Old form, kept at its 0.9.0 behaviour: `swapInEncryptedCopy` and
`swap_in_encrypted_copy`. Both are scheduled for removal once PersistenceKit has
switched to the reporting form (ruling, 2026-10-17 00:11). SPEC § 12
keeps their gaps until then. Until the switch, PersistenceKit's Rust wrapper calls
the old Rust form, and the Swift tests in `apps/mootx01` call the old Swift form.

Consumers that do not show sibling outcomes yet: `apps/mootx01` `UpgradeCommand`
(Swift) reads `untrashedOriginalPath` only, and PersistenceKit's `LegacySwap` keeps
one path (SPEC § 12).

### 0.9.0 -- 2026-10-17
Version follows SPEC 0.9.0. No signature, case, field or concordance row changes.

Semantic changes, no signature change:
- `detectEstateFileState` / `detect_estate_file_state` (SPEC § 4, C-4 step 1): an
  `lstat` failure of the path is `absent` only when it is not found (Swift
  `ENOENT`, Rust `io::ErrorKind::NotFound`). Any other failure is `ciphertext`.
  Before this version both ports reported `absent` for every failed `lstat`.
- `exec` (Rust), and the ATTACH of `export_encrypted_copy` (Rust), report SQLite's
  message in `sqlite(step, detail)`, without the statement or its offset (SPEC
  § 6, ER-1). Swift `exec` is unchanged.

Consumers that match the Rust detail of a failed statement must accept the
shorter message. Detail text is for diagnosis only (SPEC ER-2), so no case or
field changes. The install key custody API is unchanged. SPEC 0.9.0 holds the
behaviour.

### 0.8.1 -- 2026-10-16
Version follows SPEC 0.8.1. No surface change: no signature, case, field or
concordance row changes, and no test name in this document changed. The doc
comments on the Swift surface (`DaemonControl`, `defaultTrash`, `SwapOutcome`,
`verifyEncryptedCopy`, `exportEncryptedCopy`) were corrected to the behaviour
SPEC 0.8.1 states. At 0.8.1, the `SwapOutcome` gap for a retaining seam was SPEC § 12, S-3.

### 0.8.0 -- 2026-10-16
New public function `quotedForDisplay` (Swift, on `EstateEncryptionMigrator`) and
`quoted_for_display` (Rust): one entry of a joined display list, quoted (SPEC
§ 7.1, R-67). Concordance row added.

Semantic changes, no signature change:
- `tableCountsDescription` / `table_counts_description` quotes each name, after
  sorting it by raw bytes. The entries are `"name"=<count>` and `"name"=absent`.
- The schema-object mismatch lists of `verifyEncryptedCopy` /
  `verify_encrypted_copy` quote each entry.
- The `integrity_check` detail of `sqlite` is the findings, each quoted and
  joined by `; `, or `no result rows`. It is escaped once.
- `detectEstateFileState` / `detect_estate_file_state`: the header open adds
  `O_NOCTTY` (SPEC § 4, C-4 step 4). The classification results do not change.

Consumers that parse these texts must accept the quotes. Detail text is for
diagnosis only (SPEC ER-2), so no case or field changes. The key-file opens and
the install key custody API are unchanged. SPEC 0.8.0 holds the behaviour.

### 0.7.0 -- 2026-10-16
New public function `escapedForDisplay` (Swift, on `EstateEncryptionMigrator`) and
`escaped_for_display` (Rust): the display escape of SPEC § 7.1. Concordance row
added.

Signature change, Rust only: `sql_quoted(path: &Path)` becomes
`sql_quoted(path: &str)`. The Swift `sqlQuoted(_:)` is unchanged. The
persistence-kit re-export keeps the name, and no in-repo caller passes a path.

Semantic changes, no other signature change:
- `sqlite(step:detail:)` in both ports carries display-escaped text, built once.
  `description` and `Display` print it unchanged.
- `tableCountsDescription` / `table_counts_description` sorts names by raw bytes,
  then escapes each one for display.
- `detectEstateFileState` / `detect_estate_file_state` (SPEC § 4, C-4): a
  symbolic link to a FIFO, socket, device or directory is `ciphertext` without a
  read, and a link to a FIFO that holds the magic is `ciphertext`, not
  `plaintext`. A symbolic link to a dangling target or a directory is
  `ciphertext` in Swift, where it was `absent`. A failed `lstat` of the path is
  `absent` in Swift, where it was `ciphertext`. A zero-length `empty` estate needs
  any `-wal` or `-journal` sibling to be absent or a zero-length regular file with
  one link.
- `export_encrypted_copy` (Rust) refuses a non-UTF-8 destination with
  `sqlite(step: "attach")`, before anything is created (SPEC § 5.1).

The `installKeyDirectoryInUse` `entry` is not escaped in either port (SPEC § 12).
SPEC 0.7.0 holds the behaviour.

### 0.6.0 -- 2026-10-16
Caller duty 9: the R-55 "other links" refusal text is the caller's (ruled
option (a)); this library defines no text and no API for it.
Semantic change, no signature change. `detectEstateFileState` /
`detect_estate_file_state` reports `empty` only for a zero-length regular file
at the path itself with one link (`st_nlink == 1` on both the `lstat` and the
`fstat` record) and no live `-wal` or `-journal` sibling (R-55). A zero-length
regular file with more than one link is `ciphertext`. Swift checks the link
count on Darwin, and Rust checks it on unix with the device and inode. Windows
Rust does not check it: std exposes no stable link count (`number_of_links` is
unstable), the same exception as file identity. A symbolic link to a FIFO is
read without blocking, because the header read opens with `O_NONBLOCK` and still
follows links. A FIFO that yields fewer than 16 bytes is `ciphertext`; 16 or
more bytes are classified by their content. This library defines no text for the
refusal R-55 mentions (Caller duty 9). SPEC 0.6.0 holds the behaviour.
- The Rust `EstateFileState::Empty` variant comment and the concordance row for
  `EstateFileState.empty` state the link count is checked on unix only; Windows
  `std` exposes no stable link count. The Swift case is Darwin only and is
  unchanged.
- The `fstat` link-count condition in both ports has a test that the `lstat`
  record alone cannot pass: `empty_file_test_refuses_a_link_added_after_lstat`
  (Rust) and `emptyFileTestRefusesALinkAddedAfterLstat` (Swift). The test names
  are in SPEC § 10. No signature change.

### 0.5.1 -- 2026-10-16
Caller duty 4: the library takes no lock, so the caller serialises estate
creation and key removal per key directory (security review F2). No signature change.
Rust `remove_install_key` now reports the key path and the directory listing
before a directory path that cannot be standardized, the order Swift follows.
SPEC 0.5.1 holds the behaviour.

### 0.5.0 -- 2026-10-16
New error case `MigrationError.installKeyDirectoryInUse(path:entry:)` (Swift,
unfenced) and `MigrationError::InstallKeyDirectoryInUse { path, entry }` (Rust):
`removeInstallKey` / `remove_install_key` refuses, removing nothing, while the
key directory holds any entry other than `db.key` (R-45). Exhaustive `switch`
and `match` over `MigrationError` must handle it. Semantic change, no signature
change: `detectEstateFileState` / `detect_estate_file_state` reports `empty`
only for a regular file at the path itself with no live `-wal` or `-journal`
sibling; a link to an empty file, a link to `/dev/null`, a FIFO, a socket and a
device are `ciphertext` (R-46, security review F2 and F3). Concordance row and Caller
duty 4 follow. SPEC 0.5.0 holds the behaviour.

### 0.4.0 -- 2026-10-15
New enum case `EstateFileState.empty` (Swift) and `EstateFileState::Empty`
(Rust): a zero-length regular file, which a caller opens as a new estate (R-38).
Exhaustive `switch` and `match` over `EstateFileState` must handle it. New
public symbol `removeInstallKey(inDirectory:backup:)` (Swift, fenced by
`MOOTX01_HARNESS_KEYFILE`) and `remove_install_key(directory, &backup)` (Rust,
unfenced): removes the key file, then this directory's backup record, when the
estate itself is removed (R-33). Concordance rows, the compile conditions table
and Caller duty 4 follow. SPEC 0.4.0 holds the behaviour.

### 0.3.0 -- 2026-10-15
New public symbol `sqlIdentifierQuoted` (Swift) and `sql_identifier_quoted`
(Rust): wraps a table or column name in `"` with every embedded `"` doubled.
`countRows` and `count_rows` quote the table name with it, so a name read from
`sqlite_master` is data and cannot rewrite the count statement. A name with a
NUL cannot be quoted; SQLite rejects such a schema as malformed when the file
is read, so the check fails closed. Concordance row added. The gate's text
reads are strict UTF-8 and fail closed on invalid UTF-8 or NULL, and every
result loop ends at `SQLITE_DONE` (SPEC V-4).

Swift signature change: new public type `EstateEncryptionMigrator.TableName`
(equal, hashed and ordered by UTF-8 bytes). `allTableCounts(atPath:keyHex:)`
now returns `[TableName: Int]` (was `[String: Int]`), and
`tableCountsDescription(_:versus:)` takes `[TableName: Int]` and lists names
in byte order. Swift `String` equality is canonical equivalence, so NFC and
NFD spellings of one name, two tables to SQLite, shared one count key and one
went uncounted. `verifyEncryptedCopy` compares `schemaObjects` results as
UTF-8 byte arrays. Rust is unchanged: `BTreeMap<String, i64>` already compares
bytes. Concordance row added.

### 0.2.1 -- 2026-10-15
No change to the public surface. Version brought level with
ESTATEENCRYPTION_SPEC 0.2.1, whose § 8.2 now has both ports read the key file
and backup record with `O_NOFOLLOW | O_NONBLOCK` (internal `read_no_follow` /
`readNoFollow`).

### 0.2.0 -- 2026-10-15
Install key custody (ruling R-12). Adds the four `MigrationError` cases,
`InstallKeyBackup`, `InstallKeySource`, `LoadedInstallKey`, `loadInstallKey`
and `createInstallKey` in Swift and their Rust twins (`load_install_key`,
`create_install_key`, `fnv1a64_hex`, the backup constants), the concordance
rows, the compile conditions table and the caller duties. Records that
`writeInstallKey` and `write_install_key` no longer replace an existing key.

### 0.1.0 -- 2026-10-14
Initial interface, written from the code of both ports, with the
concordance table.

## Earlier entries, moved from ESTATEENCRYPTION_SPEC.md on 2026-11-11

### 2.1.1 -- 2026-11-08

- Patch. Changelog name `ee-r335-steps`. § 10 names the in-zone migration lifecycle tests as the conformance gate for the conversion: the Swift suite `Migration lifecycle` (`MigrationLifecycleTests`, `Tests/EstateEncryptionTests/SwapOutcomeTests.swift`) and its Rust twins in `rust/src/tests.rs` (verify missing-row mismatch, daemon stop before export and restart after the swap, failed stop, restart after a post-stop failure, failed restart non-fatal, the four sensitivity-tier bitmaps, ciphertext-source refusal, read-only directory swap unwind). No requirement, surface or behaviour change.

### 2.1.0 -- 2026-11-05

- Minor. Changelog name `test-migration-audit-custody-trait`. The opt-in Swift package trait `HarnessKeyfile`, twin of Rust `harness-keyfile`, defines `MOOTX01_HARNESS_KEYFILE` on both EstateEncryption and EstateEncryptionTests. The default trait set is empty and the default build is unchanged. R-211/H-1 holds: no shipping target or in-repo dependent enables it. The flagged run uses the 14 `[./]` suite filters documented above to select the fenced tests without repeating the default lane. No test name, body or assertion changed; no public API changed.

### 2.0.0 -- 2026-10-29

- Major. Changelog name `estateenc-close-error-parity` (Orc-Moot #3274 (2); class ruled by Orc-Moot #3489). The backup record is never written in place. The class is MAJOR because accepted behaviour is removed (VERSIONING § 3.3): the in-place fallback is deleted, so a backup folder that cannot hold a hard link, which could receive a record before this change, is now refused unless it can take a no-replace rename; the same class as K-772. The backup record write's unix fallback to an exclusive create of the record name, when the hard link fails with `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`, is removed in both ports, with the internal helpers Rust `publish_by_exclusive_create` and Swift `publishByExclusiveCreate`. In its place the staged temp is renamed to the record name with no replace: `renamex_np` with `RENAME_EXCL` on macOS and iOS (both ports), `renameat2` with `RENAME_NOREPLACE` on Linux (Rust only; Swift is Apple-only). `EEXIST` from the rename keeps the entry and is `installKeyExists`. A folder that supports neither (the rename fails with `ENOTSUP`, `EOPNOTSUPP`, `EINVAL` or `ENOSYS`) is refused with `installKeyUnavailable` at the record path and the pinned detail `the key backup folder can hold neither a hard link nor a no-replace rename, which the atomic backup write needs: <os>` (Rust `install_key_phrase::backup_links_unsupported`, Swift `InstallKeyPhrase.backupLinksUnsupported`), byte-identical between the ports; any other rename error is `write the key backup: <os>`. The temp is removed best effort and nothing is written at the record name. Windows is unchanged. The refusal is a pinned phrase on the existing case, not a new error case, so public signatures, error cases and enum variants are unchanged; the MAJOR class comes from the removed behaviour, not from the surface. Caller outcomes: in create the refusal is a step-7 failure, the key file stays, and each later load retries the record write and reports the refusal until the folder can hold the record; load's backup write passes the refusal through; repair writes no record. § 8.6's sentence that a folder that cannot hold the record leaves no key file is narrowed to the folders refused at steps 2 to 4. Close parity: every staging temp on a write path (the key create, the backup record and repair) reports a `close(2)` error as that step's failure in both ports, first error wins; the Rust backup-record and repair temps now observe the close, through the shared staging fill (Rust `stage_temp`, Swift `fillTemp`). Read-only opens, the folder fsync handle and the empty export destination do not observe close, in both ports. Updated § 8.2 (close parity; the link-unsupported errno set's § 8.3 reference), § 8.3 (the temp's close, the rename, the refusal, the failure and no-overwrite bullets), § 8.5 (load passes the refusal through), § 8.6 (step-7 refusal; the narrowed no-key-file sentence; the later-load paragraph), § 8.6b step 2 (close, and no record write), ER-2 (the new phrase, asserted in both ports and held in the phrase table), the shared `installKeyUnavailable` details table (a new row; the write and repair rows name the close), § 9 P-6 (the stale `writeExclusive` name dropped), § 10's Rust and Swift key custody rows (F1 V1 to V6, C1, C2 and P1 replace F1 V1 to V5) and § 12 (the non-atomic-window row removed; the `O_CLOEXEC` row names only the backup temp's open). Rework within the same request: the close step is an internal seam in both ports (Rust `stage_temp_with(file, bytes, close)`, with `stage_temp` the same body given `close_observed`; Swift `fillTemp(_:_:close:)`, internal, its close defaulting to close(2), and the staging callers' `fill` defaulting to `{ fillTemp($0, $1) }`), so the close tests force the close step itself to fail inside the production staging; a backup record whose eight temp names are all taken is `installKeyExists` naming the record in both ports, as before this request (Rust `Exists` from the internal `create_backup_temp_with(folder, record_name, fill_suffix)`, which `create_backup_temp` calls with the OS CSPRNG), and Swift's `writeBackupRecordFile` and `writeBackupRecord` take an internal `tempSuffix` seam. Updated § 8.2 (close parity: the close seam and the first error wins), § 8.3 (temp-name exhaustion) and § 10's key custody rows: Rust C1, C2 and the new K3b through `stage_temp_with`, the new C3 (first error wins) and A8 (exhaustion), F1 V1 asserting the record is the staged temp's inode and that the consumed temp name is never unlinked, F1 V5 adding `EOPNOTSUPP`; Swift the suite name (A8 and C3 added), C1 and C2 through `fillTemp(_:_:close:)`, the new A8, C3 and "C1 create", and the same V1 and V5 changes. § 8.3's failure bullet and § 8.6's later-load paragraph now separate a step-7 failure before the record is published (no record; later loads retry the write and report the failure until the folder can hold the record) from one after it (the temp's unlink or the folder fsync; the complete record stays and a later load reads it and returns the key file). § 8.3's publish, failure and temp-removal bullets, § 8.5 and § 8.6 now name the rename beside the link as the publish, limit "no record, later loads retry" to a failure before the publish that leaves the record name absent, state that `EEXIST` at the link or the rename keeps the entry found there for a later load to read like any record, that load's backup write reports all eight temp names taken with the same "a backup record appeared" detail although nothing is then at the record name, and that a temp consumed by the rename is never unlinked, a failed folder fsync included. The INTERFACE moves to 2.0.0 with this SPEC.
- Class correction (K-772, Orc-Moot #3489): 1.20.6 is MAJOR, not the PATCH its entry below records. Its key-file refusal removed accepted behaviour: under 1.20.4 key files were written in directories without hard-link support, and the SPEC never excluded them (VERSIONING § 3.3). The 1.20.6 entry is kept unchanged as history.

### 1.20.6 -- 2026-10-29

- Patch. Changelog name `estateenc-key-write-atomic rework 1` (Orc-Moot #3274). A key file is never written non-atomically. The key-file create's fallback to an in-place exclusive create, on unix where the no-replace link fails with `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP`, is removed in both ports, with the internal helpers Rust `create_key_in_place` and Swift `createKeyInPlace`. When the link fails because the key directory cannot hold a hard link (those four errnos on unix in both ports; in the Rust port on Windows, a `hard_link` error of kind `Unsupported` or raw OS error 1, 17 or 50, compiled only there and untested), the create is `installKeyUnavailable` / `InstallKeyUnavailable` at the key path with the pinned detail `the key directory cannot hold a hard link, which the atomic key write needs: <os>` (Rust `install_key_phrase::key_links_unsupported`, Swift `InstallKeyPhrase.keyLinksUnsupported`), the temp is removed best effort, and nothing is written at the key path. The create is now atomic with no exception. The refusal is a pinned phrase on the existing case, not a new error case: no exhaustive match outside the zone would have broken either way, but the phrase keeps the public surface unchanged, as this PATCH requires, and follows the phrase table (ER-2). Updated K-2, § 8.2 (the refusal in place of the fallback, the outcomes, the temp cleanup and what a failure leaves at the key path), § 8.6's step-6 failure paragraph, ER-2 (the phrase asserted in both ports and held in the phrase table), the shared `installKeyUnavailable` details table (a new row), § 10's Rust and Swift key custody rows (K6 is now the refusal test, with the phrase pin beside it: ten K tests per port) and § 12's repair residual row. § 12's `O_CLOEXEC` row no longer names `writeExclusive`, which no longer exists: no Swift key-file open lacks `O_CLOEXEC` (the create's staged temp carries it), and the row now names only the backup record's opens, `writeBackupRecordFile` and `publishByExclusiveCreate`. The backup record's own fallback (§ 8.3) is unchanged; it, and the Rust `close(2)` parity of the other paths, are the later request `estateenc-close-error-parity`. The INTERFACE moves to 1.20.6 with this SPEC.

### 1.20.5 -- 2026-10-28

- Patch. Changelog name `estateenc-key-write-atomic` (Orc-Moot #3063). The key-file create is now atomic in both ports, except in the unix link-unsupported fallback below, with no public signature or error case changed. `create_key_file` / `createKeyFile` stage the key in `.db.key.create-<16 lowercase hex random>` in the key directory (`O_CREAT | O_EXCL | O_NOFOLLOW`, mode `0600`, `fchmod`, all bytes written, fsynced, closed; up to 8 names tried), then publish it with no replace by a hard link to `db.key`, unlink the temp and, on unix, fsync the key directory. A `close(2)` failure of the staged temp or of the fallback file is a failure of that step in both ports; the Rust port now observes the close on unix, as Swift does. Outcomes: a key directory that cannot be made is `installKeyUnavailable` with detail `create dir: <os>`; an entry at the key path when the link or the fallback's exclusive create runs is classified as before (`installKeyExists`, `installKeyPathOccupied`) and left untouched; every other staging, publish, fallback, post-publish temp unlink or directory fsync failure is `installKeyUnavailable` at the key path with detail `create: <os>`. A failed staging or publish never writes the key path; a failed temp unlink or directory sync after publish leaves the complete key in place. Temp removal on failure is best effort: one unlink, whose failure is not reported over the original error, and a temp that survives is a stale create temp. On unix a link failing with `EPERM`, `EXDEV`, `ENOTSUP` or `EOPNOTSUPP` falls back to the in-place exclusive create, the one non-atomic case, which leaves the file it created in place after a crash or failure, possibly short; Rust off unix has no fallback, as for the backup record. A stale `.db.key.create-*`, from a crash or a failed temp unlink, is not swept or read and is reported by removal's R-45 check as `installKeyDirectoryInUse`, exactly as a stale repair temp. Internal test seams `create_key_file_with` and `createKeyFile(_:inDirectory:fill:publish:)`, not public API. Updated K-2, § 8.2, the load table, § 8.6 step 6 and its short-file paragraph, § 8.6a step 2, § 8.6b's Recreated row and Residuals, the harness pair (§ 8.8), § 10's Rust and Swift key custody rows (nine K1 to K9 tests per port) and the repair residual row. Goal 2 of the request found no sentence calling install-key custody Rust-only; Swift product custody (PersistenceKit's `KeychainKeyStore`) is already stated (K-8 and elsewhere), so no custody text changed. The INTERFACE moves to 1.20.5 with this SPEC.

### 1.20.4 -- 2026-10-25

- Patch. Clarifies component boundaries and historical references. Default and flagged test configurations, API signatures, error cases, behaviour, caller inventories and historical counts are unchanged. The INTERFACE moves to 1.20.4 with this SPEC.

### 1.20.3 -- 2026-10-25

- Patch. Clarified ownership and routing wording without changing technical requirements or finding IDs.

### 1.20.2 -- 2026-10-25

- Patch. Changelog name `ee-public-doc-references`. Removes team role names, branch names and workflow-stage wording from this document. A ruling or finding that a team role recorded now cites its id alone, and the historical entries are reworded to match, with their dates, technical versions and every R-, K-, S-, F- and Q- id unchanged. No API signature, code, error case, behaviour, § 12 inventory or count changed.

### 1.20.1 -- 2026-10-25

- Patch. Changelog name `ee-k656-rows` (S-121, K-649, K-650, K-672, S-114). Inventory-only synchronization of § 12 with the tree: no API signature, code or contract changed. The § 12.1 and § 12.2 tables are empty, because every site they listed has routed: the AriaMcpKit and `apps/mootx01` Rust test opens, the `apps/mootx01` Rust production open, the two `apps/mootx01` Swift production opens and the `apps/mootx01` Swift test open. K-649 (AriaMcpKit) and K-650 (PersistenceKit) are closed, and their gap prose is removed from § 12. The census of 2026-10-25 finds two unrouted Rust test opens in VaultKit, `packages/kits/VaultKit/rust/tests/palace_init_refusal.rs` at lines 137 and 164. They are named in § 12 as unlisted and not exempt, and no table row or allowance is added for them. K-672 and S-114 already order their routing, and the gate keeps refusing them until then. The current counts are Rust 0 production and 2 test opens, and Swift 0 production and 0 test opens. § 12.3 and every earlier changelog entry and count are unchanged.

### 1.20.0 -- 2026-10-25

- Minor. Changelog name `test-init-seam` (S-84, K-625, closes K-615). Adds an opt-in Rust cargo feature, `test-init-seam`, off by default and for `[dev-dependencies]` only. Enabled, it compiles the existing init seam as public API at the crate root: `SqliteInitializeOverride` (`new`, `result`, `initialiser_runs`) and `with_sqlite_initialize_override`. `sqlite_open_v2` still reads the production recorded initialisation result first; the seam's result replaces only the refusal decision after it. A non-`SQLITE_OK` result refuses with `SqliteInitializeFailed { rc }` before any open, so `open_raw` and every open routed through `sqlite_open_v2` refuse typed. The override is thread-local to the calling thread, is not inherited by spawned threads, and is restored by a drop guard on return, on panic unwind and on nesting; the process record is never reset. Without the feature none of these names exists and `sqlite_open_v2` reads no override, while `cfg(test)` unit tests still compile the seam crate-internally. The DQS configuration override stays unit-test-only and is not exposed. A build with the feature and debug assertions off (the release profile default) fails to compile with a `compile_error!` naming the feature; the guard keys on debug assertions, not on a profile named release. `[package.metadata.moot-test]` enables the feature for `make test-one` and `make zone-test`, and `make test-one-no-features` runs the default build. The tests are `rust/tests/init_seam_feature.rs` and a doctest on `sqlite_open_v2` (§ 10). The Swift port is unchanged: its seam stays the internal `SQLiteInitializeOverride`, a `@TaskLocal` that child tasks inherit, and no public Swift API changes. This is a MINOR bump for a new opt-in public surface. The INTERFACE moves to 1.20.0 and AGENTS to 0.33.0 with this SPEC.

### 1.19.1 -- 2026-10-25

- Patch. Changelog name `ee-section12-rows` (S-75, K-634, K-644, K-651). § 12's open inventories are regenerated from the tree on 2026-10-25, and only open rows remain. Closed because their components routed every open: ObserverSink, CorpusKit, LocusKit, VaultKit (`SQLiteReadOnly` included, so the linkage question is gone), `tools/estate-surgery` `SQLiteHandle.init` and GeniusLocusKit, `rust-migrations` included (K-644). Rust counts: 1 production open (was 6) and 12 test opens (was 64), in `apps/mootx01` and AriaMcpKit. Swift counts: 2 production opens (was 4) and 1 test open (was 48), all in `apps/mootx01`. Moved lines: `install.rs` 989 to 961 and its test opens to 1857, 1880, 1945 and 1989; AriaMcpKit `drain_checkpoint_tests.rs` 95 to 97, `linked_sqlite_engine_tests.rs` 53 and 98 to 49 and 94, `persistence_tests.rs` 335 to 363. SQLCipher's link tests leave the § 12.2 table: R-261 item 3 exempts them, and § 12.2 records the exemption in prose. Two unrouted Rust test opens added after the inventory are named in § 12 and not listed, so the gate keeps refusing them: K-649 (AriaMcpKit) and K-650 (PersistenceKit). The routing owner is PersistenceKit's re-export (R-261 item 2), not a pending choice. The § 12 row now describes the deployed `make check-sqlite-opens` ratchet (S-75): what it scans and allows, what fails, that slack is a warning, and that it is not yet in `test-checks`. § 12.3 now records every first-party `sqlite3_auto_extension` registration: the four PersistenceKit rows and EstateEncryption's own four registrations (`CipherStatusCheckTests.swift` 327 and 366, `cipher_status_tests.rs` 430 and 491), each primed, with the prime read from the code. Its paths are relative to `packages/` so one root serves both zones. No code, contract or signature changed.

### 1.19.0 -- 2026-10-25

- Minor. Changelog name `ee-open-dqs-off` (S-74, K-595). Both public SQLite open entry points, Swift `sqliteOpenV2` and Rust `sqlite_open_v2`, now turn off double-quoted string literals for DML and DDL on every successful open, after the open and before the connection is returned (§ 5.0, § 7, P-10, I-16). Swift makes the two calls through the package-private C shim `ee_sqlite_disable_dqs` in the new target `EstateEncryptionSQLiteConfig`, because the variadic `sqlite3_db_config` cannot be called from Swift. Rust uses rusqlite's `set_db_config`. Each leg reads back the effective value and fails closed when a setting is still enabled. A configuration failure after the open closes the new connection and returns no handle (Swift) or no connection (Rust). Swift returns the failed configuration call's non-OK code, or `SQLITE_ERROR` when the readback still reports the setting enabled; Rust returns the inner `rusqlite::Error::SqliteFailure`, not the outer init error. An init refusal configures and closes nothing and touches no file. A configuration failure can leave a file created by the open. The contract does not promise its removal.
- The change is a restriction on accepted SQL, not a guarantee of parser immunity. Stored schema that relies on a double-quoted string literal may fail to load or refuse on replay under the new setting. The guard is not relaxed. Such an estate needs a migration through `mootx01 upgrade`. SQLite's default DQS state is not verified for the vendored SQLCipher build by this change; the D1 and D2 vectors do not establish it (§ 5.0).
- No public Swift or Rust signature, error case or enum variant changed. The shim is package-private and not a product, so it adds no application-facing API (§ 2, § 6).
- Tests: `SQLiteDQSTests` (vectors D1 to D7, Swift) and the `dqs_` tests in `rust/src/sqlite_init_once_tests.rs`, which twin them (§ 10). Test totals are not stated here.
- Documents: the version is the pair's MINOR bump from 1.18.0 under VERSIONING.md §5.

### 1.18.0 -- 2026-10-24

- Minor from 1.17.3. Changelog name `recover-ee-read-install-key` (ruling R-266, Q8). Adds `readInstallKey(inDirectory:)` in Swift (intentionally fenced by `MOOTX01_HARNESS_KEYFILE`, H-1) and `read_install_key(directory)` in Rust (unfenced, H-2). The read returns a regular, readable 32-byte `db.key`, takes no backup, creates or restores no key or directory, never reads or writes a backup folder or record, and never follows a link at the key path (§ 8.5). A good key with a mismatching backup still returns the key; the read does not consult the backup. Existing error cases and phrases cover every refusal (§ 6 ER-2, § 8.7); no existing case or signature changes. §§ 2, 8, 9 P-11 and 10 record the surface, custody fences and ten twinned vectors V1, V2, V2b and V3 to V9. PersistenceKit Swift does not call the read because its product custody is the Keychain; PersistenceKit Rust will re-export it on the R-34 pattern in later work, and there is no production caller in this zone yet. This entry sits on `ee-spec12-regenerate` 1.17.3: § 12 retains that revision's regenerated open inventories and adds the read-key consumer row and the four auto-extension registrations with their initialisation primes as a separate, routed site class (§ 12.3). Only the PersistenceKit registration sites and their primes are rechecked here; the non-PersistenceKit inventories are not re-verified. The INTERFACE moves from 1.17.3 to 1.18.0 and AGENTS from 0.30.3 to 0.31.0. The § 8.5 unreadable row states that the fixed text of § 8.2 stands in for `<os>`.

### 1.17.3 -- 2026-10-24

- Patch. Changelog name `ee-spec12-regenerate` (K-487). § 12's tables are regenerated from the tree at this date so every cited line is an open call, and every open the sweeps find is cited. PersistenceKit's rows are gone from § 12.1 and § 12.2: it routes all its opens through `sqlite_open_v2` and `sqliteOpenV2` (`sqlite-open-routing-step1`, R-261 step 1). Rust counts: 6 production opens (was 8) and 64 test opens (was 106). Swift counts: 4 production opens (was 7: `MemPalaceChromaAdapter.swift` 891, `CommunitySourceEstateAccess.swift` 118 and 285, `SQLiteHandle.swift` 74) and 48 test opens (was 68). Moved lines: GeniusLocusKit `src/derivation_sync_storage.rs` 313 to 500, `rust-migrations` `src/geometry_normalization.rs` 582 to 571 and `tests/geometry_normalization.rs` now 56, 133, 227, 405, `tests/linked_sqlite_engine_tests.rs` 41 to 42, AriaMcpKit `tests/memory_adapter_tests.rs` 2166 to 2167 and `tests/persistence_tests.rs` 329 to 335, `CommunitySourceEstateAccess.swift` 111 and 268 to 118 and 285, `SQLiteHandle.swift` 68 to 74. The § 12 row names four `sqlite3_auto_extension` calls in PersistenceKit's tests (two Swift, two Rust; it named two, at lines 41 and 168, which are now 44 and 172, beside two added files). The sweeps are named in § 12.1 and § 12.2. The 1.17.0 entry below keeps its counts as history. No code or contract changed.

### 1.17.2 -- 2026-10-24

- Patch. Changelog name `ee-glk-citation`. The § 12 consumer row for `packages/kits/GeniusLocusKit/rust/` cites `tests/finisher_wal_bound_tests.rs` at line 102, where its `Connection::open` now is (it was 101 before a GeniusLocusKit change moved it). No code or contract changed.

### 1.17.1 -- 2026-10-24

- Patch. Changelog name `test-migration-EstateEncryption`. The Rust integration tests are one test program, not four. `rust/Cargo.toml` sets `autotests = false` and declares `[[test]] name = "main" path = "tests/main.rs"`; `rust/tests/main.rs` declares `convert_cli`, `encrypted_estate_scan`, `encrypted_format_fixtures` and `sqlcipher_engine_version_tests` as modules, so the four files now share one process. No shared lock module is needed: none of them sets an environment variable, changes the working directory, umask or signal state, or holds a process-wide singleton, and `main.rs` says so. A future test that adds process-wide state must add a shared lock there. Test names become `<module>::<test>` (for example `encrypted_format_fixtures::g1_header::swift_estate`); the set of tests and their assertions is unchanged, and the lane total is unchanged. The filter for one file is `--test main <module>::`. `write_fixtures` is run with `CARGO_TEST_ARGS="--test main encrypted_format_fixtures::write_fixtures"` (§ 10.2). The tree in § 2 lists `main.rs` and `sqlcipher_engine_version_tests.rs`. The convert binary locator still reads the example two directories up from the test binary, which is now `deps/main-<hash>`. The `make test-convert-cli` target still passes `--test convert_cli` until tooling updates it; this entry does not change the target. Public surface, error text and the pinned missing-binary message are unchanged. The INTERFACE stays 1.17.0 and AGENTS moves to 0.30.1 with this SPEC.

### 1.17.0 -- 2026-10-23

- Minor. Changelog name `sqlite-init-once` (K-294). Both ports gain public SQLite open entry points, Swift `sqliteOpenV2` and Rust `sqlite_open_v2`, and the error cases `sqliteInitializeFailed(rc:)` / `MigrationError::SqliteInitializeFailed { rc: i32 }` (§ 6, § 7). Swift's internal `static let` and Rust's `OnceLock<i32>` record the first `sqlite3_initialize()` return code once per process; each entry point reads it before every open. A code other than `SQLITE_OK` refuses before any handle or connection is made, and every later routed open is refused until the process restarts (§ 5.0). The pinned text names the Swift entry point in both ports, byte-identical by rule (§ 6). Rust returns the rusqlite open result unchanged inside outer `Ok` after an accepted initialisation; an outer refusal propagates unchanged. The linked-engine check, manifest check and `openRaw` / `open_raw` all propagate the refusal unchanged (§ 5.0, § 8.6 step 3). Every Rust connection open in the zone, including tests and `rust/examples/digest.rs`, routes through `sqlite_open_v2`. rusqlite 0.31 does not assert the initialisation rc on SQLite 3.7.0 and later, which is why Rust needs this entry point (§ 9 P-10). § 5.0 retains the rule against first-party Swift `sqlite3_config` calls after an open and the explanation of a later initialise call masking a failed SQLCipher extra initialisation. No existing public signature or error case changed. The remaining non-zone routing sites in both ports, verified file:line, are in § 12: the Rust opens in § 12.1 (8 production, 106 test), with the dependency or PersistenceKit re-export decisions for their owning zones and the coordinator, and the Swift `sqlite3_open*` calls in § 12.2 (7 production, 68 test). The `relates_to` entries name their documents by bare filename, so the published copy names no private path. The test files are `SQLiteInitOnceTests.swift` and `rust/src/sqlite_init_once_tests.rs`, seven T1 to T7 twins with the internal override seams (§ 10). Lane totals at this version, after `cipher-check-followups` below: Swift 261 default / 384 flagged; Rust 477 default / 482 harness-keyfile. The INTERFACE stays 1.17.0 and AGENTS 0.30.0 with this SPEC. Changelog name `cipher-check-followups` (K-392), folded into this version: the Rust `cipher_status_tests` functions take the snake_case names of their Swift twins; the Swift twins of the two formerly Rust-only tests are added (`theMessageEscapesTheSchemaName`, `theSeamAtOneDecidesWithoutRunningTheQuery`); V10, a denied `PRAGMA cipher_status` with `key` allowed, is tested in both ports (`aDeniedCipherStatusPragmaThrowsCipherStatusWithResultCodesAndNoKeyText` and `a_denied_cipher_status_pragma_throws_cipher_status_with_result_codes_and_no_key_text`); the Swift `CipherStatusCheckTests` file has 12 test functions and the Rust module 12 tests, with no one-sided test; the Swift and Rust headers name the vectors V1 to V10 and the twin naming. § 10 is updated to match.

### 1.16.0 -- 2026-10-22

- Minor. Changelog name `keyed-open-cipher-check`. Ruling R-245 closes K-333 and K-334. After every keying, a keyed open and the export read `PRAGMA <schema>.cipher_status` through the public `requireCipherActive(_:schema:)` (Rust `require_cipher_active`), and accept only the exact text `1`. `openRaw` (Rust `open_raw`) checks `main` after `PRAGMA key`, before any other statement. The export checks `encrypted` after the ATTACH and before `sqlcipher_export` (§ 5.1 step 8). Any other status refuses with `cipherInactive(schema:)` (Rust `CipherInactive { schema }`) and the pinned message of § 5.0. A status query that fails is the `sqlite` error of step `cipher status`, not this error. `cipher_version` is not a substitute, because it answers without a key. The check is permanent: the vendored SQLCipher stays unedited (R-245 item 1), and the check stays after any SQLCipher upgrade (R-245 item 4). The `PRAGMA key` failure and the cipher-status query failure carry SQLite's message with `; rc=<primary> extended=<extended>` appended, where the primary is `extended & 0xff`. Rust gives `rc=unavailable extended=unavailable` for a non-SQLite error from either. The malformed-key refusal carries no rc (K-334, ER-1). The new tests are in § 10: the Swift `CipherStatusCheckTests` file (9 test functions, default and flagged lanes) and the Rust `cipher_status_tests` module (11 tests, default and harness-keyfile lanes). §§ 5.0, 5.1, 6, 7, 10 and 12 are updated to match. The INTERFACE and AGENTS move to 1.16.0 and 0.29.0 with this SPEC.

### 1.15.0 -- 2026-10-22

- Minor. Changelog name `ee-swap-no-directory-delete`. The swap never deletes a directory (rulings R-213 and R-243). The pre-cleans of § 5.3 steps 1 and 2 follow § 7's removal rule in both ports: a regular file is removed, a symbolic link is unlinked and never followed, and a directory is left in place with its contents. Swift's two `FileManager.removeItem` pre-cleans are replaced; Rust already removed only files. § 5.3 step 1 runs in one order for `-wal` and then `-shm`, whether or not the original has that sibling (R-243 item 1): `lstat` the sidelined name; a directory there refuses the swap, which ends in S-1 with any sibling already moved moved back and the directory and its contents kept; anything else there is unlinked and the result discarded; then the original's sibling is probed and, if present, renamed to the sidelined name. The refusal's S-1 cause is exactly `could not clear {sidelined}: it is a directory`, the same bytes in both ports with no OS error text, with or without a sibling; it replaces `could not set aside {sibling}: File exists (os error 17)`. A sibling of any type, a directory included, is moved and never removed: a directory at the original's own `-wal` or `-shm` is moved to the sidelined name, handed to the trash seam in step 4, and reported by S-2a (R-243 item 3). A directory at a swap name makes the swap end in S-1 with the original at the canonical path, on every route to the swap: `migrate`, the public reporting swap, and the Rust `mootx01 upgrade` through PersistenceKit. M-4 refuses a directory at `<estate>.pre-encryption`, `<estate>.pre-encryption-wal` or `<estate>.pre-encryption-shm` as it does at the two `.encrypting` names, with `lstat`, in the five-name order, before step 1; the refusal is a new `migrate` refusal, so the bump is MINOR. The reporting swap and the Rust `mootx01 upgrade` route do not run M-4, and on them step 1 is the refusal. S-1 says that a path the unwind reports as kept on disk is removed by the next swap, whether or not that swap has a sibling to move onto the name, with the reason R-213 gives. The § 5 table note, § 5.3 steps 1 and 2, S-1, M-4, § 7, the error table, the § 10 vector rows and the § 12 rows for step 2 and the Rust upgrade route are updated to match. K-265 is closed (R-213 item 6, R-243). K-268 items 1 and 2 are applied: the § 3 `persistence-kit` row no longer says `aria-mcp` re-exports the module, and the § 12 row names PersistenceKit's `lib.rs` alone. The new tests are in § 10: the Swift `EncryptingDirGuardTests` suite (19 functions, 39 cases) and the Rust `encrypting_dir_guard_tests` (18 functions, twinned under R-14). Three tests are new with R-243: a directory at the sidelined name with no original sibling fails the reporting swap with the cause above, a stale regular file there is removed by a swap that lands, and a directory at the original's own `-wal` is moved and reported as kept. The INTERFACE and AGENTS move to 1.15.0 and 0.28.0 with this SPEC.

### 1.14.0 -- 2026-10-22

- Minor. Changelog name `install-key-repair`. Ruling R-237 (security review Finding 1; K-2, R-79): `repair_install_key` / `repairInstallKey` refuses a regular `db.key` it cannot read, with `InstallKeyUnavailable` at the key path and the key-file phrase `the key file cannot be read: <os>` (§ 8.7), and writes nothing; the file's bytes, mode and inode are unchanged. Such a file may hold a valid key different from the backup's, and repair cannot know, so it is never replaced. Repair replaces only a regular `db.key` of the wrong length; an absent file is recreated, an equal file is left, and a readable differing key is refused, as before. The checks before it (path, backup folder, record, supplied key) keep their order. Load (K-6) is unchanged: it still returns the backup key for an unreadable file and leaves it as found. Updated: the summary in § 1, the file-custody summary in § 8.1, K-2, K-6, the load note in § 8.5, the § 8.6b order-3 row (now two rows: regular, readable, wrong length, replaced; regular, unreadable, refused), a new § 8.6b paragraph on the refusal and the user's two ways forward (make the file readable, or move it aside), the § 8.6b platform note, the `installKeyExists` note, the § 8.7 `installKeyUnavailable` detail table (a row for the refusal), I-11, and the § 12 caller rows (`mootx01`'s `provide_install_key` is repair's first caller, and calls it when load reports `RestoredFromBackup`; repair replaces only a readable regular `db.key` of the wrong length and refuses an unreadable file, and `mootx01` reports that refusal without a preliminary key-file read). The test `repair_replaces_unreadable_key_file` / `repairReplacesUnreadableKeyFile` is now `repair_refuses_unreadable_key_file` / `repairRefusesUnreadableKeyFile`: a mode-`0000` `db.key` holding a valid differing key refuses; bytes, mode and inode unchanged; skipped under euid 0; the Swift test stays in the `MOOTX01_HARNESS_KEYFILE` lane (§ 10). The call has not been released, and no consumer has to change, so the bump is Minor (VERSIONING § 1.4; R-231 and R-204 precedent). The INTERFACE moves to 1.14.0 and AGENTS to 0.27.0 with this SPEC.

### 1.13.0 -- 2026-10-22

- Minor. Changelog name `ee-swap-unwind-parity`. The Swift `swapIntoPlace` now runs the unwind of S-1 as this SPEC and the Rust port state it. The siblings are moved back in reverse order; the encrypted copy is removed with its `-wal`, `-shm` and `-journal`, and a file already absent counts as removed; the aside link is removed only when the earlier steps succeeded. Every move-back and removal is attempted after an earlier one failed, and the aside link is kept after any failed step. The `swapFailed` detail is S-1's form, with the Rust cause and failure wording, and OS text reads `<strerror> (os error <n>)`. S-1 now says once that both ports implement this unwind and detail form, and the § 12 Swift divergence is removed. The Swift swap runs through an internal `SwapOps` seam (errno-returning rename, link and unlink closures, `.system` in production). `swapIntoPlace(original:encryptedCopy:ops:)` is internal, and no public signature changes. The five Swift seam vectors are in § 10 and in the tree (`Tests/EstateEncryptionTests/SwapSeamTests.swift`, default lane). K-263 and K-264 are closed. Ruling R-211 is cited at H-1, H-2 and in the INTERFACE "Compile conditions" beside K-8. The heading date of 1.12.1 is corrected from 2026-10-21 to 2026-10-22. The INTERFACE and AGENTS move to 1.13.0 and 0.26.0 with this SPEC.

### 1.12.1 -- 2026-10-22

- Patch. Changelog name `ee-swap-in-place`. Step 3 of the swap (§ 5.3) is one `rename()` onto the canonical path on every platform, and the canonical entry is never removed first. The Rust port's Windows removal (its `could not clear the canonical entry` detail) is gone: `std::fs::rename` replaces an existing destination there, as std documents, and no test runs on Windows. The unwind (S-1) runs its steps in order: it moves the siblings back in reverse and removes the encrypted copy with its `-wal`, `-shm` and `-journal`, attempting every move-back and every removal even after an earlier one failed, and it removes the aside link only when all of those succeeded. When an unwind step fails, `SwapFailed` keeps its cause and names the kept paths, in the detail form S-1 gives. I-1 now holds on every platform. § 4.1, § 8.6 and § 12 are reworded to match: no swap makes the canonical path missing now, and the R-93 guard refuses that state whatever produced it. Step 2 is unchanged. The Swift port is not changed; its unwind divergence is recorded in S-1 and § 12. The new Rust gate file `rust/src/swap_seam_tests.rs` is in § 10. The INTERFACE moves to 1.12.1 and AGENTS to 0.25.1 with this SPEC. Cites ruling R-211, which registers the Swift install-key harness fence beside K-8, H-1 and H-2 (no code change).

### 1.12.0 -- 2026-10-21

- Minor. Changelog name `install-key-repair`. Adds `repair_install_key` / `repairInstallKey` and `InstallKeyRepair` under ruling R-79 and ruling R-200 (§ 8.6b), as a second K-2 exception beside removal under ruling R-33. Records the ordered backup-authorisation checks, the Replaced / Recreated / Unchanged outcomes, the `0600` replacement by rename (atomic on POSIX by construction, not by test), its final-`lstat`/rename race and crash-left-temp residual, and reuse of existing errors. The same entry now also records the platform rule (Rust's directory sync is unix only and its failure is reported; POSIX rename replaces `db.key`; Windows `std::fs::rename` replaces an existing file and fails on a directory; Swift is Apple-only), the best-effort staging-temp cleanup (its unlink result is ignored, and the error returned is the one that stopped repair), the internal publish seam that production binds to rename, the failure-path test (Rust `repair_failure_after_staging_removes_the_temp_and_keeps_db_key`, Swift `repairFailureAfterStagingRemovesTempAndKeepsKeyFile`), and the by-construction or by-test classification of the guarantees (§ 8.6b, § 10). Updates K-6's load-only scope, I-11, custody surface and test-file lists, the twelve paired repair test vectors (§ 10), and § 12's caller handoff: no consumer calls repair yet, PersistenceKit re-exports it next under ruling R-34, and `mootx01` is the first caller. Swift's existing file-custody fence (K-8, H-1, H-2) includes repair; Swift product custody is the Keychain and has no unusable-file state. The INTERFACE moves to 1.12.0 with the SPEC. § 5 step 3 no longer says Windows `rename` refuses an existing destination: `std::fs::rename` replaces one there, and the step now states only that the Rust port removes the canonical entry first. A wording pass in the same version: the guarantee text says the tests sample the staged temp and the final entry, not every instant, in place of seeing only the ends of the sequence; the Windows publish note names only the `std::fs::rename` contract; the repair test table and the tested list qualify mode and inode assertions to unix.

### 1.11.3 -- 2026-10-20

- Patch. Changelog name `ee-spec-custody-path`, third revision (K-87). The § 12 consumer row opened "only `moot-mgr`'s resident host calls the product custody", which stopped being true when the direct-dependency wording was removed in 1.11.1. It now names every production Rust caller as the call graph shows it at the branch tip: the resident host's `start`, `mootx01`'s `provide_install_key`, GeniusLocusKit's `provide_new_estate_key` and `load_existing_key`, and PersistenceKit's `load_key`, and which of them create. The INTERFACE moves to 1.11.3 with the SPEC (R-2). No behavior or contract changed.

### 1.11.2 -- 2026-10-20

- Patch. Changelog name `ee-spec-custody-path`, second revision (K-84, K-85). The § 3 `moot-mgr` row and the § 12 consumer row said the host never creates a key. It does: under R-36 the host's start calls `create_install_key` when `load_install_key` returns `InstallKeyUnrecoverable` and nothing is at the key path (`resident_host.rs`, in `start`). Both rows now say so. The INTERFACE moves to 1.11.2 with the SPEC (R-2). No behavior or contract changed.

### 1.11.1 -- 2026-10-20

- Patch. Changelog name `ee-spec-custody-path`. The § 3 `moot-mgr` row and the § 12 consumer row said moot-mgr's Rust host depends on this crate directly. It does not: its manifest depends on PersistenceKit only, and `resident_host.rs` calls `persistence_kit::load_install_key` (and `InstallKeyBackup`, `InstallKeySource`, `install_key_path`, `create_install_key`) through PersistenceKit's re-exports (R-34, R-37). Both rows now say so and no longer promise a later removal. No behavior or contract changed; the INTERFACE names no moot-mgr dependency and is unchanged.

### 1.11.0 -- 2026-10-19

- Minor: a requirement tightens (T6 and T15 refuse inputs that passed), as the T13 tightening did in 1.9.0. Changelog name `preencryption-orphan-guard-3`. The R-93 guard's canonical probe follows symbolic links, with `stat` in both ports (§ 4.1 step 1, ruling R-123 item 1). A dangling symbolic link at the canonical path, and a symbolic link to a zero-length file, now refuse when the aside is present (T6, T15). A link to a non-empty regular file, a symbolic loop, a directory and any other entry pass. The aside probe (step 2) is unchanged. The aside builder joins a relative path to the current directory first in both ports, so the recovery text names an absolute path, and the same relative input gives the same text in both ports (ruling R-123 item 3; § 4.1, P-7). The refusal text and `MigrationError.preEncryptionOrphan` are unchanged. The vectors named in § 10 change with the behaviour. The § 12 install-key row said GeniusLocusKit `estate_open_posture` does not call `create_install_key`; it does, from `provide_new_estate_key`, and the row now says so. No public signature changed.

### 1.10.3 -- 2026-10-19

- Patch. Changelog name `export-failed-copy-cleanup`. The `convert` tools (`rust/examples/convert.rs`, `Examples/EstateEncryptionConvert/main.swift`) remove the destination the export created when the count after a successful export fails, then exit 1 with the error's text on stderr (§ 2, § 10). An export failure is unchanged, and the source is never touched. A read error in the headline counts (layer 4, V-3) now deletes the copy like every other failed layer, so `migrate` leaves no `<estate>.encrypting` after any verify failure, and the § 12 row that recorded the leftover copy is deleted. The step 0 refusal (§ 5.0) still deletes nothing. A writable_schema forgery that sets `type='TABLE'` is recorded in § 12 as defined behaviour (availability only). Test additions are named in § 10. No public signature changed.

### 1.10.2 -- 2026-10-19

- The text names no maintainer-tooling path: the four citations of maintainer tools and their guide now read "the maintainer tooling" or "a maintainer script" (ruling R-137, feature `ee-path-citations`). No behavior or contract changed.

### 1.10.1 -- 2026-10-19

- Every citation of a ruling names it as "ruling R-nn" and no longer by the private path of the rulings record (ruling R-136). Six lines changed; no behavior or contract changed.

### 1.10.0 -- 2026-10-19

Minor. Changelog name `export-rowid-r76`. Both exports gain the ROWID PASS, step
name `rowid`, between `sqlcipher_export()` and DETACH. It keeps the source rowids of
a keyless, index-less rowid table, which the engine renumbered (§ 5.1 step 8, § 10.1,
P-3). The step name joins the `sqlite(step, detail)` vocabulary (§ 6). The rowid
measurement is restated on SQLite 3.53.1 and SQLCipher 4.16.0, and the 3.39.4 figures
are withdrawn. § 10 names the rowid tests and the digest test. § 10.2 gains
`rowid-gap.sql` and the second default source of `cross-port.sh`. § 12 replaces the
defect row with the residuals of the pass. The pass gains the constraint checks of A1 to
A3 (§ 5.1 step 8): `ignore_check_constraints` ON for the pass, restored on every path; a
per-table verification whose mismatch fails at step `rowid` with `the rewritten rows of
<name> differ from the source` (§ 6); and SQLite's message for any other constraint error
at step `rowid`. § 10 and § 10.1 name the forgery, `sqlite_`, AUTOINCREMENT and
tripwire-precondition tests, and § 12 names their residuals. No public signature changes. The 1.9.0
entry and the entries before it are unchanged.

### 1.9.0 -- 2026-10-19

Minor. Adds requirements to the R-93 orphan guard and replaces how its aside path
is built in both ports; no existing requirement is removed.
(1) A zero-length regular file at the canonical path counts as missing: with an
aside present, the guard refuses it (§ 4.1 step 1, ruling 1, T13). A symbolic link
to a zero-length file is not a regular file, and passes (T15).
(2) Step 0 of § 4.1: the aside is built first, and when none is built the guard
makes no `lstat` (T18, T19).
(3) The aside is built by one guard-only builder in each port, with the rules and
vectors B1 to B12 of § 4.1. Empty and `.` components are dropped in both ports
(T16). A `..` is kept as written, so the kernel resolves it at the `lstat`, and a
symbolic link in a directory component is followed (T17). Swift no longer resolves
`..` as text through `standardizedFileURL`, and the guard no longer uses the private
Rust `sibling`. The P-7 port difference over these inputs is removed.
(4) The recovery text is the builder's path: Swift its String, Rust that path
through `display()`. The refusal message is unchanged (T10).
(5) § 3 and § 12 record the callers that run the guard today. The Rust
`decide_file_key` `Empty` arm does not call it. That gap is open: it belongs to the
PersistenceKit and GeniusLocusKit components, and this revision does not change it. The
non-UTF-8 recovery text on Linux is accepted (§ 12).

### 1.8.0 -- 2026-10-18

Minor. Adds one requirement to the backup record write and one to the removal
check, and widens the relative-`HOME` escape; no existing requirement is removed.
(1) A backup record whose hard link fails with `EPERM`, `EXDEV`, `ENOTSUP` or
`EOPNOTSUPP` is created at its name by an exclusive create (`O_WRONLY | O_CREAT |
O_EXCL | O_NOFOLLOW`, mode `0600`), written and fsynced; unix only. An existing
entry at the name is refused as `installKeyExists` and never followed or changed,
`EEXIST` and every other errno from the link never fall back, and a failure after
the create removes the record that call created (§ 8.3). The statement in the 1.7.0
entry that a filesystem without hard links fails the record write is superseded by
§ 8.3. (2) The removal check inspects each staging-temp name with `lstat`: a name
that holds anything but a regular file refuses with `installKeyUnavailable` at that
temp's path and the detail `the key backup staging temp is not a regular file`, and
an inspection failure refuses with `inspect the key backup staging temp: <os>`; in
both cases nothing is deleted (§ 8.6a step 3, § 8.7). (3) The relative-`HOME`
detail escapes the display escape set of § 7.1 (the bidirectional controls and
U+2028 and U+2029, as well as the C0 and C1 controls) as `\u{<lowercase hex>}` in
both ports (K-9, § 8.7). § 12 lists the Swift fallback's open of the record as
another open without `O_CLOEXEC`, and lists the fallback's non-atomic window (the
name is visible before its bytes are written, and a failed removal leaves the
partial record). § 10 names the new tests. No public signature changes.

### 1.7.1 -- 2026-10-18

Patch. `removeInstallKey` also deletes the staging temps of its record. The backup
folder is listed for them as a check, before anything is deleted, so a folder that
cannot be listed refuses with the key file and the record still in place (§ 8.6a,
step 3). After the key file and the record, each listed entry named exactly
`.<record name>.<16 lowercase hex>.tmp` is deleted (§ 8.6a, step 5); an absent
folder is success and nothing is created. The relative-`HOME` detail escapes each control
scalar as `\u{hex}` in both ports (§ 8.7). The create and load text states that a
record write that fails after the key file leaves the key file, and that every
later load reports `installKeyUnavailable` until the folder can hold the record
(§ 8.3, § 8.6). No requirement is removed.

### 1.7.0 -- 2026-10-18

Minor. Adds two requirements and changes the mechanism of the backup record write;
no existing requirement is removed. The backup record is written to a temp file in
the backup folder and published by a hard link that fails on any existing entry
(§ 8.3), so no path replaces a record: not the create path, and not the load path
that writes a missing record (§ 8.5, K-5). A filesystem without hard links fails the
record write with `installKeyUnavailable`. A `HOME` that is not an absolute path is
refused with `installKeyUnavailable` and the detail in § 8.7; `HOME` unset or empty is
unchanged (K-9). The key file write is unchanged (K-2). The swap forms named in the
0.10.0 and 1.0.0 entries below are not in the library; the reporting forms are the
current ones: `swapInEncryptedCopyReporting` (Swift) and `swap_in_encrypted_copy_reporting`
(Rust).

### 1.6.1 -- 2026-10-18

Patch. Text and one constant value; no requirement is added, removed or redefined
and no signature changes. The Rust port links the vendored SQLCipher 4.16.0 on
SQLite 3.53.1, the engine Swift links, through the `sqlcipher` crate
(`packages/libs/SQLCipher/rust`, rulings R-100 and R-101); the crypto provider
still differs (CommonCrypto in Swift, OpenSSL in Rust). The Rust floor
`SQLITE_VERSION_FLOOR` is 3_053_001, equal to Swift's `sqliteVersionFloor`; they
stay two constants, one named place per port (§ 5.0). Updated to match: the § 3
dependency row and engine paragraph, the § 5.0 table, the dependent-features
paragraph and the R-100 note, P-9 (the floors no longer differ), the § 10.2
introduction and G7, the Engine changes paragraph, and the § 12 row on the Rust
floor, which is removed. The vendored build does not define
`SQLITE_ENABLE_STAT4`, so ANALYZE creates `sqlite_stat1` and no `sqlite_stat4` in
either port (§ 10.1); the digest still skips a canonical `sqlite_stat4`, because a
file written by the 3.39.4 engine may carry one. The manifest guards (depth 1000,
escaped member names, the `\u0000` escape) stay as code, with the rationale that
SQLite 3.39 and 3.53 were measured to read these shapes differently, so refusing
them keeps the result independent of the SQLite release linked (§ 8.6). The
rowid-renumbering measurement of § 10.1 and § 12 is stated as made on SQLite 3.39.4
and was not repeated on 3.53.1. The 1.5.0 and earlier entries are unchanged and
record the state as of their versions.

### 1.6.0 -- 2026-10-18

Minor. Adds the Swift convert executable, the twin of the Rust `convert` example
(`Examples/EstateEncryptionConvert`, an executable target and not a product), with
`convert --verify <db> <key-hex>`; the Swift suite `Convert CLI` (`Tests/EstateEncryptionTests/ConvertCLITests.swift`)
runs it. `conformance/cross-port.sh` no longer depends on the benchmarks harness: it
builds both converters itself and checks the counts and the full content digest of
each port's output (§ 10, P-3). The § 12 row that said the script cannot run is
removed, the § 10 reuse paragraph states the present inputs, and the § 10 rows name
the Swift suite. `digest` stays Rust-only (§ 10.1).

### 1.5.1 -- 2026-10-18

Patch. Text only; no requirement changes. The scan's caller statements now match
the code. PersistenceKit's Rust `ensure_install_key` runs the scan after a failed
read and before any write, and has no production caller. The Swift directory forms
`createFirstKey(inDirectory:)` and `loadOrCreateKey(inDirectory:)` run it on the mint
branch only; the no-directory forms `createFirstKey()` and `loadOrCreateKey()` do not.
§ 3, § 8.6 and the § 12 `ensure_install_key` row say so. The § 12 row for `mootx01 upgrade` deleting a minted key (`rollback_minted_key`) is gone, and the § 3 `mootx01` row no longer says upgrade deletes a minted key: no such symbol or key delete is in `upgrade.rs`, which provisions through `provide_install_key`. The § 8.6 and § 3 statements about GeniusLocusKit's first-key path are per port. The 1.5.0 entry is unchanged
and records the state as of 1.5.0.

### 1.5.0 -- 2026-10-18

Minor. Adds the engine check (§ 5.0), which runs first in `migrate`,
`exportEncryptedCopy` (Rust `export_encrypted_copy`) and `verifyEncryptedCopy`
(Rust `verify_encrypted_copy`). It refuses a linked SQLite below the port's floor
(`sqliteVersionBelowFloor(linked:floor:)`, Rust `SqliteVersionBelowFloor { linked,
floor }`) and a linked build with no cipher (`cipherNotLinked`, Rust
`CipherNotLinked`). The floors are the versions each port links today: Swift
3.53.1 (3053001), Rust 3.39.4 (3039004). The section states the measured
evidence, the dependent SQLCipher 4 and JSON features, and why the floor is not a
lower number. Neither port uses a system SQLite; ruling R-89 says Swift does, and
that premise is false (§ 3, § 5.0, § 12). Adds the cross-port encrypted-format
fixture gate (§ 10.2): committed fixtures in `conformance/fixtures/encrypted-format/`,
G1 to G8 in both ordinary suites, and an env-gated generator in each port. Adds
the step 0 rows to § 5, § 5.1 and § 5.2, M-4 wording, P-9, I-14 and I-15, the
§ 6 rows and the `cipher check` step, the § 10 gate rows, and the § 12 rows for
R-89, R-100 and the Rust upgrade ordering. No existing signature
changes. A consumer that matches `MigrationError` exhaustively must handle the
two new cases. The Rust `mootx01 upgrade` runs its own sequence and runs the
engine check only inside the export, after it stops the daemon (§ 12).

### 1.4.0 -- 2026-10-18
Minor. Adds the encrypting-path directory guard (§ 5 M-4). `migrate` refuses a
directory at `<estate>.encrypting` or `<estate>.encrypting-journal` before it
removes or stops anything, and the refusal names that path. `MigrationError`
gains `encryptingPathIsDirectory(path:)` (Rust `EncryptingPathIsDirectory { path }`).
`removeDatabase` and `remove_database` leave a directory in place: only an entry
that is not a directory is removed, and a symbolic link is unlinked, never
followed (Swift changed; Rust already removed files only). Vectors T1 to T8
(§ 10) in both ports, and the Extra symlink case in both. No existing signature changes. A consumer that matches
`MigrationError` exhaustively must handle the new case. The Rust `mootx01 upgrade`
does not call `migrate` and is not covered by the guard (§ 12).

### 1.3.0 -- 2026-10-18
Minor. Adds the pre-encryption orphan guard (R-93). An estate whose canonical
file is missing while `<estate>.pre-encryption` exists is refused, and the
refusal names the aside as the recovery file. Swift
`EstateEncryptionMigrator.checkPreEncryptionOrphan(at:) throws` and Rust
`check_pre_encryption_orphan(path: &Path) -> MigrationResult<()>` are new;
`MigrationError` gains `preEncryptionOrphan(recovery:)` and
`PreEncryptionOrphan { recovery }`. No existing signature, error case or
classification changes.

- § 2: the tree lists `PreEncryptionOrphanTests.swift` and `src/pre_encryption_orphan_tests.rs`.
- § 3: the orphan guard has no caller yet (callers landed later; see § 3 and the 1.9.0 entry).
- § 4.1: new. The rule, the two probes, the refusal and the message. The aside is built from the last component of the canonical path, not by appending to its text, so a trailing `/.` or `/` refuses (T12).
- § 5.3 step 2: a cross-reference, and the note that the swap removes an earlier aside first.
- § 6: the error row; ER-2 adds the message to the byte-identical list; ER-3 names the unescaped recovery path.
- § 9: P-7, the port parity of the guard, with the inputs the two ports do not normalise the same way.
- § 10: two rows for the vectors T1 to T12, the T12 description, and the Windows note on T8.
- § 12: six gaps: no caller, a directory at the canonical path, the swap removing an earlier aside, a zero-length regular file at the canonical path, the window between the check and the create, and a non-UTF-8 aside name on Linux (Rust) (callers landed later; see § 3 and the 1.9.0 entry).
- Front matter: version and description.

### 1.2.0 -- 2026-10-18
Minor. The encrypted-estate scan of § 8.6 step 3 is public in both ports and compiled in the
default lane, with no fence. Rust `encrypted_estate_in(directory: &Path) -> MigrationResult<Option<String>>`
is at the crate root; Swift `EstateEncryptionMigrator.encryptedEstate(in: URL) throws -> String?`.
Behaviour is unchanged: the rules are R-78 as amended, and R-92 does not widen the blocking set. The scan returns
the lowest blocking direct entry name by raw bytes, or nothing. No existing signature or error
case changes.

- § 2: the tree lists `EncryptedEstateScanTests.swift` and `rust/tests/encrypted_estate_scan.rs`.
- § 3: the scan's callers today (Rust `create_install_key`; Swift `createInstallKey`, harness only), and the PersistenceKit mint paths that do not yet call it.
- § 8.6 step 3: names the published functions and their contract.
- § 8.9: the scan is not fenced in either port.
- § 10: two rows for the new tests; the counts gain the new tests, and the run sets the totals.
- § 12: a row for the manifest read on Windows in the R-78 scan; the R-78 row now names unix.
- Front matter: version and description.

### 1.1.0 -- 2026-10-18
Minor. The export gains a destination guard. It refuses a destination that is the
source or one of the source's `-wal`, `-shm` or `-journal` siblings, a link to the
source, and any entry already in the destination family (the destination and its
`-wal`, `-shm` and `-journal` siblings). An entry that cannot be checked is refused
too. When the export fails it removes only what it created. The library signatures
and error cases are unchanged: the refusals use the existing `sqlite` error with the
step `attach`.

- § 2: the tree lists `ExportDestinationTests.swift` and `src/export_destination_tests.rs`.
- § 5 step 1 and § 7: `remove_database` / `removeDatabase(at:)` now removes the
  `-journal` sibling as well as the file, `-wal` and `-shm`, best effort. Every
  caller removes a database copy the code owns, so the journal belongs with it.
  Migrate's pre-clean of a stale `<estate>.encrypting` copy calls it, so a stale
  `-journal` beside the copy goes too, before step 3 would refuse it. No
  signature changes.
- § 5 row 3 and § 5.1: the export runs nine ordered steps. Steps 1 to 5 open,
  create and remove nothing. Step 4 refuses a destination that is the source or a
  sibling of it, by resolved path and by device and inode. Step 5 checks the
  destination family with `lstat`: an entry found is refused with the
  already-exists detail, and an `lstat` failure other than absence is refused with
  the could-not-be-checked detail. Step 7 creates the destination exclusively
  (`O_CREAT | O_EXCL`; Swift adds `O_NOFOLLOW`; mode 0644), then compares the new
  file's device and inode with the source and its `-wal`, `-shm` and `-journal`.
  On a match it removes the file it just created and refuses with the step 4
  detail. That catches a case variant of an absent source sibling on a
  case-insensitive volume, which step 4's path comparison cannot see. Step 7 then
  records which siblings were absent. Step 9 removes the created destination and each of
  `-wal`, `-shm` and `-journal` that was absent at step 7. The seven-step list is
  replaced.
- § 6: the `sqlite` row covers the step 4 same-file refusal, the step 5
  already-exists and could-not-be-checked refusals, the step 7 could-not-be-created
  refusal, and Rust's NUL refusal at step 8.
- § 9 P-5 and § 12: the trailing-NUL divergence refers to steps 6 and 8.
- § 10: rows for the Rust and Swift export destination tests; the convert CLI row
  lists its five export refusal tests; the key-custody counts are updated.
- § 11: I-13 states the no-write, no-remove rule over the destination family.
- ER-2 gives the four step 4, 5 and 7 details, which are identical in both ports and
  asserted in both; the first two are also asserted through `convert_cli`.

### 1.0.5 -- 2026-10-18
Patch. Documents only; no code, signature or behaviour changes.

- § 4: `install --no-encrypt` on a path whose `ciphertext` result means "could
  not be checked" says the estate "cannot be checked" rather than that it is
  already encrypted. This matches the shipped `mootx01` text in both ports
  (`InstallCommand.swift`, `install_no_encrypt_posture.rs`).

### 1.0.4 -- 2026-10-18
Patch. Documents and tests only. The library code is unchanged from 1.0.3 except
for comments: no signature, error case or behaviour changes.

- The R-78 create scan (§ 8.6 step 3) recognises a top-level database by a name
  ending in `.sqlite` only, case-sensitively and by raw bytes. The constant is
  `ESTATE_DATABASE_SUFFIX` (Rust) and `estateDatabaseSuffix` (Swift). A name
  ending in `.sqlite3` or `.db` is not a candidate and never blocks a create,
  whatever its bytes (§ 8.6 (b), § 12 R-78).
- § 8.6 (b) states the store list, describes the geometry-normalization sibling
  as an unkeyed plaintext copy the scan does not read, and gives the `.db`
  position: no production writer and not scanned, so a Windows `Thumbs.db` does
  not refuse the first key. The `Empty` test names `-wal` and `-journal` alike,
  as § 4 does.
- § 8.6 (b) and the § 12 R-78 row no longer say that no store lives under another
  extension. `<name>.sqlite.encrypting` is ciphertext and is not a candidate; a
  stale copy does not block the first key (ruling R-78). Nothing is
  stranded, and § 8.6 (b) cites the migrate and swap lines in both ports. The
  geometry paragraph names the `db.key` check as Rust's skip and says why an estate
  with no `db.key` makes no keyed sibling.
- § 8.7 and the § 10 and § 12 rows name the same suffix set. The § 10 rows name
  the R-78 tests that exist in each port. Counts measured on this version: Swift
  default lane 91, flagged lane 178; Rust 239 default (169 library, 8
  `convert_cli`, 62 `digest`), 244 with `harness-keyfile` (174, 8, 62).
- Tests: the R-78 tests in both ports assert the `.sqlite`-only rule. A
  ciphertext `.sqlite3`, `.db` or `Thumbs.db`, the geometry sibling and a stale
  `.sqlite.encrypting` copy do not block, and the lowest blocking name is
  reported by raw bytes. The Swift `nonStoreSiblingsDoNotBlock` test asserts each
  sibling's bytes are left as found, and it names `estate.db.key`, as the Rust
  test does. Both ports now pin the symlink cases through the create entry point:
  a dangling link, a link to a directory and a link to a zero-length file named
  `x.sqlite` refuse and are named, and a link to a plaintext database does not
  block. Swift gains the queue and import-shard refusal, the twin of the Rust test
  of that name.

### 1.0.3 -- 2026-10-18
Patch. No library signature, library error case or library behaviour changes.
The `convert` example's key handling changes, and so does its exit status for
a count failure. A malformed key-hex is refused before the source is opened or
the destination created, with exit 2 and a fixed stderr line that does not repeat
the argument; it used to panic (exit 101), and a non-UTF-8 argument used to have
its text quoted in the panic. A count failure after a successful export exits 1
with the error's text, where it used to panic (exit 101). The key-hex decoder
moved from `examples/digest.rs` to `examples/common/key_hex.rs`, which both
examples include. Both read their arguments as OS strings. `rust/tests/convert_cli.rs`
(8 tests, the last one a non-UTF-8 key argument) runs the built `convert`
binary. Rust counts are 228 by default and 233 with `harness-keyfile`.

### 1.0.1 -- 2026-10-18
Patch. No public signature, error case or observable behaviour changes. The two
helpers named below are not public (Swift `internal`, Rust `pub(crate)`), so the
INTERFACE takes the same PATCH bump and no public API line changes.
- § 6 ER-1: each port has one helper that is the only builder of key hex in SQL,
  Swift `rawKeyLiteral(forKeyHex:)` and Rust `raw_key_literal`. It returns the
  quoted literal `"x'<hex>'"` for exactly 64 ASCII hex digits, checked as bytes,
  in either case with the case kept. Every other input, the empty string
  included, is refused with the `keying` error and its fixed detail, before any
  SQL or file work, and the error never carries the key. Swift `openRaw` and
  `exportEncryptedCopy` and Rust `open_raw` and `export_encrypted_copy` all route
  through it and splice the returned literal into `PRAGMA key` and
  `ATTACH ... KEY`. The Swift private `isRawKeyHex`, the Swift export's
  `key.count` guard and the Rust `refuse_wrong_key_length` are gone. Swift
  `keyFormRefusal()` remains, called only by the helper.
- § 5.1 step 2, § 7 and the § 12 ER-1 row name the helper and say "64 ASCII hex
  digits" where they said "64 hex characters". § 2 lists the two new test files.
- § 10 gains the Swift raw key literal row (2 tests, 14 cases) and the Rust raw
  key literal row (14 tests; `mod raw_key_literal_tests;` in `lib.rs`).
- § 10 counts, measured on this change: Swift default lane 91 (from 89), flagged
  lane 163 (from 161); Rust 220 default (158 library and 62 `digest`, from 206)
  and 225 with `harness-keyfile` (163 and 62, from 211).

### 1.0.0 -- 2026-10-18
Removed. Removing a public function breaks any direct caller, so the version is
a MAJOR bump (ruling, 2026-10-17 08:19). No caller exists outside the
library: PersistenceKit and `mootx01` call the reporting forms, checked with a
repository-wide search of both ports.
- Swift `EstateEncryptionMigrator.swapInEncryptedCopy`, the old form.
- Rust `swap_in_encrypted_copy`, the old form.
- The § 12 row for the old forms, and the § 12 row that said no consumer shows
  the sibling outcomes. The second row is closed by the next item.

Changed:
- § 5.3 step 1: each sibling is checked with `lstat`, which does not follow
  links, instead of an existence check that does. A dangling or looping link
  is found and moved as a sibling. A sibling whose `lstat` fails other than
  with not found is treated as present. If its move fails, the swap unwinds
  (S-1).
- § 5.3 step 4: one rule set for the original and for each sibling, in both
  ports. A seam that throws, or that returns its input, leaves the file
  untrashed at its input path. A seam that returns another path is checked by
  `lstat` of the input path. The file counts as trashed only when that `lstat`
  fails with not found. Any other result leaves it untrashed at the input path
  (ruling, 2026-10-17 03:27).
- § 5.3 consumer effect: `mootx01 upgrade` prints one
  `    Also STILL UNENCRYPTED: <path>` line per moved sibling, after the
  original's notice, in both ports. The line names the sibling's untrashed
  path, or its trashed location when it has no untrashed path. A sibling with
  neither path prints nothing. This closes the § 12 row about sibling outcomes.
  Both ports pass the sibling list from the swap outcome to the printer.
- § 5.4 and § 12: a `systemTrash` with a nil result URL is reported as
  untrashed at its input path. This is defined behaviour, not a gap.
- § 10: T6 is removed with the old form. T7 to T10 are added in both ports.
  T8, T9 and T10 in Rust are `#[cfg(unix)]`. T9 is a seam that answers with the
  canonical path of a file it did not move. T10 is an `lstat` failure other than
  not found, which reports the file untrashed. The Rust tests
  `swap_places_ciphertext_at_canonical_path_and_retains_plaintext_aside` and
  `failed_swap_unwinds_to_the_plaintext_original` call the reporting form.
- § 10 counts, measured on the merged result: Swift default lane 89, flagged
  lane 161; Rust 206 default (144 library and 62 `digest`) and 211 with
  `harness-keyfile` (149 and 62).

### 0.14.0 -- 2026-10-18
- Create refuses over an encrypted estate (R-78 as amended 2026-10-17 06:29;
  § 6, § 8.6, § 8.7, § 12). `createInstallKey` / `create_install_key` scans the
  key directory before it makes a key. When the key file and its backup are both
  absent, and the directory holds an `estate.json` whose top-level `encryption`
  member is `"encrypted"`, or a `*.sqlite` estate database that classifies
  `ciphertext`, the call refuses with `installKeyMissingForEncryptedEstate` and
  writes nothing: no key file, no backup record and no backup folder. The error
  names the lowest blocking entry by raw name bytes. Every other entry
  (`.DS_Store`, READMEs, other extensions, sidecars, subdirectories) is skipped
  unread. A manifest that cannot be read, a link at `estate.json`, or one over
  65536 bytes is `installKeyUnavailable`. A missing directory holds nothing; a
  listing that fails is `installKeyUnavailable` at the directory, as in § 8.6a.
  An empty directory path is scanned as `.`.
- The manifest check drops one leading UTF-8 byte-order mark, reads at most
  65537 bytes, and refuses as `installKeyUnavailable` a member name holding an
  escape sequence, a string holding the escape `\u0000`, or nesting deeper than
  1000 levels. The two ports link different SQLite versions (3.39 in Rust, 3.53
  in Swift), which disagree on exactly those three inputs; the refusal keeps the
  ports in agreement.
- § 8.6: the create steps are reordered in both ports. Step 2 validates an
  existing backup folder and checks for a record without creating the folder;
  before this version Swift created the folder before the record check. Step 3
  is the new scan. The steps that follow are unchanged.
- New error case (minor version): Swift
  `installKeyMissingForEncryptedEstate(path:backup:estate:)` and Rust
  `InstallKeyMissingForEncryptedEstate { path, backup, estate }`. The message is
  in § 8.7 and is byte-identical in both ports. The `estate` field is not escaped
  (§ 12).
- § 12: a new residual names what the scan does not see (other database names,
  subdirectories, an estate written after the scan). PersistenceKit's Rust
  `ensure_install_key` does not route through the check yet (§ 8.6).
- § 10 counts from the merged-tree runs (export-keyhex and digest-r76
  included): Swift default lane 86, flagged lane 158 (run summary, each
  parameterized test once); Rust 202 default (140 library and 62 `digest`) and
  207 with `harness-keyfile` (145 and 62). The key custody rows
  name the R-78 tests.
- Numbered 0.14.0 after digest-r76 (0.12.0) and export-keyhex (0.13.0).
  INTERFACE 0.14.0 and AGENTS 0.12.0 follow.

### 0.13.0 -- 2026-10-18
- § 5.1: the export checks the key length before it opens the source, in both
  ports, with `sqlite(step: "keying")` and the detail `openRaw` and `open_raw`
  give (ruling 2026-10-17). The steps are renumbered: 1 source, 2 key, 3
  destination refusals, 4 open and checkpoint, 5 ATTACH, 6 `sqlcipher_export`,
  7 DETACH. Steps 1 to 3 create and remove nothing.
- § 5.1: Rust refuses an empty destination path at step 3, before the source is
  opened, with `sqlite(step: "attach")` and the detail `unrecognized token: "'"`,
  the text Swift gives (ruling 2026-10-17). Rust's non-UTF-8 refusal is at the
  same step, and the cleanup sentence now covers steps 4 to 7 only.
- § 6 ER-1 and § 7: both exports refuse a wrong-length key through the helper
  that `openRaw` and `open_raw` use (Swift `keyFormRefusal()`, Rust
  `refuse_wrong_key_length`). § 7 no longer says the export skips the key length.
- § 9 P-5: the empty-destination difference is closed. The side-effects
  sentence is stated for a NUL only. The trailing NUL that Foundation drops from
  a Swift URL is the difference that remains.
- § 10: new rows for `rust/src/export_key_tests.rs` (7 tests) and
  `ExportKeyLengthTests.swift` (6 tests, 14 cases). Counts: Swift default lane
  85, flagged lane 132; Rust 177 default (115 library and 62 `digest`), 182
  with `harness-keyfile` (120 and 62), the 0.12.0 digest tests included.
- § 12: the empty-destination row is rewritten to the trailing-NUL difference,
  which stays open. ER-1 names both exports among the key refusals.
- § 2: the module map lists `ExportKeyLengthTests.swift`,
  `OpenRawKeyHexTests.swift`, `rust/src/open_raw_key_tests.rs` and
  `rust/src/export_key_tests.rs`.

### 0.12.0 -- 2026-10-17
- Content digest, ruling R-76 (§ 2, § 10, § 10.1, P-3, § 12). The digest folds
  each rowid (0x1d after it), the `sqlite_master` definitions (type, name,
  tbl_name, sql), and the `sqlite_sequence` rows through a sequence digest that
  starts with 0x00 when the table is absent. TOTAL folds the schema digest, each
  table and the sequence digest, in that order. Every digest value changes.
- Reserved names are those beginning `sqlite_`, compared ASCII case-insensitively.
  The `LIKE 'sqlite_%'` filter is gone from the digest, so user tables such as
  `sqlite1` and `SQLiteCache` are listed and folded. A reserved-name object is
  skipped only when it is a known internal object (`sqlite_sequence`,
  `sqlite_stat1` and `sqlite_stat4` with exactly SQLite's own `tbl_name` and
  `sql`, or an index `sqlite_autoindex_*` with NULL sql); any other fails the
  digest with an error naming it, because a file built with `writable_schema`
  can carry one that SQLite loads, and a name-only allow-list let such a file
  hide content in a table declared `sqlite_stat4(payload)` or
  `sqlite_sequence(name,seq,secret)`. The canonical `sql` texts are taken from
  the bundled SQLite 3.39.4 and listed in § 10.1; the legacy `sqlite_stat2` and
  `sqlite_stat3` are rejected. The rows of a canonical `sqlite_stat1` or
  `sqlite_stat4` are not folded (§ 10.1, open for an operator ruling). Rows are read with
  ORDER BY: the rowid for a rowid table, and for a WITHOUT ROWID table the key
  columns of its primary-key index with that index's collation and direction. A
  table whose rowid cannot be read (all of `rowid`, `_rowid_` and `oid` are
  columns) fails the digest, and so does a table whose name is not valid UTF-8.
  Object types and names are read as raw bytes and must be stored as TEXT. A
  `sqlite_master` row whose type is not exactly `table`, `index`, `view` or `trigger` fails the digest:
  SQLite loads a row typed `TABLE` as a table, which the table list would skip. Every read names the `main` schema. The key argument is exactly 64 hex digits; anything else prints a
  fixed message and exits 2 instead of panicking with the key in stderr.
- The output gains a `SCHEMA` line before the tables and a `SEQUENCE` line after
  them. `TOTAL` stays the last line.
- § 10.1 gains the AUTOINCREMENT, WITHOUT ROWID, collated-key and
  descending-key vectors and the SCHEMA, SEQUENCE and TOTAL lines of the
  two-table database. The literals were computed independently of the Rust code.
- The digest is Rust-only by design (R-76, § 10.1 Scope).
- Export finding (§ 10.1 "Rowids through the export", § 12): the export renumbers
  the rowids of a rowid table with no INTEGER PRIMARY KEY and no index, observed
  on a file fixture. The digest now fails such a conversion, which is a reported
  defect. P-3 states it. The export is not changed.
- § 10 counts, measured on this version with the 0.11.2 changes included: Rust
  170 default (108 library and 62 `digest` tests) and 175 with `harness-keyfile`
  (113 and 62). The Swift counts, 79 and 126, are unchanged.

### 0.11.2 -- 2026-10-17
- § 5.1: Swift refuses a destination whose `path(percentEncoded: false)` holds a
  NUL or is empty, between steps 1 and 2, with `sqlite(step: "attach")` and the
  detail Rust's ATTACH reports for the same path: `unrecognized token: "<literal>"`,
  the literal cut at the NUL with single quotes doubled (ruling 2026-10-17).
- ER-1 (§ 12): the NUL-destination sentence states one outcome for both ports.
  Rust's ATTACH fails at `attach` and quotes the path up to the NUL; Swift refuses
  before opening the source and builds the same detail. Neither carries key text.
  `exportEncryptedCopy` joins the row's "Where" list. A new § 12 row records that
  Rust does not refuse an empty destination path, and that a trailing NUL
  Foundation drops from a Swift URL cannot be refused in Swift.
- § 6 and § 9 P-5 name the Swift refusal; P-5 states that both ports report the
  same `attach` detail for a NUL in the destination and that Rust has opened and
  checkpointed the source first, where Swift refuses before opening it.
- V-4 and § 9 P-5: both quoters double every quote by scalar in Swift (not by
  Character, which missed a quote joined to a following U+0301) and by byte in
  Rust.
- § 10 names `export_refuses_a_destination_with_a_nul_and_leaks_no_key` (four
  paths) and `aDestinationWithANulIsRefusedAndLeaksNoKey` (five paths; the Swift
  suite `SQLite error text` holds 3 tests), the quoter vectors beside U+0301 and
  U+0600, `pathQuoterDoublesEverySingleQuote`, and the export to a name with a
  quote before U+0301 in both ports.
- § 10 states what the FIFO tests show: the outcome, and that the call returns.
  Neither checks whether the entry was opened, and removing the `lstat` refusal of
  a non-regular entry fails no test in either port. The tests are renamed to
  `detection_names_a_fifo_ciphertext_and_returns` and
  `aFifoIsCiphertextAndDetectionReturns`, and the "C-4 gate" label is removed
  (ruling 2026-10-17: no gate observes the open). The link-to-FIFO tests are the
  gate for `O_NONBLOCK`.
- § 10 counts, measured on this version with the 0.11.1 key refusal tests
  included: Swift default lane 79, flagged lane 126 (from the run summary,
  which counts each parameterized test once); Rust 125 default (108 library
  and 17 `digest`) and 130 with `harness-keyfile` (113 and 17).

### 0.11.1 -- 2026-10-17
- Key text refusal (§ 6 ER-1, § 7, § 12): Swift `openRaw(path:keyHex:)` refuses a
  `keyHex` that is not 64 hex characters before the open, and Rust `open_raw`
  refuses a key that is not 32 bytes before the open. Both throw the existing
  `sqlite` error with step `keying` and detail `the key is not a 32-byte raw
  key`. Nothing is created and no SQL runs. `key_hex` emits only hex, so the
  `PRAGMA key` statement carries only hex in both ports, and the § 12 row
  closes that part. A non-hex `keyHex` keyed the file as a passphrase,
  and a quote in it injected SQL. The refusal uses the existing `sqlite` case,
  so this is a patch: no public signature or error case is added.
- § 7: `verificationCounts`, `schemaObjects`, `allTableCounts` and
  `assertIntegrity`, and so `verifyEncryptedCopy` and `migrate`, refuse a key of
  the wrong form at their first keyed open. `exportEncryptedCopy` does not
  check the key length.
- § 10 gains `OpenRawKeyHexTests.swift` (10 test cases, default lane) and
  `rust/src/open_raw_key_tests.rs` (5 tests). Counts: Swift 76 default and 123
  flagged, from the run summary, which counts each parameterized test once. Rust
  123 default (106 library and 17 `digest`) and 128 with `harness-keyfile` (111
  and 17), measured on this change.

### 0.11.0 -- 2026-10-17
- Content digest (§ 10.1, P-3): each value folds a tag equal to its SQLite
  storage class, then its payload. INTEGER is 8 bytes big-endian, REAL is its
  IEEE-754 bit pattern, TEXT and BLOB are length-prefixed, and NULL is the tag
  alone. INTEGER 1 and REAL 1.0, and TEXT `1` and BLOB x'31', no longer fold to
  the same bytes. The ruling of 2026-10-16 23:59. Digests
  are never stored, so the change needs no migration.
- § 2 and P-3 cite § 10.1. § 10 gains the row `Digest tests`. The example's tests
  run under `cargo test`, so the § 10 Rust counts are 118 default (101 library
  tests and 17 `digest` example tests) and 123 with `harness-keyfile` (106 and 17).
  The Swift counts, 69 and 116, are unchanged.
- § 10.1 gains digest-level vectors: the eight literals of the example's test
  module, each with the fixture it was computed from. It gains a paragraph on
  what the digest does not fold and on FNV-1a 64's collision limit. Table names
  are ordered by SQLite's BINARY collation, which is UTF-8 byte order for a
  UTF-8 estate.

### 0.10.0 -- 2026-10-17
- Swap outcome (§ 5.3, S-2a, S-3, § 10, § 12): `swapInEncryptedCopyReporting`
  (Swift) and `swap_in_encrypted_copy_reporting` (Rust) are new. They return
  `SwapFiles`: the original's outcome and one `SiblingOutcome` per moved `-wal`
  or `-shm`. Both ports classify a seam that returns its input as untrashed, and
  both hand the siblings to the seam even when the trash of the aside original
  fails. `migrate` uses this form and copies `siblings` into `SwapOutcome`.
- § 10 counts: Swift default 69 and flagged 116 (`Swap outcome reporting` 6
  tests); Rust 101 default and 106 with `harness-keyfile` (5 new in `tests.rs`).
  Swift `SwapOutcome` gains `siblings` and is `Equatable`.
- Consumer effect (§ 5.3): Swift `migrate` with a retaining seam now reports
  `untrashedOriginalPath`, so `mootx01 upgrade` prints its STILL UNENCRYPTED
  notice in that case. macOS with `systemTrash` is unchanged, except for a nil
  result URL (§ 12).
- The old forms `swapInEncryptedCopy` and `swap_in_encrypted_copy` keep their
  0.9.0 signature and behaviour, and are scheduled for removal once PersistenceKit
  has switched to the reporting form (ruling, 2026-10-17 00:11). § 12
  keeps their two gaps until then. The § 12 rows for S-3 and S-2a are replaced
  by one row for the old forms, which states their removal. Two rows are added:
  no consumer shows sibling outcomes, and `systemTrash` with a nil result URL.

### 0.9.0 -- 2026-10-17
- Classification of a path that `lstat` cannot check (§ 4 C-2, C-4 step 1, I-3,
  § 12): a failure that reports not found is `absent`, and any other failure is
  `ciphertext`. Before this version both ports reported `absent` for every failed
  `lstat`. The § 4 state table has a row for the new case. A caller no longer
  creates an estate at such a path (§ 4), and § 4 states what each port's
  `EstateOpenPosture` and the `mootx01` commands do with the result. The § 12
  row for an unchecked path is removed.
- Windows: a path under a regular file is `absent`, because the OS reports not
  found there; unix reports `ciphertext`. C-4 step 1 states the difference. It is
  not a § 12 row, because the rule applies as written.
- Error text (ER-1, § 6, § 12): Rust `exec` and the ATTACH of
  `export_encrypted_copy` report SQLite's message through `sqlite_message`, so
  the statement and its offset are no longer in `detail`. Swift `exec` is
  unchanged. The § 12 row for the Rust text is replaced by a residual row for
  both ports: SQLite's message can quote a token near a syntax error. The row
  records that Swift keying reports `sqlite3_errmsg(db)`, that an embedded NUL
  in the ATTACH destination path stops the parse inside the path literal before
  the key, and that a non-hex `keyHex` passed to the public Swift `openRaw`
  makes the PRAGMA fail to parse.
- § 9 P-6 states that both ports share the `lstat` failure rule.
- § 10 names the new tests and counts: Swift default 63 and flagged 110
  (`Estate file state` 20 tests, `SQLite error text` 1); Rust 96 default and 101
  with `harness-keyfile` (`tests.rs` at 49).

### 0.8.1 -- 2026-10-16
- Comment review (comment-review-1016), no behaviour change. § 10 names the
  renamed tests: `schema_mismatch_escapes_each_missing_object` (Rust) and
  `install_key_directory_in_use_text_renders_the_full_message` (Rust). No rule,
  case, field or gap changes; the source comments now cite the § 12 rows they
  describe (S-2a, S-3, C-2, I-3).

### 0.8.0 -- 2026-10-16
- Quoted list entries (R-67, both ports, § 7.1): `quotedForDisplay` /
  `quoted_for_display` is new. It applies the display escape, writes each `"` as
  `\"`, and wraps the entry in `"`. Each entry of a joined list is quoted, not
  bare: the table counts (`tableCountsDescription` / `table_counts_description`),
  the schema-object mismatch lists, and the `integrity_check` findings, joined by
  `; ` (an empty result reads `no result rows`). The `integrity_check` detail is
  escaped once, by the new private constructor `sqliteErrorEscapedDetail` /
  `sqlite_error_escaped_detail` (§ 6 ER-3). The quoting vectors are in § 7.1.
- Consumer-visible: the text of the table-count, schema-object and
  `integrity_check` error details changes, because each entry is quoted. No case
  or field changes, and the detail text is for diagnosis only (ER-2).
- Classification open (R-67, § 4 C-4 step 4, § 9 P-6): the header open adds
  `O_NOCTTY`. Swift `estateHeaderOpenFlags` is `O_RDONLY | O_NONBLOCK | O_NOCTTY |
  O_CLOEXEC`; Rust `ESTATE_HEADER_OPEN_FLAGS` is `O_NONBLOCK | O_NOCTTY`, with std
  adding `O_CLOEXEC`. The key-file opens are unchanged. Step 5 refuses a terminal
  before any read.
- § 4 C-4: a note that steps 1 and 4 are separate calls, so the path can change
  between them, and what the gates decide in that window; and that step 4 opens a
  device before step 5 refuses it, so for a device the open and the close run
  first.
- § 12: the row for joined display lists is removed, since 0.8.0 fixes it. The
  row for the classification open is removed as a row of its own. Its
  controlling-terminal half is fixed by `O_NOCTTY`. Its open-before-gate half (a
  device the link reaches is opened and closed before the regular-file check) is
  not fixed, and moves into the widened link-race row. That row covers the window
  between the `lstat` (step 1) and the open (step 4), states the open and close
  side effects and the assumption behind the residual, and remains a residual
  (R-55 follow-up P3, R-67). The Linux `open_flags` row lists `O_NOCTTY` 0o400 and
  the Darwin value.
- § 10 names the new tests and counts: Swift default 60 and flagged 107 (suite
  `DisplayEscapeTests` 16, `EscapedErrorTextTests` 7, `EstateFileStateTests` 18);
  Rust 93 default and 98 with `harness-keyfile` (`tests.rs` at 46, including
  `assert_integrity_escapes_each_finding_once`).
- § 6 ER-3 and the `sqlite` row, § 7 (table counts are quoted, not escaped), and
  § 9 P-4 and P-6 follow the above. Front matter `description` names R-67.

### 0.7.0 -- 2026-10-16
- Display escape (new, both ports, § 7.1): `escapedForDisplay` /
  `escaped_for_display` escapes a backslash and the scalars of the escape set as
  `\u{XXXX}`. It is applied once, at construction, to the `step` and `detail` of
  every `sqlite` error (ER-3), to table names in `tableCountsDescription` /
  `table_counts_description` (sorted by raw bytes first, then escaped), and to
  each schema-object mismatch entry. The mismatch text is the same in both
  ports: `<n> schema objects; missing from copy: <entries>` and `<n> schema
  objects; not in source: <entries>`, entries space-joined. The Rust `Debug`
  array is gone. `description` and `Display` print the stored text unchanged.
- Rust `sql_quoted` takes `&str` (was `&Path`). The Rust export refuses a
  destination that is not valid UTF-8, with `sqlite(step: "attach")`, between
  steps 1 and 2 of § 5.1, so nothing is created or removed. Swift needs no change
  (§ 9 P-5). The persistence-kit re-export keeps the name.
- Classification (§ 4, C-3, C-4): C-4 is now the eight-step reading order. A
  symbolic link is opened with `O_NONBLOCK`, and `fstat` must find a regular
  file before any byte is read. A sibling `-wal` or `-journal` must be absent or
  a zero-length regular file with one link (`st_nlink == 1` on unix), so a
  hard-linked sibling makes an empty estate `ciphertext`. Rows 114, 115, 119,
  120, 122, 123 and 124 of the § 4 table follow.
- Consumer-visible changes:
  - Swift: a dangling symbolic link, and a symbolic link to a directory, were
    `absent`. They are now `ciphertext`, as in Rust.
  - Swift: a failed `lstat` of the path was `ciphertext`. It is now `absent`, as
    in Rust. The § 12 gap for an unchecked path stays open in both ports.
  - Both: a symbolic link to a FIFO, socket, device or directory is `ciphertext`
    without a read. A FIFO that yielded 16 bytes of the magic was classified as
    `plaintext`; it is now `ciphertext`.
  - Both: an empty estate with a hard-linked `-wal` or `-journal` was `empty`; it
    is now `ciphertext` (R-55).
- Descriptor flags: the header open and the key-file read carry `O_CLOEXEC`
  (Swift `estateHeaderOpenFlags` and `keyFileOpenFlags`, tested; Rust std opens).
  § 9 P-6 states the rule.
- § 12: closed the rows for Swift's symbolic-link classification, the hard-linked
  sibling, the FIFO header read, and Swift's missing `O_CLOEXEC` in the header and
  key-file reads. Added open rows for caller-supplied paths in errors (not
  escaped), `InstallKeyDirectoryInUse.entry` (not escaped, both ports) and Swift
  `writeExclusive` (no `O_CLOEXEC`). Kept open: the lstat-failure gap, the R-55
  refusal text (a caller duty) and the post-classification link residual.
- § 2 lists `EstateNameEscapeTests.swift` and `TableNameQuotingTests.swift`.
  The layout had omitted `TableNameQuotingTests.swift`.
- § 10 names the new tests and counts: Swift 56 default and 103 flagged; Rust
  88 default and 93 with `harness-keyfile`. Leg (4) of the non-UTF-8 test runs
  only where the file system accepts the name, and under `make check-linux`,
  which is run by hand.
- § 9 gains P-4 (escape), P-5 (path types) and P-6 (descriptor and link gates).
  § 11 I-3 states the sibling rule.
- § 12, two open rows added (still 0.7.0; no new version): the joined display
  lists (F1), where the space and `=` are outside the escape set, so one name
  can pose as several entries in `tableCountsDescription` /
  `table_counts_description` and the schema-object lists; and the classification
  open (F2), which has no `O_NOCTTY` in Rust `detect_estate_file_state` (Linux)
  or Swift `estateHeaderOpenFlags` (noted only). Neither is fixed. F1's fix
  changes the escape set and needs a ruling.

### 0.6.0 -- 2026-10-16
- R-55: `empty` also needs a link count of 1 (`st_nlink == 1`) on the `lstat`
  record of the path and on the `fstat` record of the opened file. A zero-length
  regular file with more than one link is `ciphertext`. Swift checks this on
  Darwin; Rust checks it on unix, in the block that checks device and inode.
  Windows Rust does not check it, because std exposes no stable link count
  (C-3). Semantic change, no signature change.
- The header read opens with `O_NONBLOCK`. That is the flag only: the header
  read still follows links, and it does not use the `O_NOFOLLOW` helper. A
  symbolic link to a FIFO that yields fewer than 16 bytes (no writer, or a
  writer that has sent nothing yet) is `ciphertext` without blocking. With 16
  or more bytes it is classified by them (§ 4, C-4). Regular-file reads are
  unchanged. The § 12 row that recorded the blocking open is removed.
- § 12 records the R-55 refusal sentence as the caller's (ruled option (a),
  INTERFACE Caller duty 9), and adds rows for the sibling link count, the
  post-classification link residual, the link-to-FIFO header case and Swift's
  missing `O_CLOEXEC`. The Linux `open_flags` row and § 8.2 now say that `make check-linux`
  runs only when someone runs it by hand. `detect_estate_file_state` is a user
  of `open_flags`.
- § 10 names the new tests in both ports; § 11 I-3 requires one link for `empty`.
  Counts: Swift 28 default and 75 flagged, Rust 73 default and 78 flagged.
- R-55 review qualifications: the Rust `Empty` doc comments and the Rust enum
  comment state the link count is checked on unix only (C-3 item 2 already
  says so for identity and count together). Both helpers document why both
  records are checked. A link added between `lstat` and `fstat` shows only on the
  `fstat` record, so the `fstat` link-count condition has its own test per port,
  `empty_file_test_refuses_a_link_added_after_lstat` (Rust, unix) and
  `emptyFileTestRefusesALinkAddedAfterLstat` (Swift), each of which fails when
  that condition alone is removed. The C-3 item 1 line is rewrapped.
- Measured counts for this entry, superseding the counts in the bullet above:
  Swift 28 default and 75 flagged, Rust 73 default and 78 flagged.

### 0.5.3 -- 2026-10-16
- § 3: the Swift `SQLCipher` product comes from its own package,
  `packages/libs/SQLCipher` (ruling R-43), not from PersistenceKit.

### 0.5.2 -- 2026-10-16
- § 8.6a: the R-45 `entry` is the lowest name by raw name bytes, matching both
  ports' comparison.

### 0.5.1 -- 2026-10-16
- § 8.6a: the No lock rule says the library takes no lock and the caller
  serialises estate creation and key removal per key directory, because an
  estate created between the listing and the unlink is not seen (security review F2).
- `remove_install_key` (Rust) standardizes the directory after the key path and
  the listing, the § 8.6a order Swift already follows, so both ports report the
  same error first (review finding 3). The lowest entry is chosen by the raw bytes of
  the names in both ports (review finding 4).
- § 10 names the new tests: an unlistable key directory in both ports
  (security review F1), a `-wal` link to an empty file in both classification tests
  (security review F3), and the Rust order guard for a path that cannot be
  standardized; the `/dev/null` tests are named regression scenarios and the
  FIFO tests the C-4 gate. Swift removal 12; counts 25 / 72 Swift, 70 / 75
  Rust.

### 0.5.0 -- 2026-10-16
- R-46: `empty` is decided on the path itself. C-3 lists the three tests (a
  zero-length regular file by `lstat`; the same file by `fstat`, same device
  and inode on unix; no live `-wal` or `-journal` sibling, security review F3). A link
  to an empty file, or to `/dev/null`, is `ciphertext`. § 4 table rows follow.
- New C-4: a FIFO, socket or device at the path is `ciphertext` without an
  open (security review F2). § 12 records that a link to a FIFO is still opened.
- R-45: `removeInstallKey` / `remove_install_key` lists the key directory
  before any delete and refuses with the new case `installKeyDirectoryInUse`
  while it holds anything but `db.key`. § 6, § 8.6a (order and table), § 8.7
  (message and the `list the key directory` detail), ER-2 and I-11 follow.
- § 10 names the new tests in both ports and the counts: Swift classification
  6, Swift removal 11.
- § 12: the Windows row records that `make check-windows` type-checks the
  Windows code; it still never runs.

### 0.4.0 -- 2026-10-15
- R-38: `EstateFileState` gains `empty`, a zero-length regular file (length
  from `fstat` on the opened file). A file of 1 to 15 bytes stays
  `ciphertext`. § 4 gains table rows and rule C-3 (an `empty` file opens as a
  new estate, keyed when the install has a key; never a conversion source),
  C-2 notes the short-file case, § 7 and I-3 follow.
- R-33: new `removeInstallKey` / `remove_install_key`, the one exception to K-2
  (K-2, I-11, § 1, § 8). New § 8.6a gives the outcome table, the check-then-
  delete order, the partial-failure result and the registry form; § 8.7 lists
  the two removal details. H-1 fences the Swift call with the other Swift
  custody calls, H-2 leaves the Rust call unfenced, and the "both ports" note
  records why that meets R-33.
- § 3 adds `moot-mgr`, which calls `load_install_key` through a direct
  dependency until R-37; § 12 corrects the callers listed for PersistenceKit's
  `ensure_install_key` (`moot-mgr` is not one) and the consumer row, and the
  Windows row names `RegDeleteValueW`. § 10 adds the removal and
  classification tests: Rust 8, Swift 7 flagged and 3 default.

### 0.3.0 -- 2026-10-15
- § 5.2: new rule V-4. Table names from `sqlite_master` are data and are
  quoted as SQL identifiers in the count; a NUL name fails closed at schema
  load. § 7 lists `sqlIdentifierQuoted` / `sql_identifier_quoted`. § 10 adds
  the table-name quoting tests in both ports. V-4 also fixes the read side:
  the gate's text reads are strict UTF-8 and fail closed on invalid UTF-8 or
  NULL, and every result loop must end at `SQLITE_DONE`. Names in the gate
  are identified, compared and ordered by bytes in both ports: Swift keys the
  table counts by the new `TableName` and compares schema objects as bytes,
  so canonically equivalent spellings of a name are counted separately. § 7
  describes `TableName`. The tests add an invalid-UTF-8 table name failing
  closed, canonically equivalent names counted separately, an index renamed
  to its canonically equivalent spelling failing verification, and the
  mismatch description listing names in byte order, in both ports; § 10
  notes the two untested read branches.

### 0.2.1 -- 2026-10-15
- § 8.2: both ports read the key file and the backup record with
  `O_NOFOLLOW | O_NONBLOCK` and check the opened entry afterwards; § 8.7: the
  fixed `entry changed` text is now the same in both ports; § 12: the Windows
  row names the missing flag, and a new row records that the Linux flag
  values run under no gate.

### 0.2.0 -- 2026-10-15
Install key custody (ruling R-12). § 8 is rewritten from the harness install
key to the custody rules K-1 to K-10, the backup form and record, load,
create, the error texts and phrase table, the harness pair and the fences.
§ 1 and § 2 name the third job and the new test files. § 3 and M-2 no
longer say the library holds no key custody. § 6 lists the four new error
cases, and ER-2 makes the install key messages part of the contract. § 10
adds the key custody gates and the flagged-lane commands. § 11 revises I-9 and
adds I-11 and I-12. § 12 drops the three gaps the code now closes and adds
four gaps found while writing the custody.

### 0.1.0 -- 2026-10-14
Initial specification, written from the code of both ports: classification,
the conversion (export, verification, swap), errors, harness install key,
port parity, conformance, and the known gaps between the code and this
document.

## 2.1.2 -- 2026-11-11

- 2026-11-11 — agent-af53aa2467307ff37 (R-14): ten Rust install-key tests in EstateEncryption renamed to their Swift twins snake_case names (bodies unchanged); SPEC, AGENTS and lib.rs comments updated; no public surface change.
- 2026-11-11 — agent-aeca1514b19398219 (ee-swap-lstat-twin; no K or R id in the order): the swap outcome tests in rust/src/tests.rs carry the snake_case of their Swift twins' names (T1 to T5, T7 to T10), so the pairs are carried by name; the SPEC § 10 swap outcome row says test functions are named for their behaviour, and the public twin is regenerated. Test bodies unchanged.

## 2.1.3 -- 2026-11-12

- 2026-11-12 — agent-abbe0a6e94da0e9a0 (R-14, R-260, as the commits cite): the Rust encrypting-directory guard tests T1 to T4, T6 to T8 and the SQLite init-once test T4 take the R-260 snake_case of their Swift twins; test bodies unchanged. ESTATEENCRYPTION_SPEC § 10 and the zone AGENTS name the new forms.
- 2026-11-12 — agent-abb202721df50b7bd (S-491): EstateEncryption test cleanup and grouping note. The Rust test lstat_failure_other_than_not_found_reports_untrashed restores the estate folder to mode 0755 with a drop guard if it panics while the folder is at mode 000. The SPEC and AGENTS note the ten crate-private-seam install-key tests as a known wrong group, to move with work order ee-install-key-test-seams. No public surface change.

## 2.1.4 -- 2026-11-12

- 2026-11-12 — agent-ab339eccd3de5c121 (K-672, S-114, S-121): the EstateEncryption SPEC § 12 row no longer says the two VaultKit Rust test fixture opens are unrouted; it says they are routed through sqlite_open_v2, as K-672 ordered; the public twin is identical to its source.

## 2.1.5 -- 2026-11-13

- 2026-11-13 — ce-prep-shas-round2 (no K or R id named): EE commit ids in the CE-bound decision, reference, concept and validation documents are reworded in words or dropped, and the public twins are regenerated; no version, date or changelog entry is added, removed or reordered.

## 2.2.0 -- 2026-11-16

- 2026-11-16 — agent-ac712a3b1cdade050 (R-34, S-590, S-591, S-585, S-587, S-570): EstateEncryption's Windows owner-only forms: OwnerOnlyTarget (open, then restrict, on one handle), the HKEY_CURRENT_USER key pair that PersistenceKit re-exports, the registry backup subkey's owner-only list, and the owner-only create; the seam tests move to the integration group behind the test-only feature test-seams.
- 2026-11-16 — ruling-r367 (R-367): on Windows the install key's registry backup is owner-scoped; ESTATEENCRYPTION_SPEC section 8.3 states the claim.
- 2026-11-16 — windows-owner-only-spec (R-34, R-367, S-559, S-564, S-568, S-570, S-576, S-587, S-590, S-591): the Windows owner-only set's SPEC text in MOOTX01_CLI_SPEC (the owner-only step), ESTATEENCRYPTION_SPEC (§ 8.2, § 8.3, § 8.6c and the owner-only refusal rows) and PERSISTENCEKIT_SPEC (the db.key create), with their public twins and a re-pinned MOOTX01_CLI_INTERFACE anchor.

## 2.2.1 -- 2026-11-17

- 2026-11-16 — agent-ac5de63d2497cca52 (R-14): EstateEncryption's AGENTS.md and ESTATEENCRYPTION_SPEC.md rows name the Rust twin tests and their exact counts, and the Rust guard tests twin Swift T4, T5a, T5b, T6 and Extra by name; no behaviour changes.
- ee-spec-twin-regen: docs(orc): EstateEncryption public twins regenerated with the promoted public-text map

## 2.3.0 -- 2026-11-17

- 2026-11-17 — agent-a0b90fb76af02a099 (no K or R id): EstateEncryption's file-touching tests move to the integration group in both ports, with one shared test-support module per port; the integration program and test_support take the crate's six errno constants (EPERM, EXDEV, ENOTSUP, EOPNOTSUPP, EINVAL, ENOSYS) under test-seams instead of copies; the unit test errno_constants_match_the_platform_headers pins those six values to the OS header numbers. Test code and the test-seams re-export only; production paths unchanged.
- 2026-11-17 — ee-test-group-move-spec-2 (R-369 point 2; Kong #32716): ESTATEENCRYPTION_SPEC describes the moved test layout: the integration targets, the shared test-support module, groups and counts, and the Rust key custody row now counts 144 unit tests and names errno_constants_match_the_platform_headers. Documentation only; Doc-Level patch.
- 2026-11-17 — mgr-cs-review-center-spec (R-354, R-358, R-363, R-370; S-515 item 2): MOOT_MGR_SPEC §17 records the Review Center (feature 6) as landed: Swift serves it under `/api/lane/review` behind the lane gate; §17.1 states the review write offer and in-flight rules; §17.2 notes that today's daemon session read reports no `skippedCount`; §17.7 restates the read/write offer rule; §17.8 describes the six review routes, their bodies, the confirm steps, the reply and refusal handling. ESTATEENCRYPTION_SPEC marks the Rust key custody row external, because its paths sit inside the package. Documentation only; Doc-Level minor and patch.

## 3.0.0 -- 2026-11-28

- msulrumrqlorxmmrnvptuosmouzlzloz: EstateEncryption: the Windows owner-only create keeps the OS code of a failed folder open

## 3.0.1 -- 2026-12-09

- vqxoqlytooqnvowqopmkswpzvvnowtkv: land vqxoqlytooqnvowqopmkswpzvvnowtkv (zone/EstateEncryption)
- vttqnxtposvnlumzxxvrroysszqmyvwv: land vttqnxtposvnlumzxxvrroysszqmyvwv (zone/EstateEncryption)
- ksommqmusrvzlzwzplytuwqpvovrwxur: land ksommqmusrvzlzwzplytuwqpvovrwxur (zone/EstateEncryption)
- kqmxrxmokpwlmqwlvwlwmnxmqqlwoovo: land kqmxrxmokpwlmqwlvwlwmnxmqqlwoovo (zone/EstateEncryption)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- nmnqlovxkzqxwxwolmmqvuomlouupztk: land nmnqlovxkzqxwxwolmmqvuomlouupztk (zone/orc)

## 3.0.2 -- 2026-12-12

- upsvysrxqqltkokpwustqsxzmkspptvx: land upsvysrxqqltkokpwustqsxzmkspptvx (orc)

## 4.0.0 -- 2026-12-12

- wpkxrlrxorpltwuqnuzrospnyppyzqpn: EstateEncryption: ee-floor-3-54-1-s. Swift sqliteVersionFloor and Rust SQLITE_VERSION_FLOOR rise from 3053001 to 3054001, SQLite 3.54.1 as carried by SQLCipher 4.21.0, so an engine carrying CVE-2026-119375 is refused at run time. F4 again asserts the floor literal and linked == floor in both ports, per ESTATEENCRYPTION_SPEC s5.0, equality in the suite and a minimum at run time; the version-free linked == vendored check stays beside it. The init-retry rider needed no code change: both ports record the first sqlite3_initialize result once. Test fix in scope to unblock G1: rust/tests/convert_cli/support.rs convert_binary walks up from the test binary folder to the first examples/convert, since the test binary now runs from build/estate-encryption/HASH/out. Root Cargo.lock: net change none. Doc-Level: none FIX-FORWARD: packages/libs/EstateEncryption/rust/tests/convert_cli/support.rs:23-26 sev 1, the walk climbs to the filesystem root, so a stray examples/convert above the build folder could be used; stop at the nearest debug folder and fail with the missing-binary message otherwise. FIX-FORWARD: packages/libs/EstateEncryption/rust/tests/convert_cli/support.rs:29-36 sev 3, the new conventional_binary helper sits in a file already over 150 lines; fold it into convert_binary once the line above is fixed.

## 4.0.1 -- 2026-12-14

- wunmptzrpvuxvspnlllklnvqynwvzmrx: land wunmptzrpvuxvspnlllklnvqynwvzmrx (orc)
- pnpoksstyxqkmzorvuzrllsutvlxnllt: land pnpoksstyxqkmzorvuzrllsutvlxnllt (EstateEncryption)
- oworpnovnuxmspzutxzrvrlmxwtstvrk: Root install.sh and install.ps1 refuse a release archive whose lib/ holds an unsafe symlink (absolute, escaping, resolving to a directory, newline in the target in sh, or lib/ itself a link), checked right after unpacking and before anything is copied; in-tree and dangling in-tree links are kept. New Jin check orc-root-install-lib-links-unit (install-lib-links-selftest.sh, 29 passed, receipt e21dc8f8a0d20e5c, also under dash); install.ps1 not run (no pwsh). FACTEXTRACTIONKIT_SPEC: a single-length finder package whose receipt says parity.within_bar false loads and reports its gap beside parity.own_reference.max_abs, gating nothing; true or absent stays gated at 0.01; the multi-length Arctic form stays gated (ADR 0037). ESTATEENCRYPTION_SPEC: rusqlite 0.44 sets extended codes before the open, 0.31 only after. Doc-Level: minor. FIX-FORWARD: install.ps1 Test-OrtLibLinkTarget sev 3: a newline in a link target is not refused (sh refuses it); follows tooling-ort-link-followups. FIX-FORWARD: install.ps1 Assert-OrtLibLinks sev 3: a dangling lib link makes Test-Path false and is not refused. FIX-FORWARD: install.sh low: links are checked after tar -xzf; a member could be written through an earlier link in the same archive. FIX-FORWARD: install.sh:427 share/ cp -R copies links unchecked (same class).
- omytmqttukwotsopksrtsrvomvommpmm: orc: designer specs, jin.toml and SDK.MD for M4, M5, M8 and the db.key race, on develop 8a2f8fdc60. jin.toml: fact-extraction-kit-providers-integration stops passing MOOT_GLICLASS_CANDLE_MEMBER and passes MOOT_ARCTIC_ONNX_SELECTOR and MOOT_CROSS_ENCODER_JUDGE_V24_ONNX; the four ServingLib checks also cover SubstrateKernel, IntellectusLib and SubstrateTypes (fixes Nagatha spkuxrstowuwpzqkxuwqwwysktqnlqto#1); EstateEncryption's harness lane gets three checks, swift-EstateEncryption-harness-unit and -harness-zone (--traits HarnessKeyfile) and estate-encryption-harness-unit (--features harness-keyfile), since make test-one never reaches the Swift or Rust runner on a Jin team (EstateEncryption #69361). Designer specs: FACTEXTRACTIONKIT_SPEC Rust GLiClass members on ONNX only, standalone selector head order from the manifest (ADR 0045), v2 judge token-id refusal; SERVINGLIB_SPEC 3, 4, 11; ADR 0046 and PERSISTENCEKIT_SPEC ensure_install_key through EstateEncryption custody; ESTATEENCRYPTION_SPEC 8.6 step 4 and 8.5 load adopt a backup folder a racing first starter made after one more check, 8.3 and 8.7 in line (ADR 0047), SPEC 10 and INTERFACE test commands as jin.toml runs them; CROSSENCODER SPEC and INTERFACE without the candle pair scorer, manifests apple and onnx only; ENCODER_MODEL_PACKAGING Rust packages are the ONNX exports; LOOPBACKHTTP_SPEC 8 socket code Unix only. SDK.MD lists ServingLib under moot-system. Doc-Level: major
- yvlqmqxqmkzwsymmxpxklryyqouzpzxm: EstateEncryption: backup-folder adopt tests prove what they claim, both ports; Swift adopt suite moves to integration; zone docs pass
- nxqlnwmnorxzyzxppnrxktnnolvnswrq: land nxqlnwmnorxzyzxppnrxktnnolvnswrq (orc)

## 4.0.2 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 4.1.0 -- 2026-12-16

- okronyvtwxtvmuxsronnprvytkykqqqk: land okronyvtwxtvmuxsronnprvytkykqqqk (EstateEncryption)

## 4.1.1 -- 2026-12-16

- mxzntoosyprqylvllxskkzlvuwnwqzzk: land mxzntoosyprqylvllxskkzlvuwnwqzzk (orc)

## 5.0.0 -- 2026-12-26

- kwwrpyyxqzvvlvkmlpmumukvxrnztvkx: EstateEncryption: remove and move one directory's key backup record (both ports); backup location named by an install key backup product (folder name and registry segment), moot's locations unchanged; INSTALL_KEY_BACKUP_REGISTRY_SUBKEY removed; AGENTS.md updated.

## 5.0.1 -- 2026-12-26

- qzlukuxptllusnrkxsrlzzsxvvmlqrpz: EstateEncryption: a backup-record move whose from-record is absent sweeps from's staging temps, as remove does (both ports); INTERFACE row and AGENTS.md count updated.

## 5.0.2 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
