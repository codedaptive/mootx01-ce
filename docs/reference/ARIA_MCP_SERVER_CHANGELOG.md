# ARIA_MCP_SERVER changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from ARIA_MCP_SERVER_INTERFACE.md on 2026-11-13

### 1.5.1 -- 2026-11-08

- Clarify the stdio tests' write, close and read order, 30-second bound, reaped-child, scratch-removal and in-memory startup line assertions. PATCH under `VERSIONING.md` §3.

### 1.5.0 -- 2026-11-07

- Document the Swift and Rust stdio tools/list binary tests (R-338 item 2).

### 1.4.0 -- 2026-11-06

- R-334 step 5 (test-step-5-aria-mcp-server): the test pins change; no requirement changed.
  - Removed 13 tests that repeat another test's point or test AriaMcpKit code only (R-338):
    - Swift: `frozenOlderStampIsRefusedAndTheFilesAreUnchanged`, `frozenWithCatalogLeavesCatalogBytesUnchanged`, `theRefusalDoesNotEchoTheConnectionString`, `plaintextCreationDoesNotEmitAnEncryptionPendingNotice`, `redactedReplacesTheBarePassword`, `otherEnvironmentValuesLeaveInMemoryLive`, `frozenWithoutInMemoryIsNotRefused`.
    - Rust: `frozen_with_catalog_leaves_catalog_bytes_unchanged`, `plaintext_creation_does_not_emit_an_encryption_pending_notice`, `other_environment_values_leave_in_memory_live`, `frozen_without_in_memory_is_not_refused`, and `rust/tests/estate_selection.rs` (both tests, AriaMcpKit's gate, pinned in AriaMcpKit).
  - Added pins:
    - argument parsing order and composition (S-1, S-2), three twins;
    - through the built binary in both ports: `--help` on stdout (S-1, S-13), the refused command line's exit 1 (S-3, now pinned in Rust too), a live unknown `--db` (S-14), and the transient half of the S-17 plaintext-creation gate;
    - Swift only: the invalid `MOOTX01_HTTP_PORT` startup failure (S-14).
  - The Swift frozen-refusal binary runner now asserts empty stdout (S-13).
  - Body `main.rs` line cites are re-derived. MINOR under `VERSIONING.md` §3: test pins added. The INTERFACE shares the version with the SPEC.

### 1.3.12 -- 2026-11-06

- The live-estate test ceilings read 180 s, following the tests: `binaryStartupCreatesFreshSQLiteAtEOF`, both launches of `currentStampComposesAndReturnsAHandle` and both launches of `frozenTransientDbSelectsTheExistingEstate`. The ten-second refusal ceilings are unchanged. No requirement changed; the SPEC is unchanged. PATCH under `VERSIONING.md` §3.

### 1.3.11 -- 2026-11-05

- Test-shape and test-rewrite text and line cites follow the code; no requirement changed. §5.1 step 10 and §7.1 name both Swift overloads: `seedChartersIfRegistered(kit:handle:registered:frozen:redactedSecret:now:warn:)` (`AriaMCPMain.swift:630-642`) passes the kit's `seedDefaultWings` as `seed` to `seedChartersIfRegistered(registered:frozen:redactedSecret:warn:seed:)` (`:648-662`), which holds the gate and the warning; §7.1 gains a row for the second. The Swift cites after `:614` are re-derived: warning `:669-671`, redaction `:683-693`, `frozenInMemoryOrHTTPRefusal` `:726-729`, `frozenPostgreSQLRefusal` `:738-741`, `reportPlaintextCreation` `:759-766`. §9: `CharterSeedingTests` is not serialized; the Rust integration tests are one program, `rust/tests/main.rs`, whose modules `estate_selection`, `frozen_catalog_open` and `frozen_in_memory_refusal` the rows name. The charter-test note states that only `registeredOpeningSeedsSevenCharterDrawers` opens an estate, an in-memory one whose seven `AI_Charter_Hint` drawers it counts, and carries a `// slow:` reason; in the transient, frozen and failure tests an attempted seed shows as the one `estate <UUID> is not open in this kit` warning, and `successfulSeedingEmitsNoWarning` drives the `seed:` overload. The frozen catalog-open note says `frozenTransientDbSelectsTheExistingEstate` carries a `// slow:` reason. The SPEC moves to 1.3.11 with it. PATCH under `VERSIONING.md` §3.

### 1.3.10 -- 2026-10-29

- The PostgreSQL reopen test's gate follows PersistenceKit's required switch (S-168): the mapping row and the test note say that with `POSTGRES_TEST_URL` unset or empty it fails when `POSTGRES_TEST_REQUIRED` is exactly `1` and is skipped otherwise. PATCH under `VERSIONING.md` §3: test gating only; the command line, environment, exit codes and behaviour are unchanged. The SPEC moves to 1.3.10 with it.

### 1.3.9 -- 2026-10-29

- §8 frozen existing-estate row: a symbolic link to a zero-length regular file passes Swift's `holdsEstate` but does not reach the format check. The posture resolve refuses it first, before any key resolution or mint: `EstateOpenPosture.manifestEncryption` reaches `EstateCatalog.verifyFilesStayInside`, which refuses an owned file that is a symbolic link, and the serve exits 1 with `ARIA_MCP fatal: estate encryption posture unavailable: …`. Rust refuses the same link at its early guard. A file whose attributes cannot be read is admitted by Swift to the later checks; the row does not name the check that decides it.
- PATCH under `VERSIONING.md` §3: a correction to the mapping text; the command line, environment, exit codes and behaviour are unchanged. The SPEC moves to 1.3.9 with it.

### 1.3.8 -- 2026-10-29

- SPEC §7 item 1, S-11: an existing estate is a regular file of at least one byte. §5.1 step 5c, §5.2 step 4c, §4 and the §6 frozen SQLite row state that both ports' frozen existence refusals also refuse a directory or another non-file at the estate's database path before the posture resolve, which would read a directory as a new estate and, for a registered record, mint its first key. A live Swift serve takes such a path as new and fails at the SQLite open.
- §7.1 `holdsEstate(at:)`: a regular file by `stat` (links followed), its entry's own size not zero; a failed `stat` skips the type check and unreadable attributes still count as an estate. `checkedSQLiteStorage`'s `isNewEstate` is not `holdsEstate`. §7.2 `frozen_missing_estate_refusal` requires `metadata.is_file()` and length above zero; it agrees with AriaMcpKit's `estate_file_exists` for a regular file and no longer calls itself that predicate's twin, because `estate_file_exists` admits a directory. The §5.2 SQLite open paragraph says so.
- §8 frozen existing-estate row: both ports refuse absent, zero-length and non-file paths. The predicates still differ on unreadable metadata (Swift admits, Rust refuses) and on a link to a zero-length file (Swift's size read is the link's own, so it admits it; Rust follows the link and refuses it).
- §9: `FrozenCatalogOpenTests` is 6 tests (new `frozenDirectoryAtDatabasePathIsRefusedBeforePosture` and `holdsEstateCountsOnlyRegularFiles`), `tests/frozen_catalog_open.rs` is 4 (new `frozen_with_directory_at_estate_path_refuses_and_writes_nothing`); `mod frozen_missing_estate_tests` stays 4. The runner paragraph states the transient test's time by its cause, two real startups, in place of a measured figure.
- Swift cites after `holdsEstate` are re-derived (+9 lines) in §5.1, §6, §7.1 and §8. Rust `main.rs` cites are unchanged.
- PATCH under `VERSIONING.md` §3: a defect fix that clarifies "existing estate" under SPEC §7 item 1; the requirement is not relaxed, and the command line, environment and exit codes are unchanged. The SPEC moves to 1.3.8 with it.

### 1.3.7 -- 2026-10-29

- SPEC BUG-7 closed (S-215, S-11). §5.1 step 3 and §5.2 step 2: a frozen serve opens the catalog through `EstateCatalog.openFrozen(selecting:)` / `openFrozen()` (Swift) and `EstateCatalog::open_frozen_selecting` / `open_frozen` (Rust), which write nothing; the live open is unchanged and, in Swift, may still run the flat-layout adoption. New §5.2 step 4c: Rust `main` refuses a frozen SQLite record whose file is absent or zero-length with `frozen SQLite open requires an existing estate`, bare, exit 1, before the posture resolve; the former step 4c is now 4d. In that case the three stderr lines that used to precede the same final line (`aria-mcp: estate '<n>' [Registered] at …`, `mootx01: starting Rust MCP server`, `aria-mcp: opening SQLite estate at "…"`) no longer print. §5.2 step 7 and the SQLite open paragraph say `aria-mcp` does not reach the kit's own first-run refusal for that case. §3 and §4 name the frozen catalog open and the new exit-1 case. §6 rows for the frozen SQLite and PostgreSQL refusals no longer cite BUG-7 as open.
- §2.1 (S-139): `--db <dir>/<name>` selects the registered record whose directory is the canonical `<dir>/<name>/`, under its registered posture; only a path no registered record owns attaches a transient record.
- §7.2 adds `frozen_missing_estate_refusal` (`pub(crate)`); §7.3 adds `EstateCatalog.openFrozen()` / `openFrozen(selecting:)`, `EstateCatalog::{open_frozen, open_frozen_selecting}`, `EstateOpenPosture::resolve_with_key_origin`, `EstateRecord::database_path` and `FROZEN_SQLITE_FIRST_RUN_REFUSED`. §8 adds the catalog-open and frozen existing-estate rows, the latter recording that an existing file whose attributes cannot be read is an estate to Swift's `holdsEstate` and absent to the Rust file test (exit 1 either way). §9 adds `FrozenCatalogOpenTests` (4), `tests/frozen_catalog_open.rs` (3) and `mod frozen_missing_estate_tests` (4), with the Swift-Rust mapping and S-11, and describes their runners.
- Body cites of `AriaMCPMain.swift` and `rust/src/main.rs` in §3, §5.1, §5.2, §6, §7 and §8 are re-derived after the fix moved them.
- PATCH under `VERSIONING.md` §3: a defect fix that brings both ports to SPEC §7 and S-11 as already stated; the command line, environment and exit codes are unchanged, and the new Rust symbol is crate-private. The SPEC moves to 1.3.7 with it.

### 1.3.6 -- 2026-10-28

- K-750: the changelog entries of 1.3.4 and earlier are restored to their text before the 1.3.5 citation refresh; the body citations stay as re-derived. No interface changed. PATCH under `VERSIONING.md` §3. SPEC moves to 1.3.6 with it.

### 1.3.5 -- 2026-10-28

- K-748: version level with the SPEC, whose BUG K-746 entry (§12) is reworded.
- The Rust `estate_registry.rs` and `server.rs` line cites in §3, §5.2, §6 and §8 are re-derived against the current AriaMcpKit source, and §5.2 step 7 states that `refresh_sqlite_manifest` rechecks the posture before its frozen return. No interface changed. PATCH under `VERSIONING.md` §3.

### 1.3.4 -- 2026-10-28

- K-746, S-214: the §5.1 step 5c and §6 byte-identity statements are restored to the unqualified requirement (a refused open leaves the main file and `-wal` byte-identical), and name SPEC BUG K-746 for the observed rollback-journal exception. The 1.3.3 qualification to WAL-mode estates is withdrawn.
- PATCH under `VERSIONING.md` §3: no interface added or removed. SPEC moves to 1.3.4 with it.

### 1.3.3 -- 2026-10-28

- S-207, S-208: §5.1 states that an existing SQLite file's posture is observed, not supplied: the file header decides it, and for an absent or zero-length file the estate's manifest declaration and custody decide it. It lists the four probed cases after the step table as behaviour: a transient estate whose file is ciphertext is refused; a registered estate whose manifest declares encryption, with its file absent and no key, is refused with `encryptedManifestWithoutKey`; a plaintext file with a key waiting opens plaintext with the encryption-pending notice whichever posture the manifest declares (R-32; S-208); a registered estate whose manifest declares plaintext over a ciphertext file opens encrypted. The §5.1 step 5c and §6 byte-identity statements are qualified to WAL-mode, checkpointed estates, since a refused open of a rollback-journal file was observed to change header bytes 18-19.
- The Rust line references in §3, §4, §5.2, §6 and §8 are re-derived against the current AriaMcpKit and GeniusLocusKit source: the moved symbols carry their new lines, and the references that still hold are unchanged. §5.2 step 7 names `require_requested_posture` as the first gate of the SQLite open, and §5.2 names the Rust `estate.json` refresh as running on every live open after the chain.
- PATCH under `VERSIONING.md` §3: the posture rule states shipped behaviour and adds no interface; citations are corrected.

### 1.3.2 -- 2026-10-28

- S-189, S-147 item 2: the format-refusal text is per port (SPEC §7 item 1). §5.2 step 7 states the Rust refusal `String` as the typed check's Display crossing AriaMcpKit's `String` open boundary, the shape S-189 settles, and no longer calls it a divergence from a typed `EstateFormatError`. §8's format-stamp row says the refusal text is per port and drops the text difference from the SPEC §6 item 3 divergences. The Swift refusal (`ARIA_MCP fatal: <EstateFormatError description>`) and the Rust refusal (`aria-mcp: cannot open SQLite estate at "<path>": <MigrationChainError message>`) are unchanged. PATCH under `VERSIONING.md` §3: a settled ruling recorded, no interface changed.

### 1.3.1 -- 2026-10-28

- Correction of the Rust statements after the AriaMcpKit change that added the format-stamp check to the Rust SQLite open (serve, mount and `register_sqlite`) ahead of geometry normalization and the store open. §3, §4, §5.2 step 7, §6 and §9 now state the early check, live and frozen, and the Rust steps that follow it. The statements that the Rust open has no stamp check, that a frozen check runs late, and that an older stamp is migrated forward are withdrawn. §5.2 step 7 states the PostgreSQL open's write before its chain refuses, for an older stamp and a newer one. §5.2 step 7 qualifies the Rust check's no-write statement (no stamp, normalization, chain or parked-error write; the check's own storage close may checkpoint committed `-wal` frames, S-125 item 3) and states that the Rust refusal is a `String` formatted from the `MigrationChainError` message, not a typed `EstateFormatError`. §8 places the Rust seed gate in the module-level `open_sqlite_estate`. §4 and §6 record BUG-5 as closed for an ordinary PostgreSQL-open failure: it returns `Err` and exits 1, with no `.expect` on that path; §4 names the poisoned-mutex `lock().unwrap()` panics that remain elsewhere. The §9 Rust cell names the AriaMcpKit test file that pins the refusal. The line cites are re-derived against the current AriaMcpKit and GeniusLocusKit source. No interface is added or removed; the divergences that remain are stated, not closed. PATCH under `VERSIONING.md` §3: correction and clarification.

### 1.3.0 -- 2026-10-28

- The open rule is restated to match S-125 item 2 and GeniusLocusKit SPEC §12.1.3: creating is not opening. The 1.2.x text described the Swift open as running no `prepare` and no manifest refresh, with no creation path; that is wrong for a new estate. §5.1 step 8 is restored, not retired: for a new estate (SQLite file absent or zero-length, `--in-memory`, PostgreSQL) `GLKMigrationCatalog.prepare` runs after the open, and a new SQLite estate gets its `estate.json` once with the line `ARIA_MCP: estate manifest refreshed (format <f>, schema <v>)`. An existing non-empty SQLite estate and every frozen serve run neither; the existing-estate check is step 5c. PostgreSQL keeps `prepare` until GeniusLocusKit gives a new-database signal. §5.1 steps 5c and 8, the §6 open rows, the §7.1 symbol rows (`checkedSQLiteStorage` returns `(storage, isNewEstate)`; `holdsEstate` and `openEstate` cites re-derived), §7.3 (`prepare` and `afterPrepare`), §8 and §9 follow, with every Swift cite re-derived against the current `AriaMCPMain.swift`. The §9 format-stamp row is 10 test functions running as 12 cases, the two binary-startup tests are listed, and the frozen zero-length refusal is recorded as pinned. The byte-identity limit for a retained WAL is stated at step 5c and in §9. Rust rows are unchanged. Version: MINOR under `VERSIONING.md` §3.3. The change adds requirements the 1.2.x text did not state (creation stamping, the new-estate manifest refresh, the PostgreSQL `prepare` rule) and keeps every requirement the existing-estate rule stated. The SPEC moves to 1.3.0 with it.

### 1.2.1 -- 2026-10-28

- Rework of 1.2.0, no interface changed; the SPEC moves to 1.2.1 with it. §5.1 steps 3, 5c and 8 and the §5.1 symbol rows: "before the open" is stated as before `Estate.create` and `kit.open`, with the storage connection the stamp read needs named as the one open that precedes the check and the main-file and `-wal` byte-identical requirement kept; step 3 records the catalog open's catalog create and flat-layout adoption (SPEC BUG-7), which precede the check. §6 and the `openEstate` row: "never migrates" and "never refreshes the manifest" become no format conversion and no `estate.json` rewrite, told apart from the LocusKit manifest keys the Swift open still writes. §6: the Rust live open also names geometry normalization, and the frozen Rust check's late position. The §3 `MOOTX01_FROZEN` reader cites, §5.2 step 7, the SQLite, PostgreSQL and in-memory open paragraphs, the PostgreSQL logging cites, and the §6 and §8 Rust rows: line cites re-derived against the current AriaMcpKit source. The front-matter `relates_to` entries use bare filenames. PATCH under `VERSIONING.md` §3: clarification and correction.

### 1.2.0 -- 2026-10-28

- R-287 items 2-3, S-125, S-147: §5.1 is rewritten for the Swift open. Step 5c runs `holdsEstate` and `checkedSQLiteStorage`, which refuses a non-current format stamp on an existing, non-empty SQLite estate with `ARIA_MCP fatal: <EstateFormatError description>`, exit 1, before any open, create or write. Step 7 is `openEstate`, with the same create, open and encoder-provisioning sequence. Step 8 (`GLKMigrationCatalog.prepare`, `EstateManifestRefresh.afterPrepare` and the frozen `readIfPresent` guard) is retired. Frozen existence uses `holdsEstate`, so a zero-length file is refused like an absent one. §3, §6, §7.1, §7.3, §8 and §9 follow: the new symbols `holdsEstate`, `checkedSQLiteStorage` and `openEstate`; the stamp-check tests; the Rust divergence (AriaMcpKit has no stamp check on a live open and still runs its migration chain). Line cites re-derived against the current Swift source. MINOR under `VERSIONING.md` §3: the refusal ordering is now a stated requirement.

### 1.1.7 -- 2026-10-24

- glk-now-callers-ams: the symbol list in the launch-sequence dependencies names `rebuildDerivedAccelerators(for:now:frozen:)`. GeniusLocusKit is dropping the `Date()` default of its `now` parameter, so the call at `AriaMCPMain.swift:330` passes `now: Date()` explicitly, on one line, and no cited line moves. PATCH under `VERSIONING.md` §3: the call is the same rebuild, with the clock now supplied by the caller.

### 1.1.6 -- 2026-10-24

- K-601: the §3 refusal-table row for frozen with `--in-memory` said the Rust `mootx01 serve` half remains with its owner. `serve-frozen-in-memory` (S-61) closed it, and the SPEC's BUG-1 entry already says so at 1.1.5. The row now matches. PATCH under `VERSIONING.md` §3: no interface row, symbol or test changed.

### 1.1.5 -- 2026-10-24

- S-61: the version follows the SPEC (RULINGS R-2). The SPEC restates BUG-1 as closed for the Rust `mootx01 serve` host; no interface row, symbol or test changed. PATCH under `VERSIONING.md` §3.

### 1.1.4 -- 2026-10-24

- S-58: Rust `aria-mcp` refuses frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT` in `main` before the catalog open, with the line `ARIA_MCP fatal: frozen mode requires an existing estate over stdio.` and exit 1, matching Swift (§5.2 step 1a, §6, §7.2, §8). The helper is renamed `frozen_in_memory_or_http_refusal` (`main.rs:210-220`). The kit's frozen HTTP guard (`runtime.rs:252-258`) is kept per S-58; `aria-mcp` refuses that case first. §9 lists the HTTP pairs and the binary test. The `main.rs` and `runtime.rs` cites are re-derived to the current source. BUG-1's `mootx01 serve` half is untouched and waits for S-61. PATCH under `VERSIONING.md` §3: no surface was added or removed, and the refusal now matches the existing contract.

### 1.1.3 -- 2026-10-24

- comment-review-1024: the body citations of `AriaMCPMain.swift` (§5.1, §5.2 step 5c, §6, §7.1, §8) and of `rust/src/main.rs` (§7.2, §8) are re-anchored to the current source after the comment-review-1024 comment edits moved lines. §9 now says the Rust pair asserts that stderr equals exactly the refusal line and that stdout is empty. PATCH under `VERSIONING.md` §3: no surface changed. Changelog entries above are unchanged.

### 1.1.2 -- 2026-10-24

- K-559: the SPEC and INTERFACE share one version (RULINGS R-2). The INTERFACE reached 1.1.1 with D6 while the SPEC stayed at 1.1.0; both now carry 1.1.2, the version after the higher. PATCH under `VERSIONING.md` §3: no requirement or surface changed, the number alone is brought level.

### 1.1.1 -- 2026-10-24

- D6 is closed. The Rust dependency list in the build section drops `moot-product-identity` and the sentence about the empty `[features]` table, because `apps/aria-mcp-server/rust/Cargo.toml` no longer declares either. PATCH under `VERSIONING.md` §3: documentation follows a dependency removal, with no change to behaviour, the command line, the symbol surface or the tests.

### 1.1.0 -- 2026-10-24

- K-531: S-17 adds three requirements: a byte-identical plaintext-creation line in both ports, no such line for transient opens, and no encryption-pending notice for a new declared-plaintext estate. These are new requirements that do not invalidate existing ones, a MINOR change under `VERSIONING.md` §3.3; the SPEC and INTERFACE pair advances to 1.1.0.
- K-532: §5.1, §7.1 and §8 name Swift `reportPlaintextCreation(_:manifestPath:warn:)` (`AriaMCPMain.swift:560-567`) and its call at `:221` inside the registered-only `else` (`:218-222`), before `reportEncryptionPending` (`:225`), with `estate.manifestURL.path` and `Logging.stderr.log`. The creation line and launch order are unchanged.
- §9 records `PlaintextCreationNoticeTests.swift`, its suite and count of three, and all three R-14 twins by name: `newPlaintextDeclaredEmitsTheExactSwiftNotice`, `otherPosturesEmitNoPlaintextCreationNotice` and `plaintextCreationDoesNotEmitAnEncryptionPendingNotice`. The map explains Swift's separate pending probe. Neither port's registered-only call-site gate is pinned by any test, and no binary-level test exists. Earlier changelog entries are unchanged.

### 1.0.11 -- 2026-10-24

- New Swift symbol `AriaMCPMain.frozenInMemoryOrHTTPRefusal(frozen:inMemory:httpPort:)` (`AriaMCPMain.swift:527-530`), called from `run()` at `:129-134` before the catalog open at `:141`. It is the frozen `--in-memory` and HTTP refusal; the §5.1 step 2 row, the §7.1 symbol table and the §8 mapping name it. Swift `FrozenInMemoryRefusalTests` pins it with eight tests, listed in §9.
- §5.1 step spans re-derived against `AriaMCPMain.swift`, including the frozen PostgreSQL refusal (`:188-191`, helper `:539-542`), the existing-file guard (`:204-207`), the step 8 format guard (`:298-299`), the step 10 call and helpers (`:336-338`, `:446-494`) and the declared-plaintext branch in §8 (`:218-222`). Rust spans are unchanged.
- §9 gives each Swift frozen-refusal test its camelCase name, and adds the two Swift-only HTTP tests with no Rust pair.
- Body citations of `AriaMCPMain.swift` re-derived against the current file.

### 1.0.10 -- 2026-10-24

- BUG-6 closed: §5.2 step 4c and §6 state the plaintext-creation line, byte-identical to Swift, with the estate's manifest path and only for registered SQLite opens with `NewPlaintextDeclared`. Added `report_plaintext_creation` to §7.2 and §8, its kit dependencies to §7.3, and the three Rust `plaintext_creation_tests` to §9; Swift's inline branch has no dedicated sink test and neither port's call site is pinned.
- Current `main.rs` citations re-derived: SQLite arm `:148-178`, registered-only notice call `:165-169`, pending notice `:172`, banner call `:187`, frozen refusal helper `:205-214`, plaintext-creation helper `:305-318`. Swift's condition and line are at `AriaMCPMain.swift:218-224`. Earlier changelog entries are unchanged.

### 1.0.9 -- 2026-10-24

- Rust `main` resolves `EstatePosture` after help and refuses frozen with `--in-memory` before the catalog open, including with an unknown `--db`, with the Swift line and exit 1 (§2, §3, §4, §5.2 and §6). Added `frozen_in_memory_refusal` to §7 and §8 and its four unit tests and two isolated, bounded binary tests to §9. BUG-1 is closed for `aria-mcp`; the Rust `mootx01 serve` half belongs to its owner.
- All current `main.rs` and AriaMcpKit `runtime.rs` citations are re-derived. Frozen with HTTP stays refused by `run_mounted` after the catalog open (`runtime.rs:252-258`); its helpers are at `:64-81`.

### 1.0.8 -- 2026-10-19

- Both ports resolve the open posture through the key-origin forms and discard the origin: §5.1 step 5c names `EstateOpenPosture.resolveWithKeyOrigin(for:)`, §5.2 step 4c and §6 name `EstateOpenPosture::resolve_with_key_origin`, §7.1 lists `EstateOpenPosture.resolveWithKeyOrigin(for:)`. Behaviour and stderr lines are unchanged. Rust line references moved by one new comment line in `main.rs`: step 4c `:138-163`, step 5 `:172`, §6 `main.rs:144-162`.

### 1.0.7 -- 2026-10-17

- Encryption-pending notice (R-32): Swift symbol `reportEncryptionPending(_:warn:)` (§7.1) and Rust `report_encryption_pending` (§7.2), mapped in §8. §5.1 step 5c and §5.2 step 4c carry the line `ARIA_MCP warning: encryption pending: run mootx01 upgrade`, byte-identical in both ports and built from GeniusLocusKit's notice; the open goes ahead. Swift also has `ARIA_MCP warning: encryption pending check unavailable: <error>` for a failed Keychain probe (§6). Tests (§9): `EncryptionPendingNoticeTests` (3) and `main.rs` `mod encryption_pending_tests` (2).
- Line references moved by the new code, re-derived: §3 `MOOTX01_HTTP_PORT` `:354`; §5.1 steps 5c to 12b; §5.2 steps 4c (`:138-162`) and 5 (`:171`); §6 `:300-301` and `main.rs:143-161`.

### 1.0.6 -- 2026-10-16

- Swift symbols `charterSeedingWarning(for:redactedSecret:)` and `redacted(_:secret:)` added (§7.1); `seedChartersIfRegistered` gains `redactedSecret: String?` between `frozen:` and `now:`, and `warn: (String) -> Void` after `now:`, which receives the seeding warning (`run()` passes `Logging.stderr.log`). `redacted(_:secret:)` also replaces the URL password of `secret`, percent-encoded and decoded. §5.1 step 10's warning carries `<redacted error>`. Tests (§9): `CharterSeedingTests` now 10 tests, the seven S-10 redaction tests listed; `usageExitCodeIsOneInBothPorts` renamed `usageExitCodeIsOne`. §3, §5.1 and §6 Swift line references re-derived (§3: `MOOTX01_HTTP_PORT` at `:135` and `:349`, `MOOTX01_FROZEN` at `:128`); the §6 frozen rows keep the 1.0.5 Rust references and carry the Swift lines `:207-209`, `:295-296` and `:191-194`.

### 1.0.5 -- 2026-10-16

- Frozen PostgreSQL refusal: the Rust line is the Swift line (AriaMcpKit 5.47.2). §5.2 step 7, §6 and §8 state it; `estate_registry.rs:735-737` is the guard.
- New §5.2 step 6a: the frozen HTTP refusal in `runtime::run` (`runtime.rs:178-184`), with its exact text. §5.2 (step 2, the catalog open, precedes step 6a) and §6 state that Rust refuses frozen HTTP after the catalog open. BUG-1 HTTP half and BUG-2 are closed (AriaMcpKit 5.47.0), and the §6 rows say so.
- §3 reader lists: `MOOTX01_HTTP_PORT` adds `runtime.rs:180` (the frozen HTTP refusal reads it), `MOOTX01_FROZEN` adds `server.rs:116` (the frozen gate on `create_dir_all` and the manifest refresh).
- Line references follow the code with AriaMcpKit 5.47.2 merged. Every `runtime.rs`, `server.rs` and `estate_registry.rs` line reference re-derived against it. The PostgreSQL `.expect` reference (BUG-5, §4) is now `estate_registry.rs:762`.

### 1.0.4 -- 2026-10-16

- Swift symbol `frozenPostgreSQLRefusal(frozen:backend:)` (§7.1, §8): `run()` refuses a frozen PostgreSQL record before the storage is built, after the catalog open (SPEC R-9, BUG-7). §5.1 step 5b carries the exact stderr line; §6 "Frozen, PostgreSQL" row and the §5.2 PostgreSQL open paragraph updated: Rust refuses in AriaMcpKit with its own text (SPEC BUG-3, closed). Test `FrozenPostgreSQLTests`, 3 tests (§9). §3, §5.1 and §6 line references moved by the new block.

### 1.0.3 -- 2026-10-15

- Test target dependency `PostgresNIO` replaced by `PersistenceKitPostgreSQLTestSupport`; the live reopen test takes its database from the `.freshPostgreSQLDatabase` trait (R-26). No change to the contract or the symbol surface.

### 1.0.2 -- 2026-10-15

- Launch-sequence line references (§5.1, §5.2, §6) moved by the comment trim of the source files; comment-only change in the code, no behaviour change.

### 1.0.1 -- 2026-10-15

- Swift symbol `postgreSQLStorage(connectionString:)`, extracted from `run()`;
  launch-sequence line references updated; test `PostgreSQLEstateReopenTests`
  (SPEC S-15); test target dependencies `AriaMCP`, `PersistenceKitPostgreSQL`,
  `PostgresNIO`.

### 1.0.0 -- 2026-10-14

- First version. Command line with exact refusal text per port, environment,
  exit codes, the launch sequence and stderr lines per port, the per-port
  differences table, the symbol surface, the Swift-Rust mapping and the tests.
  Frozen with `--in-memory` is listed under SPEC BUG-1 (refused by contract,
  served by Rust); the SPEC's rulings are R-1 to R-4. `ARIA_MCP_OBSERVER`
  citations name the code lines (`Observer.swift:115`, `:129`;
  `ResidentDaemon.swift:202`, `:994`), not the doc comments. The frozen
  missing-file row says Swift refuses before any estate file or directory is
  created; the catalog open that precedes it in both ports is SPEC BUG-7.
  The Rust launch row says `server.rs:112` runs before the frozen
  existing-estate refusal (`estate_registry.rs:424-425`), the check SPEC BUG-2
  names.

## Earlier entries, moved from ARIA_MCP_SERVER_SPEC.md on 2026-11-13

### 1.5.1 -- 2026-11-08

- Clarify in the INTERFACE the stdio tests' write, close and read order, 30-second bound, reaped-child, scratch-removal and in-memory startup line assertions. PATCH under `VERSIONING.md` §3; the behavioural requirement is unchanged.

### 1.5.0 -- 2026-11-07

- Document the Swift and Rust stdio tools/list binary tests (R-338 item 2).

### 1.4.0 -- 2026-11-06

- R-334 step 5 (test-step-5-aria-mcp-server): the test pins change; no requirement changed.
  - Removed 13 tests that repeat another test's point or test AriaMcpKit code only (R-338):
    - Swift: `frozenOlderStampIsRefusedAndTheFilesAreUnchanged`, `frozenWithCatalogLeavesCatalogBytesUnchanged`, `theRefusalDoesNotEchoTheConnectionString`, `plaintextCreationDoesNotEmitAnEncryptionPendingNotice`, `redactedReplacesTheBarePassword`, `otherEnvironmentValuesLeaveInMemoryLive`, `frozenWithoutInMemoryIsNotRefused`.
    - Rust: `frozen_with_catalog_leaves_catalog_bytes_unchanged`, `plaintext_creation_does_not_emit_an_encryption_pending_notice`, `other_environment_values_leave_in_memory_live`, `frozen_without_in_memory_is_not_refused`, and `rust/tests/estate_selection.rs` (both tests, AriaMcpKit's gate, pinned in AriaMcpKit).
  - Added pins:
    - argument parsing order and composition (S-1, S-2), three twins;
    - through the built binary in both ports: `--help` on stdout (S-1, S-13), the refused command line's exit 1 (S-3, now pinned in Rust too), a live unknown `--db` (S-14), and the transient half of the S-17 plaintext-creation gate;
    - Swift only: the invalid `MOOTX01_HTTP_PORT` startup failure (S-14).
  - The Swift frozen-refusal binary runner now asserts empty stdout (S-13).
  - Body `main.rs` line cites are re-derived. MINOR under `VERSIONING.md` §3: test pins added. The SPEC and INTERFACE share the version.


### 1.3.12 -- 2026-11-06

- No requirement changes. The SPEC moves to 1.3.12 with the INTERFACE, whose live-estate test ceilings now read 180 s; the two documents share one version. PATCH under `VERSIONING.md` §3.

### 1.3.11 -- 2026-11-05

- No requirement changes. The Swift line cites after `AriaMCPMain.swift:614` follow the code, which moved when `seedChartersIfRegistered` gained its `seed:` overload: §12 `frozenInMemoryOrHTTPRefusal` at `:726-729`, `frozenPostgreSQLRefusal(frozen:backend:)` at `:738-741`, and the `reportPlaintextCreation` helper at `:759-766`. The SPEC moves to 1.3.11 with the INTERFACE, whose test-shape text follows the rewritten tests. PATCH under `VERSIONING.md` §3.

### 1.3.10 -- 2026-10-29

- No requirement changes. The S-15 row states the live test's gate as PersistenceKit's required switch (S-168): it runs on a non-empty `POSTGRES_TEST_URL`; with the URL unset or empty it fails when `POSTGRES_TEST_REQUIRED` is exactly `1` and is a recorded skip otherwise. The SPEC moves to 1.3.10 with the INTERFACE. PATCH under `VERSIONING.md` §3.

### 1.3.9 -- 2026-10-29

- No requirement changes. The SPEC moves to 1.3.9 with the INTERFACE, whose §8 row now states that the Swift serve refuses a symbolic link to a zero-length file in the posture resolve, before any key resolution or mint and before the format check, where Rust refuses it at its early guard. §7 item 1's statement that the two predicates differ on that link stands. PATCH under `VERSIONING.md` §3.

### 1.3.8 -- 2026-10-29

- §7 item 1 (S-11) states what "existing estate" already meant: a regular file of at least one byte at the estate's database path. A directory or another non-file there, whatever size it reports, is refused under frozen before the posture resolve, which would read a directory as a new estate and, for a registered record, mint its first key. This clarifies the requirement and fixes a defect against it; nothing is relaxed. Swift `holdsEstate(at:)` now checks the file type by `stat` (links followed); Rust `frozen_missing_estate_refusal` requires `metadata.is_file()`. The Rust test agrees with AriaMcpKit's `estate_file_exists` for a regular file and is no longer called its twin, because that predicate admits a directory. §7 item 1 records that the two ports' predicates agree on absent, zero-length and non-file paths but still differ on unreadable metadata and on a link to a zero-length file (INTERFACE §8).
- §11 S-11 names the new pins: Swift `frozenDirectoryAtDatabasePathIsRefusedBeforePosture` and `holdsEstateCountsOnlyRegularFiles` (`FrozenCatalogOpenTests`, now 6), Rust `frozen_with_directory_at_estate_path_refuses_and_writes_nothing` (`tests/frozen_catalog_open.rs`, now 4). The violation marker (BUG K-746) is unchanged. §12 BUG-2 and BUG-7 state the non-file refusal; BUG-7 stays closed.
- Swift cites after `holdsEstate` are re-derived (+9 lines) in §6, §7, §12 and §13. Rust `main.rs` cites are unchanged.

### 1.3.7 -- 2026-10-29

- BUG-7 closed (S-215, S-11). A frozen `aria-mcp` opens the catalog through GeniusLocusKit's read-only entries, Swift `EstateCatalog.openFrozen(selecting:)` / `openFrozen()` and Rust `EstateCatalog::open_frozen_selecting` / `open_frozen`, which write no catalog file and no configuration directory and run no flat-layout adoption. Rust `main` refuses a frozen SQLite record whose file is absent or zero-length (`frozen_missing_estate_refusal`) before the encryption posture is resolved, so a frozen run mints no key or key backup; it prints AriaMcpKit's `FROZEN_SQLITE_FIRST_RUN_REFUSED` line bare and exits 1, the same final line as before, without the estate, banner and opening lines that preceded it. §7 items 1 and 3 state the frozen catalog open and the Rust refusal; §6 item 3 states that the non-frozen catalog open still creates a missing catalog and, in Swift, still runs the flat-layout adoption until GeniusLocusKit moves it off `open()`. §12 BUG-7 is kept, marked closed, with re-derived GeniusLocusKit cites; BUG-2 notes that Rust `aria-mcp` refuses before the kit's first-run refusal; the Owners paragraph follows.
- §4 item 1 (S-139): `--db <dir>/<name>` selects the registered record whose directory is the canonical `<dir>/<name>/`, under its registered posture; only a path no registered record owns attaches a transient record.
- §11 S-11 names the new pins (Swift `FrozenCatalogOpenTests`, 4; Rust `tests/frozen_catalog_open.rs`, 3, and `main.rs` `mod frozen_missing_estate_tests`, 4). Its violation marker names BUG K-746, which still breaks the no-write rule for a refused rollback-journal file, in place of BUG-7.
- Body cites of `AriaMCPMain.swift` and `rust/src/main.rs` re-derived after the fix moved them.
- PATCH under `VERSIONING.md` §3: a defect fix that brings both ports to requirements §7 and S-11 already state; no requirement is added or removed, and the program's public interface is unchanged (the Rust helper is `pub(crate)`). INTERFACE moves to 1.3.7 with it.

### 1.3.6 -- 2026-10-28

- K-750: the changelog entries of 1.3.4 and earlier are restored to their text before the 1.3.5 citation refresh. That refresh had also rewritten line numbers inside them; a changelog entry records the lines as they were when it was written. The body citations stay as re-derived in 1.3.5. No requirement changed. PATCH under `VERSIONING.md` §3. INTERFACE moves to 1.3.6 with it.

### 1.3.5 -- 2026-10-28

- K-748: the BUG K-746 entry in §12 states the defect itself and no longer names who observed it.
- The Rust `estate_registry.rs` and `server.rs` line cites are re-derived against the current AriaMcpKit source. §6 item 4 restates the Rust `refresh_sqlite_manifest` and `require_requested_posture` from that source: the refresh rechecks the posture against the opened file before its frozen return, a plaintext request over an absent or empty file with an install key beside it is refused (S-206), and a plaintext file with a key beside it is admitted under either request (S-208). The earlier "one admitted exception" sentence is replaced.
- No requirement changed: the text states shipped AriaMcpKit behaviour. PATCH under `VERSIONING.md` §3. INTERFACE moves to 1.3.5 with it.

### 1.3.4 -- 2026-10-28

- K-746, S-214: §7 item 1 is restored to the unqualified requirement: a refused open of an existing SQLite estate leaves the file unchanged, the main file and its `-wal` byte-identical. The 1.3.3 qualification to WAL-mode, checkpointed estates is withdrawn: it narrowed a requirement to match an observed defect. §12 adds BUG K-746, which records the defect (a refused open of a rollback-journal file is switched to WAL, header bytes 18-19) and its owner, PersistenceKit, until that fix lands.
- PATCH under `VERSIONING.md` §3: the requirement text returns to what R-287 item 4 and S-195 items 4 and 6 state; no requirement is added or removed. INTERFACE moves to 1.3.4 with it.

### 1.3.3 -- 2026-10-28

- S-207, S-208: an existing SQLite file's posture is observed, not requested. The file header decides it; for an absent or zero-length file the estate's own manifest declaration and its custody decide it. No caller supplies a requested posture, because `aria-mcp`'s arguments carry no encryption value. §6 item 2 states the four probed cases as behaviour: a transient estate whose file is ciphertext is refused; a registered estate whose manifest declares encryption, with its file absent and no key, is refused with `encryptedManifestWithoutKey`; a plaintext file with a key waiting opens plaintext with the encryption-pending notice whichever posture the manifest declares (R-32; S-208); a registered estate whose manifest declares plaintext over a ciphertext file opens encrypted. §7 item 1 states that a frozen open observes the posture the same way.
- §6 item 4 restates the Rust `estate.json` refresh from the current AriaMcpKit source: it runs on every live SQLite open after the migration chain and rewrites a manifest that differs; a frozen open returns at once.
- Every Rust file:line cite in §6, §7, §12 and §13 is re-derived against the current AriaMcpKit and GeniusLocusKit source; moved symbols carry their new lines and cites that still hold are unchanged.
- The byte-identity statements for a refused SQLite open (§7 item 1) are qualified to WAL-mode, checkpointed estates: a refused open of a rollback-journal file was observed to change header bytes 18-19.
- PATCH under `VERSIONING.md` §3: the posture rule states shipped behaviour and adds no requirement; citations are corrected.

### 1.3.2 -- 2026-10-28

- S-189, S-147 item 2: the format-refusal text is per port. §7 item 1 no longer requires the typed `EstateFormatError` of both ports: an existing SQLite estate whose stamp is not current is refused, exit 1, before anything is written, and the text is per port. Swift refuses with its typed `EstateFormatError` (`ARIA_MCP fatal: <EstateFormatError description>`); Rust prints `aria-mcp: cannot open SQLite estate at "<path>": <MigrationChainError message>`, a `String` carrying the typed check's Display. §6 item 3 states the Rust shape as settled by S-189 and removes the refusal text from the remaining Rust divergences; geometry normalization, the PostgreSQL write before refusal, and the `estate.json` refresh (item 4) stay stated. PATCH under `VERSIONING.md` §3: a settled ruling recorded, no behaviour changed.

### 1.3.1 -- 2026-10-28

- Correction of the Rust statements after the AriaMcpKit change that added the format-stamp check to the Rust SQLite open ahead of geometry normalization and the store open. §6 items 3-4 and §7 item 1 now state the early check, live and frozen, and the Rust steps that follow it: geometry normalization of an admitted existing estate, the migration chain (which converts nothing on an admitted estate), and the `estate.json` refresh (which writes only when the manifest differs). The statements that the Rust open has no stamp check, that it migrates an older stamp forward, and that the frozen check runs late are withdrawn. §6 item 3 and §7 item 1 state the Rust PostgreSQL open's write before its chain refuses, for an older stamp and a newer one. §6 item 3 and §7 item 1 qualify the Rust check's no-write statement: no stamp, normalization, chain or parked-error write, with the check's own storage open and close as connection setup that may checkpoint committed `-wal` frames (S-125 item 3). §6 item 3 states that the Rust refusal is a `String` formatted from the `MigrationChainError` message, a divergence from §7 item 1's typed `EstateFormatError`. §11 S-11 names the AriaMcpKit test file that pins the Rust refusal. BUG-5 is closed for an ordinary PostgreSQL-open failure: it returns `Err` and exits 1 through `runtime.rs:300-306`, with no `.expect` on that path; poisoned-mutex `lock().unwrap()` panics elsewhere in `estate_registry.rs` are not claimed away. The line cites in §6, §7, §12 BUG-2, BUG-3 and BUG-5, and §13 R-1 and R-3 are re-derived against the current AriaMcpKit and GeniusLocusKit source. No requirement is added or removed, and the divergences that remain are stated, not closed. PATCH under `VERSIONING.md` §3: correction and clarification.

### 1.3.0 -- 2026-10-28

- The open rule is restated to match S-125 item 2 and GeniusLocusKit SPEC §12.1.3: creating is not opening. The 1.2.x text described the Swift open as running no `prepare` and no manifest refresh, with no creation path; that is wrong for a new estate. A new estate (a SQLite file absent or zero-length, `--in-memory`, or PostgreSQL) is stamped current by `GLKMigrationCatalog.prepare` after the open, and a new SQLite estate gets its `estate.json` once from `EstateManifestRefresh.afterPrepare`. An existing non-empty SQLite estate is check-only: its format stamp is checked before any open, and the open runs no `prepare` and no manifest refresh (§6 items 3-4, §7 item 1). PostgreSQL keeps `prepare` until GeniusLocusKit gives a new-database signal, with no manifest refresh. §7 item 1 states the byte-identity limit for a retained WAL. §7 item 3 says a frozen serve never runs `prepare`. §11 S-11 names the current format-stamp tests (ten functions, twelve cases) and records the frozen zero-length refusal as pinned. §12 BUG-2, BUG-3, BUG-6 and BUG-7 and §13 R-1 and R-3 cites are re-derived to the current Swift source, and BUG-7 cites `Package.swift:44`. Rust lines are unchanged; the Rust leg is AriaMcpKit's lane. Version: MINOR under `VERSIONING.md` §3.3. The change adds requirements the 1.2.x text did not state (creation stamping, the new-estate manifest refresh, the PostgreSQL `prepare` rule), and it keeps every requirement the existing-estate rule stated. INTERFACE moves to 1.3.0 with it.

### 1.2.1 -- 2026-10-28

- Rework of 1.2.0, no requirement changed. §6 items 3-4 and §7 items 1 and 3: "never migrates" now says what it covers (GeniusLocusKit format conversion after the catalog open) and names the exception it does not cover, the catalog open's `FlatLayoutMigration` flat-layout adoption (BUG-7), with the owning-lane work; the `estate.json` refresh is told apart from the LocusKit manifest keys the Swift open still writes. §7 items 1 and 3: "before every open and create" is stated as before `Estate.create`, `kit.open` and any schema initialization, with the storage connection the stamp read needs named as the one open that precedes the check, and the main-file and `-wal` byte-identical requirement kept. §6 item 3: the Rust divergence also names geometry normalization and the frozen Rust check's late position. §12 BUG-7: the finding that the catalog-open doc comments say "Nothing is written" is withdrawn (they now say the `open()` creates the catalog on a first run); the write-before-refusal defect stands. Rust and GeniusLocusKit line cites in §6, §7, §12 BUG-2, BUG-3 and BUG-7 and §13 R-3 re-derived. The front-matter `relates_to` entries use bare filenames. PATCH under `VERSIONING.md` §3: clarification and correction.

### 1.2.0 -- 2026-10-28

- R-287 items 2-3, S-125, S-147: the SQLite open checks the GLK format stamp before any open, create or write, and no longer migrates or refreshes the manifest. §7 item 1 now states the refusal as a requirement: an existing, non-empty SQLite estate whose stamp is not current is refused with its typed `EstateFormatError`, exit 1, before `Estate.create`, `kit.open` or any write, frozen and live alike; the files stay byte-identical. §6 items 3-4 state that the Swift open neither migrates nor refreshes `estate.json` (conversion runs only from `mootx01 upgrade`). The Rust port is not yet at parity: AriaMcpKit has no stamp check on a live open and still runs its migration chain and manifest refresh, a stated divergence. A frozen zero-length file is refused like an absent one (`holdsEstate`). §10 drops "migration" from the exit-1 row. §11 S-11 names the eight new Swift tests. §12 BUG-2 and BUG-7 no longer describe a manifest refresh or a late frozen refusal for the Swift open. Line cites re-derived against the current Swift source. MINOR under `VERSIONING.md` §3: the refusal ordering is now a stated requirement.

### 1.1.7 -- 2026-10-24

- glk-now-callers-ams: the version follows the INTERFACE (RULINGS R-2). The INTERFACE names `rebuildDerivedAccelerators(for:now:frozen:)`; no SPEC requirement changed. PATCH under `VERSIONING.md` §3.

### 1.1.6 -- 2026-10-24

- K-601: the version follows the INTERFACE (RULINGS R-2). The INTERFACE row for frozen with `--in-memory` now says BUG-1 is closed in every port and host; no SPEC requirement or defect text changed. PATCH under `VERSIONING.md` §3.

### 1.1.5 -- 2026-10-24

- S-61: BUG-1 is closed for the Rust `mootx01 serve` host as well. `serve-frozen-in-memory` makes both ports of `mootx01 serve` refuse `--in-memory` with frozen before any catalog open. The BUG-1 entry and the Owners paragraph restate this, re-point the stale cites to `ServeCommand.swift:92-95` and `:196-200` and `serve.rs:288-290` and `:561-570`, and drop the D12 pointer. The serve hosts keep their own `mootx01 serve fatal:` texts. PATCH under `VERSIONING.md` §3: no requirement changed; the code now meets the requirement the spec already states.

### 1.1.4 -- 2026-10-24

- S-58: Rust `aria-mcp` refuses frozen with `--in-memory` or a non-empty `MOOTX01_HTTP_PORT` in `main`, before the catalog open, with the line `ARIA_MCP fatal: frozen mode requires an existing estate over stdio.` and exit 1. That is Swift's line, so the refusal is now one line in both ports (§7.1 item 1, BUG-1, BUG-7). The helper is renamed `frozen_in_memory_or_http_refusal`. Tests pin the HTTP half in `main.rs` `mod frozen_in_memory_tests`, in `tests/frozen_in_memory_refusal.rs` and in the Swift `FrozenInMemoryRefusalTests` (S-11). The `main.rs` and `runtime.rs` cites are re-derived to the current source. The kit's own frozen HTTP guard (`runtime.rs:252-258`) is kept per S-58; this change does not decide what AriaMcpKit does with it. BUG-1's `mootx01 serve` half is untouched and waits for S-61. PATCH under `VERSIONING.md` §3: no requirement changed, and the refusal now meets the requirement the spec already states.

### 1.1.3 -- 2026-10-24

- comment-review-1024: the body citations of `AriaMCPMain.swift` (the launch sequence, the frozen refusals, the PostgreSQL and plaintext-creation helpers, the seeding and redaction helpers) and of `rust/src/main.rs` (the plaintext-creation helper at `:314-327`) are re-anchored to the current source. The comment edits moved those lines. Each new anchor was checked against the code it names. PATCH under `VERSIONING.md` §3: no requirement or surface changed. Changelog entries above are unchanged.

### 1.1.2 -- 2026-10-24

- K-559: the SPEC and INTERFACE share one version (RULINGS R-2). The INTERFACE reached 1.1.1 with D6 while the SPEC stayed at 1.1.0; both now carry 1.1.2, the version after the higher. PATCH under `VERSIONING.md` §3: no requirement or surface changed, the number alone is brought level.

### 1.1.0 -- 2026-10-24

- K-531: S-17 adds three requirements: a byte-identical plaintext-creation line in both ports, no such line for transient opens, and no encryption-pending notice for a new declared-plaintext estate. These are new requirements that do not invalidate existing ones, a MINOR change under `VERSIONING.md` §3.3; the SPEC and INTERFACE pair advances to 1.1.0.
- K-532: S-17 and BUG-6 record Swift `reportPlaintextCreation(_:manifestPath:warn:)` (`AriaMCPMain.swift:560-567`), called at `:221` inside the registered-only `else` (`:218-222`), before `reportEncryptionPending` (`:225`). The creation line and launch order are unchanged.
- `PlaintextCreationNoticeTests.swift` adds the three R-14 twins: `newPlaintextDeclaredEmitsTheExactSwiftNotice`, `otherPosturesEmitNoPlaintextCreationNotice` and `plaintextCreationDoesNotEmitAnEncryptionPendingNotice`. S-17 names all three alongside their Rust twins. These are helper-sink tests only: neither port's registered-only call-site gate is pinned by any test, and no binary-level test exists. Earlier changelog entries are unchanged.

### 1.0.11 -- 2026-10-24

- Swift pins for the frozen `--in-memory` and HTTP refusal (S-11, BUG-1). The check is `AriaMCPMain.frozenInMemoryOrHTTPRefusal(frozen:inMemory:httpPort:)`, called from `run()` before the catalog open (`AriaMCPMain.swift:127-134`). `FrozenInMemoryRefusalTests` pins it with eight tests: six mirror the Rust gates, and two cover the Swift-only HTTP half, one of them the empty-port case. S-11 and BUG-1 name the suite and tests; the Rust pins are unchanged.
- Body citations of `AriaMCPMain.swift` re-derived against the current file.

### 1.0.10 -- 2026-10-24

- BUG-6 closed: Rust `aria-mcp` reports a registered SQLite open with `NewPlaintextDeclared` using the exact Swift plaintext-creation line and the estate's `estate.json` path. §6.2 states the byte-identical line, its registered-only condition, transient exclusion and separation from the encryption-pending notice; the ownership note reflects closure.
- New invariant S-17 names the three Rust `plaintext_creation_tests` and records that Swift's inline `run()` branch has no dedicated sink test; neither port's call site is pinned. Current Rust citations re-derived: the registered-only call and pending notice at `main.rs:165-172`, the helper at `:305-318`, and the banner call at `:187`. Earlier changelog entries are unchanged.

### 1.0.9 -- 2026-10-24

- BUG-1 closed for Rust `aria-mcp`: frozen with `--in-memory` prints the Swift refusal line and exits 1 before the catalog open, including with an unknown `--db`. §4, §7.1, S-11, BUG-7 and ownership reflect that order. The Rust `mootx01 serve` half remains with `apps/mootx01` (D12).
- S-11 names the four pure refusal tests and two binary tests, which pin the condition, environment values, exact line, exit code and empty scratch directory. All current `main.rs` and AriaMcpKit `runtime.rs` citations are re-derived; frozen with HTTP remains refused by `run_mounted` after the catalog open.

### 1.0.8 -- 2026-10-19

- Rust `main.rs` line references moved by one comment line when the posture resolve switched to the key-origin form (`resolve_with_key_origin`): BUG-2 `main.rs:90-173`, BUG-6 `main.rs:144-162`, the banner call `main.rs:172`. No contract change.

### 1.0.7 -- 2026-10-17

- Encryption-pending notice (R-32): §6.2 states that a registered SQLite estate in GeniusLocusKit's encryption-pending posture opens plaintext and that both ports write one byte-identical stderr line, `ARIA_MCP warning: encryption pending: run mootx01 upgrade`, built from GeniusLocusKit's notice; the open is never refused for it. New invariant S-16, pinned by `EncryptionPendingNoticeTests` (Swift) and `main.rs` `mod encryption_pending_tests` (Rust). BUG-6 says the Rust posture block now also prints that notice; it is still silent for `NewPlaintextDeclared`.
- Line references moved by the new code, re-derived: Swift `AriaMCPMain.swift` §6 `:266`; BUG-2 `:299-312`; BUG-3 `:526-529`; BUG-4 `:367`; BUG-5 `:274-277`; R-1 `:342`, `:345`; §13 `:273`. Rust `main.rs` BUG-1 `:90-172`, BUG-6 `:143-161`, R-1 `:171`. References above `AriaMCPMain.swift:226` and `main.rs:154` are unchanged.

### 1.0.6 -- 2026-10-16

- S-10 is now pinned in Swift: `CharterSeedingTests` `seedingWarningRedactsTheConnectionString`, `seedingWarningWithoutASecretIsUnchanged`, `redactedReplacesEveryOccurrence`, `redactedReplacesTheBarePassword`, `redactedReplacesTheDecodedAndEncodedPassword`, `seedingFailureWarningRedactsThePassword`, `successfulSeedingEmitsNoWarning`. The Swift charter-seeding warning now redacts the connection string, so §6.2's PostgreSQL redaction holds on every Swift error line. §6.2 and S-10 also redact the password on its own, percent-encoded or decoded, since a driver error can name it without the rest of the string. `seedingFailureWarningRedactsThePassword` drives `seedChartersIfRegistered` through a real seeding failure and reads the line it emits through its `warn` sink. S-3 names the renamed test `usageExitCodeIsOne`.
- Swift `AriaMCPMain.swift` line references re-derived after the redaction helpers and the BUG-1 divergence comment moved the source, and again after the `warn` sink and the password redaction moved it (§6 `:261`; §7.1 `:207`, `:135`, `:191-194`; BUG-1 `:128-138`; BUG-2 `:207`, `:294-307`; BUG-3 `:191-194`, `:495-498`; BUG-4 `:362`; BUG-5 `:269-272`; BUG-6 `:221-224`; BUG-7 `:135`, `:145`, `:207`, `:191-194`; R-1 `:337`, `:340`; §13 `:268`). `main.rs` and the AriaMcpKit, GeniusLocusKit and `apps/mootx01` references from 1.0.5 checked and unchanged.

### 1.0.5 -- 2026-10-16

- Frozen PostgreSQL refusal: §7.1 and BUG-3 state the same line for both ports (AriaMcpKit 5.47.2). Rust refuses it at `estate_registry.rs:735-737` with the Swift text, after the catalog open.
- BUG-1: the HTTP half is closed (AriaMcpKit 5.47.0, `runtime.rs:178-184`); the `--in-memory` half stays open. BUG-2 is closed (AriaMcpKit 5.47.0): the frozen open creates no directory and skips the manifest refresh. Both keep their IDs.
- S-11 names only the open defects that violate §7 (BUG-1 for `--in-memory`, BUG-7).
- Line references follow the code with AriaMcpKit 5.47.2 merged. Re-derived against it: §6.3, §7.1, BUG-1 to BUG-5, BUG-7, R-1 and R-3, and the `serve.rs` reference in BUG-6. BUG-1 cites the Rust `mootx01 serve` frozen HTTP refusal at `serve.rs:288-299`. BUG-7 cites the GeniusLocusKit catalog lines in `exchange` numbering and states that Rust refuses frozen HTTP after the catalog open. BUG-2 says the frozen refusal leaves no estate directory behind, because the catalog open in BUG-7 can still write.

### 1.0.4 -- 2026-10-16

- Frozen PostgreSQL open refused (R-9): §7.1 states the refusal and its exact stderr line. Swift refuses before the PostgreSQL storage is built (`AriaMCPMain.frozenPostgreSQLRefusal(frozen:backend:)`), after the catalog open, so BUG-7 still applies. BUG-3 closed: Rust already refuses in AriaMcpKit (`estate_registry.rs:722-726`), with its own text. §6.3 and R-3 Rust provisioning line references re-derived. S-11 names the never-PostgreSQL rule and the Swift tests that pin the refusal. Swift `AriaMCPMain.swift` line references moved by the new block.

### 1.0.3 -- 2026-10-15

- Version level with the interface (1.0.3). The S-15 live reopen test now takes its database from `PersistenceKitPostgreSQLTestSupport`'s `.freshPostgreSQLDatabase` trait; no change to any invariant.

### 1.0.2 -- 2026-10-15

- Swift and Rust `AriaMCPMain.swift` / `main.rs` line references moved by the comment trim of the source files; comment-only change in the code, no behaviour change.

### 1.0.1 -- 2026-10-15

- PostgreSQL arm: one database is one estate (R-10). The minted `estateID` is
  a queue store ID, not the estate's identity (§5 backend bullet). New invariant
  S-15 with a live reopen test. Swift `AriaMCPMain.swift` line references
  moved by the PostgreSQL storage extraction.

### 1.0.0 -- 2026-10-14

- First version. Contract for the `aria-mcp` program written from the code in
  both ports: command line, estate selection and posture, backend selection,
  frozen posture, transports and telemetry, stdout and stderr, exit codes,
  invariants with the tests that pin them, seven known defects and four
  rulings needed. Frozen with `--in-memory` is refused under §7.1 (an
  in-memory estate never exists before the open), so Rust's acceptance is
  part of BUG-1, not a ruling. R-3 covers default encoder provisioning on
  both backends (Rust writes the key on every PostgreSQL open, on SQLite
  only at first run). §7.3 (a frozen serve writes nothing at open) and
  the §7 lead-in (a side-effect-free snapshot) were kept as the contract;
  the catalog open that can write before the frozen refusal, in both ports,
  is filed as BUG-7 for the GeniusLocusKit owner, and §7.1 states it as
  current behaviour that violates §7.3. §6.3 states that the server does not
  call `kit.provision`, that Swift's `Estate.create` on reopen is an
  idempotent re-stamp, and that a frozen PostgreSQL open writing the default
  encoder key is BUG-3. The BUG-7 and §7.1 wording names the frozen
  existing-estate refusal (Swift `AriaMCPMain.swift:194`, Rust
  `estate_registry.rs:424-425`) as the check the catalog open precedes, and
  records that Swift's HTTP and `--in-memory` refusal (`AriaMCPMain.swift:131`)
  comes before the catalog open; S-11 lists the defects that violate it today
  (BUG-1, BUG-2, BUG-3, BUG-7).

## 1.5.2 -- 2026-11-13

- 2026-11-13 — agent-ab4ec9e1d576e6624 (K-742): the aria-mcp-server SPEC, INTERFACE and AGENTS.md line cites are re-derived to the current AriaMcpKit, GeniusLocusKit and app source; the INTERFACE frozen-refusal row names run_mounted as the call site.

## 2.0.0 -- 2026-11-13

- 2026-11-12 — agent-ad94ff79e9be2ef78 (S-499, S-501, K-742): aria-mcp-server opens a new estate through createCurrentLayout with a token bound to the storage it opens, classifies PostgreSQL before the open, and passes the caller's instant to wireGLKSubstores.

## 3.0.0 -- 2026-11-28

- rxwyrymqspwlkotrmtvwmzoqsvvxttln: aria-mcp-server: a refused non-estate SQLite file keeps its bytes (admit, classify, refuse)
- zrmtrumzzzlzsqyyuwntpvwyskmstynt: aria-mcp-server: INTERFACE and AGENTS cites follow the split source files and moved code; five binary-startup tests move to the integration group; AGENTS re-points the App's ManagedServerTests; INTERFACE, SPEC and AGENTS state that both ports admit an existing SQLite file with no write of their own and refuse a file with no schema ledger as not an estate (K-746 closed for Rust)
- wtuywmqnwkwoqumqttmzszzwztynrztw: aria-mcp-server: an existing SQLite file with no PersistenceKit schema ledger that holds _storagekit_audit is refused as a pre-ledger estate, bytes untouched, with the line 'aria-mcp: cannot open SQLite estate at "<path>": the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped' (Swift; read through Storage.auditTableExists before activation); a file with neither keeps the not-an-estate refusal; integration test on a scratch copy of PersistenceKit's historical reserve-12 fixture; INTERFACE, SPEC and AGENTS follow
- pxrlprrrsowonprstmulyzqoosvmqpnq: aria-mcp-server: SPEC, INTERFACE, AGENTS and comment cites follow the split source files, renamed functions (run_mounted_with, serve_stdio) and moved kit lines; SPEC, INTERFACE and AGENTS state that both ports refuse a pre-ledger SQLite estate with the same line
- ynuuqurwymvonpknsmqmntwpzlruplvt: aria-mcp-server: migrate-partial refusal ZITs, close D10, re-pin AMK runtime.rs cites in INTERFACE
- kvtttwrtksyonktvmykktnpzoxnsqvut: aria-mcp-server: re-pin INTERFACE cites into AriaMcpKit Rust to develop
- vullsqkpopwqrswrmuwkrtmqyvmmqkwt: aria-mcp-server: a SQLite estate with a ledger and no format stamp prints one whole refusal line in both ports (combined-amk-1126)
- mwyvvylymklnzxymvkxzrysmsnoywtxx: aria-mcp-server docs: re-pin AriaMcpKit runtime.rs and estate_registry.rs cites in INTERFACE and AGENTS.md; INTERFACE names the Rust PostgreSQL format refusal line
- pmzopppywzqupuupyssquzrpnkxtlkst: orc: ARIA_MCP_SERVER_SPEC cites into AriaMcpKit's Rust estate registry, runtime and SQLite admission and into aria-mcp-server's Swift run and SQLite storage re-pinned to the code; the R-3 PostgreSQL arm states what the comment at the provisioning call says; the aria-mcp-server INTERFACE and SPEC public twins regenerated
- ptvylxtzxtzonnpnvwkovtuvpywqkszm: aria-mcp-server docs: cite AriaMcpKit code by file and symbol, not line, in INTERFACE and AGENTS.md
- qysunsypnzlrnpklmvqqlslrpqsmnnov: docs(orc): land the lanes' SPEC drafts, cite AriaMcpKit by symbol in the server SPEC

## 3.0.1 -- 2026-12-09

- zosslmlysptqtzmzkosllvypmoqwqqxv: land zosslmlysptqtzmzkosllvypmoqwqqxv (zone/orc)
- ywvsxzwqvvorxkxqmtrlmkkyuqplvzuo: land ywvsxzwqvvorxkxqmtrlmkkyuqplvzuo (aria-mcp-server)

## 3.0.2 -- 2026-12-10

- vqolnuvzyswuxrxllvkvulmkknwwossk: aria-mcp-server: openEstate passes run()'s start instant to LocusKit Estate.create (stage 2 of LocusKit now threading); tests pass fixed instants; PostgreSQLEstateReopenTests moves to the integration target. Docs: AGENTS.md and INTERFACE name now and the test move; AriaMcpKit cites re-pointed to the files its small-files split made; run() step cites re-pinned; public twin regenerated.

## 3.0.3 -- 2026-12-10

- szummxmozpsnxkkpvlzqvyppnmsrlsuo: land szummxmozpsnxkkpvlzqvyppnmsrlsuo (orc)

## 3.0.4 -- 2026-12-10

- pyvsrttonzxvmoousrowpotuvmvmsnkx: land pyvsrttonzxvmoousrowpotuvmvmsnkx (aria-mcp-server)

## 3.0.5 -- 2026-12-14

- rsmxszqsnuqwmlmqnqmzstmnopwyvqkr: land rsmxszqsnuqwmlmqnqmzstmnopwyvqkr (aria-mcp-server)

## 3.0.6 -- 2026-12-15

- lnwzxsnywoqoztykvwxztsurwypzowlx: land lnwzxsnywoqoztykvwxztsurwypzowlx (aria-mcp-server)

## 3.0.7 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 4.0.0 -- 2026-12-22

- ulonmwuoznrumtqvsqkqkstututtuzzs: feat(aria-mcp-server): aria-mcp listens before the matrix rebuild; a non-current PostgreSQL stamp is refused before any write

## 5.0.0 -- 2026-12-22

- mnolvutowpxptsnmoptuwrrzkxsqqpvr: land mnolvutowpxptsnmoptuwrrzkxsqqpvr (aria-mcp-server)

## 5.0.1 -- 2026-12-23

- rpslsurkwvvxxynototzpunoqrlymqzr: aria-mcp-server: mnolvuto fix-forwards, HTTP port refused before listen, docs

## 5.0.2 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 5.0.3 -- 2026-12-24

- rxlszlxumxrllpvlvmvpsywmzkrzyttt: land rxlszlxumxrllpvlvmvpsywmzkrzyttt (aria-mcp-server)

## 5.0.4 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 5.0.5 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 5.0.6 -- 2026-12-28

- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
