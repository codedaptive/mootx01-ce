# MOOT_MGR changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOT_MGR_INTERFACE.md on 2026-11-11

### 7.2.11 -- 2026-11-10

MOOT_MGR docs: restore dated history lines that an earlier annotation pass changed to their original text

### 7.2.10 -- 2026-11-09

PATCH: Mark removed test files in history, refresh current source anchors and
update the control-channel test count. No public symbol or wire-format change.

### 7.2.9 -- 2026-11-09

PATCH: Observer timestamp text in both ports follows PersistenceKit ISO8601: half-up
milliseconds, proleptic Gregorian, and a years 0001-9999 clamp, as specified by
the ObserverSink store rule. Swift uses the shared formatter and parser; Rust uses
the shared formatter. Test inventory and anchors are refreshed; no public symbol
or wire-format change.

### 7.2.8 -- 2026-11-09

PATCH, test support only: the Swift UDS provision probes wait on the server's close (`udsRoundTripToClose`), as Rust's do, rather than a 30 s client deadline (R-329); no public symbol, wire format or contract changes.

### 7.2.7 -- 2026-11-08

PATCH: Comment and citation corrections; file:line anchors re-pointed to current source; no public API change.

### 7.2.6 -- 2026-11-07

PATCH: On Unix, a valid UTF-8 line read in full within the 2 s deadline and
64 KiB cap is dispatched even after the client fully closes; the reply write
finds no reader. A line not read before expiry is still dropped. Swift waits for
readability with `poll()` on the remaining deadline; Rust re-arms the receive
timeout and switches to nonblocking reads if the re-arm is refused, as on
Darwin after full client close. Buffered bytes and EOF are read at once; a read
that would wait fails with `WouldBlock` and drops the request, as does failure
to make the stream nonblocking. No read waits past the deadline. Swift retries
`recv` on `EINTR`, matching Rust;
Windows is unchanged. Refresh Swift and Rust control-channel source anchors and
document Swift's readiness helper. Inventory: `ControlChannelTests.swift` 24 declarations (9 lifecycle),
new `UDSControlTestClientTests.swift` 1 (`replyBufferedBeforeClientHalfClose`),
and Rust `src/control_channel.rs` 20, including the paired complete-line-before-
client-close dispatch regressions.

### 7.2.5 -- 2026-11-06

PATCH (R-334 steps 2-5, R-338): refresh §5 per-file declarations and anchors for
20 Swift test files and 13 Rust integration-test modules plus the inline tests.
The inventory covers body/control-line boundaries, token and Origin refusals,
retention and admin refusal detail, injected FDC-label pass-through, monitoring
OFF across restart, sorted lexicon acceptance and the Rust one-shot fatal-line
twin. Remove deleted SIGPIPE files, SSE/client-harness tests, duplicate and
other-kit assertions; record the Rust lifetime test and four R-326 disables.
Remove the unsupported slow-test labels after serial timing. No production
behaviour or public interface change.

### 7.2.4 -- 2026-11-06

PATCH (mgr-r326-no-keychain consolidation, Orc #10314; R-326, S-348 R1/R2,
S-350/S-377, S-370, S-323, R-329): document the PersistenceKit `DatabaseKeyStore`
factory and `InMemoryDatabaseKeyStore` test custody, internal `ResidentHost`
lifetime/key-store initializer, Swift `fetchARIAData(from:cap:session:)` and
internal redirect delegate, internal `makeStorage` / `hostRowForTest`,
`FDCFacts` / `LatticeFDC` / `useFDCFacts` and the enrichers' `fdc` parameter,
`PersistenceKitSQLiteTestSupport` dependency and test-support helpers. Test
rewrites use estate-free rows/storage and injected FDC facts where appropriate.
Ruling 4: the Rust lifetime twin proves the Durable default by value and
provisions only Ephemeral; S-349 is the one Durable provision. Both ports'
control-channel probes wait on the server's close (R-329). 116 tests are
re-enabled, gate f under the Coord-moot-mgr ruling (factory never invoked);
the disabled inventory is the four permanent (R-327). Proxy deadline-test wording and source anchors follow the
code. No production behaviour or public interface change.

### 7.2.3 -- 2026-11-06

PATCH (R-326, S-359): document Rust integration test lifetime support, correct the SSE deadline test inventory and refresh source anchors. No production behaviour change.

### 7.2.2 -- 2026-11-06

PATCH (R-326, S-348 R2, S-350): document the internal estate lifetime seams, disabled test inventory and Keychain-free test support; anchors refreshed. No public interface change.

### 7.2.1 -- 2026-11-05

PATCH (test-migration-fixes-rust; S-323/S-327): Rust test inventory and anchors
are refreshed for estate-free unit tests and the internal FDC and hosted-row test
seams. No public interface change.

### 7.2.0 -- 2026-11-01

MINOR (VERSIONING §1.2, §3.3): new public API in both ports for the fatal line
(SPEC §7, Orc-Moot #3881); code built against 7.1.4 still compiles.

- § 1: `FatalLine.swift` and `src/fatal_line.rs` are listed; the `lib.rs` entry
  names its parts instead of a line range.
- § 2: a `Fatal line` row.
- § 3: Swift `FatalLine.redactedPath`, `redactKnownPaths(_:paths:)` and
  `line(context:detail:paths:)`, `ManagerConfig.privatePaths` and
  `ResidentHostConfig.privatePaths`; Rust `moot_mgr::fatal_line::{REDACTED_PATH,
  redact_known_paths, fatal_line}`, `ManagerConfig::private_paths` and
  `ResidentHostConfig::private_paths`, with what each list holds and the redaction
  variants and order: each path and each of its ancestors (never `""`, a bare
  separator or a drive root), each as written, escaped 1 to 3 times, as its last
  component in curly quotes (the quotes replaced too) and, in Swift, as its file-URL
  form; over-redaction of an unrelated string sharing an ancestor is accepted. The
  binary entry row names the three contexts and the print path by symbol instead of
  line numbers.
- § 3: byte-identity deduplication and matching preserve NFC/NFD spellings;
  dot-only bases and quoted dot components are excluded. The collection timing
  and Swift-only file-URL exception are explicit, and Rust config enumeration
  avoids raw-value panics on non-UTF-8 environment entries.
- § 4: `ManagerError` gains Display (Rust) and `CustomStringConvertible` (Swift):
  `manager not started`, `invalid retention window`, Rust `storage error: <reason>`.
  The table cites the enum and the `From` impl by symbol, which move with this
  change; the `manager.rs` anchors `:61` and `:64-70` were already stale.
- § 5: `FatalLineTests.swift` (14), `tests/fatal_line_tests.rs` (11) and
  `tests/fatal_line_binary_tests.rs` (2, Unix only): eleven R-14 twins,
  T1 to T7 and T9 to T12; Swift-only T7b, file URL and shipping one-shot T14;
  Rust-only shipping serve T8 and non-UTF-8 environment T13.
- § 6: the CLI failure lines; `HOME` / `USERPROFILE` as read by Rust's
  `ResidentHostConfig::private_paths`.
- Concordance: a `Fatal line` row; the Rust-only and Swift-only notes name the
  Event Log copy and the file-URL form.
- Anchors: the line citations into `ResidentHost.swift`, `resident_host.rs`,
  `manager.rs`, `ManagerConfig.swift`, `manager_config.rs`, `lib.rs`, `main.rs` and
  `MootMgrMain.swift` in § 2, § 3, the concordance and Known gaps follow the lines
  this change inserts. `ManagerConfig.swift:148` (BUG-16, the store override read)
  replaces a stale `:125`, and the Rust daemon-base rule's `new` and
  `from_environment` citations read `:131` and `:193`, not the stale `:130` and
  `:190`. The host constants and identity-folder assignment anchors follow
  their current declarations.

Paired with MOOT_MGR_SPEC.md 7.2.0.

### 7.1.4 -- 2026-10-29

PATCH (VERSIONING §3.3), test inventory wording only; no public symbol, wire format or
contract changes.

- §5 Swift, `TestClientSIGPIPETests.swift`: the row states the gate as it now stands. The
  test changes no process-wide SIGPIPE disposition and is not serialized; on Darwin it
  requires `SO_NOSIGPIPE` set before the closed-peer write, then expects EPIPE; on Linux
  it blocks SIGPIPE on the writing thread only and drains it with a zero-timeout
  `sigtimedwait` repeated on EINTR, and that branch has not been compiled or run. The
  7.1.3 row described a serialized test that swapped the process-wide disposition.
- §5 Rust, `tests/sigpipe_tests.rs`: the row names the std client's `BrokenPipe` outcome
  as the pinned promise and states that the test isolates no single std layer; the 7.1.3
  row credited the runtime's SIGPIPE ignore alone.

Paired with MOOT_MGR_SPEC.md 7.1.4.

### 7.1.3 -- 2026-10-29

PATCH (VERSIONING §3.3), test inventory only; no public symbol, wire format or contract
changes.

- §5 Swift: a row for `TestClientSIGPIPETests.swift` (1 `@Test`), the gate that a write
  through the loopback client's helpers into a peer-closed socket returns EPIPE and posts
  no SIGPIPE; the `LoopbackHTTPTestClient.swift` row names those helpers
  (`loopbackClientDisableSIGPIPE`, `loopbackClientWriteAll`).
- §5 Rust: a row for `tests/sigpipe_tests.rs` (1, `#[cfg(unix)]`), the twin, which pins
  that a std write to a dropped peer fails with `BrokenPipe`.
- §5 Rust, `tests/new_estate_posture_tests.rs`: the catalog seam and serial lock are held
  by every test that reads the catalog or the estates directory; `refusal_text_is_pinned`
  only formats two error details and takes neither.

Paired with MOOT_MGR_SPEC.md 7.1.3.

### 7.1.2 -- 2026-10-29

PATCH (VERSIONING §3.3), test names and counts only; no public symbol, wire format or
contract changes. K-771: the posture tests had no name in common across the ports (R-14).

- §5 Rust, `tests/new_estate_posture_tests.rs`: every test carries its Swift twin's
  function name in snake_case. One Swift test that is several Rust tests carries a case
  suffix: gate a `_default_estate` / `_encrypted_source`, gate f `_plaintext_default` /
  `_encrypted_default` / `_encrypted_source`, and the three S-222 tests `_resolve` /
  `_provision` (formerly `posture_*` / `provision_*`). The one rule-P test is split into
  its three Swift twins. New twins: gate b through a link to the estates directory
  (`#[cfg(unix)]`), gate f under an encrypted default, and `refusal_text_is_pinned`. The
  count goes from 25 to 30.
- §5 Swift, `NewEstatePostureTests.swift`: gate d1 is `gateD1UnreadableKeyRefusesAndIsUnchanged`,
  a name both ports' scenarios fit; gate f runs under three scenarios (`GateFScenario`).
  Still 24 `@Test`, now 27 cases.
- §5 rows name the tests without a Rust twin (Swift gate d3 and
  `keyDirectoryIsOneForEverySpelling`; Rust gate b over a directory or a dangling link at
  `db.key`) and why: the custody differs by port.
- The concordance's new-estate posture row names the `_resolve` / `_provision` split.

Paired with MOOT_MGR_SPEC.md 7.1.2.

### 7.1.1 -- 2026-10-29

PATCH (VERSIONING §3.3), wording only; no count, public symbol, wire format or
contract changes.

- §5 Rust, the `src/estate_admin.rs` `#[cfg(test)]` row: the stale-read test is
  described by what it checks, a SQLite cached read that sees a write made through
  another path, and no longer carries a request label. The count stays 3.
- The 5.0.1 entry and its front-matter summary describe the same test without the
  label.

Paired with MOOT_MGR_SPEC.md 7.1.1. This entry makes no test-run claim.

### 7.1.0 -- 2026-10-28

MINOR (S-222): a changed behaviour of which catalog record decides the new-estate
posture; no public symbol, wire format, stored state or migration changes.

- §2 `NewEstatePostureSource` and the concordance: `defaultEstate` / `DefaultEstate`
  reads the `estate.json` `encryption` of the catalog record named `default`, found
  with `record(named: EstateCatalog.defaultName)` / `record_named(EstateCatalog::DEFAULT_NAME)`,
  not the catalog's active record; no record named `default` resolves to encrypted,
  like every other unreadable outcome. Known gaps, BUG-9 closure note: the setting is
  the record named `default`'s.
- §5 Swift: `NewEstatePostureTests.swift` holds 24 `@Test` (25 cases) in five suites;
  the new suite `NewEstatePostureNamedDefaultTests` adds three, each checking
  `resolve()` and a SQLite provision over a catalog where another estate is active.
  Rule P is described as reading the record named `default`.
- §5 Rust: `tests/new_estate_posture_tests.rs` holds 25, adding three `posture_*` and
  three `provision_*` tests for the same three cases.
- Anchors follow the code, which moved with the S-222 change: `EstateAdmin.swift`
  (`resolve()` `:95`; lines after it +6), `new_estate_posture.rs` (`NewEstatePosture`
  `:35`, `NewEstatePostureSource` `:52`, `resolve` `:67`, `key_path_is_clear` `:98`,
  `obtain_directory_key` `:131`), `estate_admin.rs` (lines after `:121` +1),
  `resident_host.rs` (+1 to +4 by position) and `lib.rs` (re-exports `:42-67`).

Paired with MOOT_MGR_SPEC.md 7.1.0. This entry makes no test-run claim.

### 7.0.5 -- 2026-10-28

PATCH: a corrected refusal guarantee; no public symbol, wire format, stored state,
behaviour or migration changes.

- §4 `AdminError` and §6 files written (`<estates-dir>/db.key`): a refusal never
  creates the estate file or its manifest. On Rust the key step's custody writes (the
  key file and the backup record) are made by EstateEncryption, and those writes are
  not atomic: a failed or raced write while creating a key, recreating one from its
  backup, or backing one up can leave a key file (partial or complete) in place, and
  the next start or create reports its state with the library's fix-it. Swift has no
  such case: a Keychain add is atomic, and a duplicate add adopts the existing item.
  7.0.3 and 7.0.4 named only `create_install_key` as able to leave a key file, and
  7.0.4 stated what the next start or create then does; `load_install_key` also writes
  the key file when it recreates an absent one from its backup record. That text is
  replaced, and the 7.0.4 account of the next start or create is withdrawn.
- §4: `plaintextWithEstateKey` / `PlaintextWithEstateKey` writes nothing because the
  plaintext check only reads the key.
- §6 Swift Keychain row: the atomic add is worded as the rule states it.
- The comments say the same: Rust the `estate_admin.rs` and `new_estate_posture.rs`
  module headers, `AdminError::EstateKeyUnavailable`, `make_storage`,
  `obtain_directory_key`, `reason_after_refused_create` and the key step in
  `ResidentHost::start`; Swift `AdminError.estateKeyUnavailable` and
  `EstateKeyCustody`; and the header of `tests/new_estate_posture_tests.rs`. Each edit
  above a cited line keeps its line count, so no anchor these documents cite moves.

Paired with MOOT_MGR_SPEC.md 7.0.5. This entry makes no test-run claim.

### 7.0.4 -- 2026-10-28

PATCH: a corrected recovery statement and refreshed anchors; no public symbol, wire
format, stored state, behaviour or migration changes.

- §4 `AdminError` and §6 files written (`<estates-dir>/db.key`): after Rust's
  `create_install_key` fails having written the key file, the next start and the next
  encrypted create load that key file against its backup record. They go on under
  that key when the record holds the same bytes, or when no record is there and the
  load writes one; they refuse while that write still fails (`InstallKeyUnavailable`),
  and for a record that holds other key bytes (`InstallKeyBackupMismatch`) or is
  unusable or belongs to another directory (`InstallKeyUnavailable`). 7.0.3 said they
  always refused, including when the record was never written. That text, and its
  summary in the 7.0.3 entry below, are corrected. The Rust doc comments on
  `AdminError::EstateKeyUnavailable`, `new_estate_key` and `obtain_directory_key` say
  the same.
- Anchors: `obtain_directory_key` is at `new_estate_posture.rs:123` and the restore
  refusal at `:130-139` (§3 key step, §4 `ManagerError`, §4 `AdminError`, §6
  `db.key`, the BUG-9 entry); in the BUG-9 entry, Swift `keyForNewEstate(posture:)` is
  at `EstateAdmin.swift:210` and `.fullDatabase(key:)` at `:662`.

Paired with MOOT_MGR_SPEC.md 7.0.4. This entry makes no test-run claim.

### 7.0.3 -- 2026-10-28

PATCH: a key-custody correction, a qualified guarantee, test inventory and anchors; no
public symbol, wire format, stored state or migration changes.

- §3 Key step (internal): Swift `EstateKeyCustody` resolves its account directory once,
  `keyDirectory` (`init(service:directory:)` `:145`, `keyDirectory(for:)` `:165`), the
  estates directory standardized with every symbolic link resolved; the Keychain store
  and the R-78 scan use it. The refusal still names the directory as the engine was
  given it.
- §4 `AdminError`: Swift's `estateKeyUnavailable` row names the plaintext create over an
  unreadable item. The statement that neither key case writes anything is qualified:
  no estate file and no manifest, and no key, except on Rust when PersistenceKit's
  `create_install_key` fails after writing the key file; the next start or encrypted
  create then loads that key file against its backup record (what follows is stated in
  7.0.4). Swift has no such case.
- §6 files written: the Swift Keychain row names the resolved account and the atomic
  add; the Rust `db.key` row carries the same qualification. The concordance row for
  the new-estate posture names the resolved account.
- §5 Swift: `NewEstatePostureTests.swift` holds 21 `@Test` (22 cases): a plaintext
  create through a link to the estates directory refuses over a key made under the
  real path (red before the fix: the create wrote a plaintext file); d3, a plaintext
  create over an unreadable item refuses with the key store's reason; the account
  directory is one for every spelling, before and after the directory exists; g3 pins
  the start's `StorageError.backendError` wrong-length reason. `EstateKeyTestSupport.swift`
  deletes items under the account custody derives. Rust: `tests/new_estate_posture_tests.rs`
  holds 19 tests: a plaintext create with a directory, and with a dangling symbolic link
  (`#[cfg(unix)]`), at `db.key` is refused with `PlaintextWithEstateKey` and writes
  nothing (guards on existing behaviour).
- Anchors in §2, §3, §4, §6, the concordance and the known gaps follow the line shifts
  in `EstateAdmin.swift` (+2 after line 55; +48 from line 139, the `EstateKeyCustody`
  declaration and its new members between them), `estate_admin.rs` (+2 after line 40,
  +12 from line 108, +13 after line 564, +15 after line 608) and `new_estate_posture.rs`
  (+1 after line 17, +4 after line 108), line numbers before the change.

Paired with MOOT_MGR_SPEC.md 7.0.3. This entry makes no test-run claim.

### 7.0.2 -- 2026-10-28

PATCH: test inventory and anchors, no normative change; no public symbol, wire format,
stored state or migration changes.

- §5 Rust: new row `tests/new_estate_posture_shipping_tests.rs`, 4 tests. They build
  the bare `EstateAdmin::new` (`Encrypted`) and the production
  `ResidentHostConfig::from_environment` (`DefaultEstate`, path fields moved into a
  scratch root) without naming a posture source, and drive `EstateAdmin::provision`
  and `ResidentHost::start`. The posture tests in the integration-test program are now
  21 (17 in `tests/new_estate_posture_tests.rs` and these 4); the 4 inline tests in
  `src/new_estate_posture.rs` are unchanged. The concordance rows for the resident
  host, the admin engine and the new-estate posture name the new file.
- §5 Swift: `NewEstatePostureTests.swift` and `EstateKeyTestSupport.swift` delete
  their Keychain items and scratch directories on a best-effort basis (a failure is
  ignored; a crash or a kill skips it); the rows said the items were removed.
- Anchors in §2, §3, §4, §6, the concordance and the known and closed gaps follow
  comment-only line shifts in `EstateAdmin.swift` (+2 after line 175),
  `estate_admin.rs` (+4 after line 103), `new_estate_posture.rs` (+3 after line 37,
  +5 after line 63, +7 after line 104, line numbers before the change) and
  `resident_host.rs` (+1 after line 100).

Paired with MOOT_MGR_SPEC.md 7.0.2. This entry makes no test-run claim.

### 7.0.1 -- 2026-10-28

PATCH: wording only, no normative change; no public symbol, wire format, stored state
or migration changes.

- §4 `ManagerError` and `AdminError`: the key step's failure detail was described as
  always the custody error's own text. It now names each reason, with anchors: the
  custody error's text when the key custody fails a load or create, and moot-mgr's
  own text for the Swift no-Keychain case, the Rust refusal of a restore over an
  unusable key file (also a start failure), and the Rust fallback for a key step that
  returns no key.
- Concordance notes: "Rust's constructors default to `Encrypted`" is replaced by the
  constructors that take `Encrypted` (`EstateAdmin::new`, `with_cache_config`, the
  memberwise `ResidentHostConfig::new`), `from_environment` selecting
  `DefaultEstate`, `ResidentHost::new` handing the config's source to its admin
  engine, and `with_posture_source`.
- The 7.0.0 entry is moved from the bottom of this changelog to sit directly under
  this one, newest first as VERSIONING §4 requires; its text is unchanged. Older
  entries keep their order.

Paired with MOOT_MGR_SPEC.md 7.0.1. This entry makes no test-run claim.

### 7.0.0 -- 2026-10-28

MAJOR (VERSIONING §1.1; R-298, amending S-209; BUG-9 closed). A new admin-plane
SQLite estate takes the default estate's encryption setting in both ports (SPEC
§12, §16). Code built against 6.0.8 no longer compiles: Swift `EstateAdmin.init` and
`ResidentHostConfig.init` gain required parameters, the Rust `ResidentHostConfig`
gains a public field, and both ports' `AdminError` gain two cases.

- §1: `EstateAdmin.swift` holds the posture types and the internal
  `EstateKeyCustody`; new Rust module `src/new_estate_posture.rs`; `lib.rs` module
  and re-export span `:41-66`; the Rust dev-dependency on genius-locus-kit with
  `test-seams`.
- §2: new types `NewEstatePosture` and `NewEstatePostureSource` in both ports
  (Rust re-exported at `lib.rs:64`). Host configuration gains Swift `estateKeyService`
  and `postureSource` (required init parameters) and Rust `posture_source`.
- §3: Swift `EstateAdmin.init(estatesDirectory:cacheConfig:postureSource:keychainService:)`;
  Rust `EstateAdmin::with_posture_source` and `with_install_key_backup`; the
  internal key step of each port (Swift `EstateKeyCustody.keyForNewEstate(posture:)`
  and `prepareForStart(posture:)`; Rust `obtain_directory_key` and
  `key_path_is_clear`); the host start's key step and construction wiring.
- §4: `estateKeyUnavailable(detail:)` / `EstateKeyUnavailable { reason }` and
  `plaintextWithEstateKey(directory:)` / `PlaintextWithEstateKey { directory }`,
  with their verb text; the start's key-step failures (`StorageError` in Swift,
  `ManagerError::Storage` in Rust).
- §5: Swift `NewEstatePostureTests.swift` (18 `@Test`, 19 cases) and the support
  file `EstateKeyTestSupport.swift`; Rust `tests/new_estate_posture_tests.rs` (17);
  `FreshConfigurationStartTests.swift` now pins the Keychain item a fresh start
  creates; the four Rust inline tests of the refused-create reason move from
  `src/resident_host.rs` to `src/new_estate_posture.rs`.
- §6: the `<uuid>.sqlite` row states the storage id and the posture; the `db.key`
  and backup rows state the posture rules, the shared key step and the create path;
  new Swift Keychain item row; the R-79 restore line prints each time the key step
  recreates the file, at most once per start and again at an encrypted create.
- Concordance: Resident host, Host config and Admin engine rows; new New-estate
  posture row; the Rust-only note now names file custody, and a note states the
  port-specific custody of the one rule.
- Known gaps: BUG-9 moves to Closed gaps; BUG-16 states the posture at rest.
- Anchors that moved in `EstateAdmin.swift`, `ResidentHost.swift`,
  `HTTPReadAPI.swift` (from `:629`, +5), `estate_admin.rs`, `resident_host.rs` and
  `lib.rs` are refreshed in §1 to §6 and the known gaps; the Rust `estate_admin.rs`
  anchors now name each definition line.

No migration: existing estate files are left as they are (S-172 part 2). Paired with
MOOT_MGR_SPEC.md 7.0.0. This entry makes no test-run claim.

### 2.6.2 -- 2026-10-19

PATCH: the moot-mgr connection gate is one phase in both ports (R-120). The accept
thread's non-blocking `tryEnqueue` / `try_enqueue` is the whole admission check; the
blocking second phase, Swift `MootMgrConnGate.waitForSlot` and Rust
`LoopbackConnGate::wait_for_slot`, is removed, and the gate-operations row no longer
lists it. No route, status, header or env contract changes. Paired with
MOOT_MGR_SPEC.md 2.6.2.

- `HTTPReadAPI.swift`: anchors re-pointed to the file as it now stands.
  `MootMgrMaxLoopbackConnections` `:88`, the env clamp `:81-94`, `MootMgrMaxBodyBytes`
  `:102`, `MootMgrConnGate` `:113`, `tryEnqueue` `:131`, `release` `:141`,
  `currentDepth` `:148`, `HTTPReadAPI` `:159`, the `admin` property `:172`, `init`
  `:231` (`:231-253`), `start()` `:260`, `stop()` `:309`, `boundPort()` `:320`, the body
  read `:336-347`, the request gate Host `:364-368`, Origin `:369-373`, body
  `:374-378`, the SSE branch `:384`, `route` `:407` (route table `:407-486`,
  `/api/review` `:456`, `/api/perf-health` `:461`, the `notFound` returns `:481`,
  `:484`), `handleControl` `:507`, `applyControl` `:539`, the retention verb
  `:547-555`, the admin-plane refusal `:573`, `adminErrorDetail` `:605`,
  `sendShedResponse` `:635`, `isAuthorized` `:658` (BUG-15 `:658-661`),
  `constantTimeEqual` `:666`, `isOriginAllowed` `:683`, `isLoopbackHost` `:736`,
  `streamEvents` `:760`, and `queryValue` `:802`.
- `http_read_api.rs`: `MAX_LOOPBACK_CONNECTIONS` `:112`, `LoopbackConnGate` `:122`,
  `new_for_test` `:141`, `try_enqueue` `:156`, `release` `:167`, `current_depth` `:175`,
  `send_shed_response` `:187`, `ControlResponse` `:218`, `of_control` `:227`,
  `of_admin` `:232`, `is_body_truncated` `:275`, `HttpReadApi` `:282`,
  `HttpReadApi::new` `:307` (its admin parameter `:309`), the env clamp `:317-321`,
  `new_with_cap` `:339`, `start(self)` `:362`, `stop` `:441`, `bound_port` `:453`,
  `serve`'s `request_gate` call `:479` and `drain_unread` call `:485`, `route` `:490`
  (route table `:490-562`, `/api/events` arm `:533-535`), `handle_control` `:601`,
  `apply_control` `:631`, the retention rejection `:661-665`, `is_authorized` `:717`
  (BUG-15 `:717-727`), `constant_time_eq` `:743`, `is_origin_allowed` `:761`,
  `is_loopback_host` `:809`, `query_value` `:824`, the `read_request` body read `:954`,
  `request_gate` `:981-1004`, `drain_unread` `:1035`, and `not_found` `:1062-1064`.
  `MAX_BODY_BYTES` stays `:66`.
- Historical changelog entries keep the anchors they were written against.

### 2.6.1 -- 2026-10-19

PATCH: comment-only edits to the Rust and Swift ports (comment-review-1019), plus three
Swift test display names that drop tracking IDs. No code, test logic or contract change.
Swift files keep their line counts; the Rust line anchors that moved are refreshed here.
Paired with MOOT_MGR_SPEC.md 2.6.1.

- `http_read_api.rs`: the anchors from the gate docs down move up one line.
  `HttpReadApi` is `:303`, `ControlResponse` `:239`, `HttpReadApi::new` `:328` (its
  admin parameter `:330`), `new_with_cap` `:360`, `start(self)` `:383`, `stop` `:462`,
  `serve`'s `request_gate` call `:500`, `wait_for_slot` `:176`, `release` `:187`,
  `current_depth` `:196`, `send_shed_response` `:208`, `is_body_truncated` `:296`, the
  `read_request` body read `:975`, `drain_unread` `:1056` (called from `serve` at
  `:506`), the env clamp `:338-342`, the route table `:511-583`, the `/api/events` arm
  `:554-556`, `handle_control` `:622`, `apply_control` `:652`, `of_control` `:248`,
  `of_admin` `:253`, the retention verb `:666-687`, `is_authorized` `:738` (BUG-15
  `:738-748`), `query_value` `:845`, `request_gate` `:1002-1025`, and `not_found`
  `:1083-1085`. `is_origin_allowed` is `:782` and `is_loopback_host` `:830`.
- `resident_host.rs`: `start()` is `:336` and the BUG-9 backup, load and create block
  is `:358-422`. `stop()` is `:514-532` (BUG-5), `bound_http_port` `:536`,
  `manager_handle` `:544`, `admin_handle` `:551`, `default_port_file_path` `:571`,
  `daemon_port_file_path` `:578`, `run_retention_tick` `:559`, and
  `retention_cadence_secs` `:564`. These move down nine lines.
- `main.rs`: `main()` is `:31`, `run_one_shot` `:62`, `run_serve` `:85`, and the
  retention loop `:104-107`.
- `manager.rs`: the daemon GETs are `:1539` (`/api/lattice`) and `:1579`
  (`/api/admin/estates`). The payload functions from `events_payload` `:595` to
  `epoch_to_iso8601` `:1708` move down one line. `retention_prefs_path` is `:1207` and
  its inline test `:2012`.
- The estate admin, `api_payloads.rs`, CLI and control-channel anchors are unchanged.

### 2.6.0 -- 2026-10-19

MINOR: the Rust resident host's start gains one stderr line, printed by
`ResidentHost::start` only, once per start, when the install key load recreates an
absent `<estates-dir>/db.key` from its backup record (R-79). The
text is:

    moot-mgr: restored the estate key file <estates-dir>/db.key from its existing backup in Directory("/…/.mootx01-key-backup")

The backup prints in its Debug form. The line is not printed for a usable key file,
for a key created fresh, or for an unusable key file, which still fails the start.
Library code prints nothing. Swift has no such path: it loads no install key. Paired
with MOOT_MGR_SPEC.md 2.6.0. The code change is in `src/resident_host.rs`, the `Ok`
arm of `start`.

- Files table: the `<estates-dir>/db.key` row states the restore line.
- §3: the Rust anchors for `stop`, `bound_http_port`, `manager_handle`,
  `admin_handle`, `run_retention_tick`, `retention_cadence_secs`,
  `default_port_file_path` and `daemon_port_file_path` move down 8 lines. The insert
  is 2 comment lines and a 6-line `if`, both after `:363`, so `start` (`:327`) and
  the constructors and fields above it do not move.
- §5: `tests/install_key_tests.rs` 13 to 14, with
  `serve_restoring_an_absent_key_file_says_so_once`, which runs the real `serve`
  binary and counts the restore line.
- §6 CLI: the `moot-mgr serve` row states the stderr line (Rust only).
- Known gaps: BUG-5 cites `resident_host.rs:505-523` (the `stop()` body). BUG-9 cites
  `:349-413` (the backup, load and create block in `start`). The earlier `:349-397`
  stopped before the block's end (`:405` before this change, `:413` now).
- Anchors: the intro names version 2.6.0. Historical changelog entries keep the
  anchors they were written with.

### 2.5.0 -- 2026-10-18

MINOR: the port-file rule is stated as the code has it. `stop()` removes `mgr.port`
only when this host's `start()` wrote the file, and a failed write means `stop()` does
not remove the file. The write differs by port: Swift writes atomically, so a failed
write leaves the old file intact; Rust writes in place, so a write that fails after the
open can leave the file truncated. Removal does not check the contents, so a file another instance wrote over
the path after our write is removed too; that residual is stated. Paired with
MOOT_MGR_SPEC.md 2.5.0. Implemented in Swift and Rust.

- Files table: the `<config-dir>/mgr.port` row states the conditional removal and its
  residual.
- Known gaps: BUG-5 states the conditional removal and keeps its gap (no SIGTERM or
  SIGINT handler, and no `stop()` in production). BUG-2 drops the Windows-only
  qualifier: the Rust fallback is read on every OS. BUG-7 is partly resolved: Swift's
  usage text no longer says "(Phase 1)" and lists `MOOT_MGR_ESTATES_DIR`; the rest of
  its drift stays open. BUG-14 cites the Swift body at `HTTPWire.swift:234-236` and the
  Rust `not_found` at `:1084-1086`.
- Removed: the "Code-comment drift" subsection. Its one item, the "(Phase 1)" text, is
  gone from `ManagerCLI.swift`.
- Anchors: the intro names version 2.5.0. The §1-§6 anchor tables, the Known gaps
  cites (BUG-1 to BUG-16) and the concordance follow the file as it now stands;
  historical changelog entries keep the anchors they were written with. BUG-9 and
  BUG-16 cite files outside the moot-mgr zone by package or app path.

### 2.4.0 -- 2026-10-18

MINOR: the HTTP request gate is documented for every method (Host, then Origin, then the
body), with the 413 status and the 64 KiB body cap. The gate's anchors, the body-truncation
method and the body-cap constants are added, and the admin-plane paragraph, the route
tables, the concordance and the known-gap anchors follow the file as it now stands. Paired
with MOOT_MGR_SPEC.md 2.4.0. Implemented in Rust and Swift.

- Added rows: `request_gate` and `drain_unread`, `HttpRequest::is_body_truncated`,
  `MAX_BODY_BYTES`, `MootMgrMaxBodyBytes`, and the Swift gate inline in `serve`.
- Changed: the status table gains `413`; `421` and `403` apply to every method.
- Known gaps BUG-1, BUG-6, BUG-11, BUG-14 and BUG-15 keep their text; only their locations
  move.
- Test tables: `HTTPRequestGateTests.swift` (21) and `tests/http_gate_tests.rs` (18) are
  added; the Rust inline `#[cfg(test)]` block in `src/http_read_api.rs` goes from 5 to 7.

### 2.3.0 -- 2026-10-18

MINOR: the Rust resident host's refusal to create an install key over a directory that
holds an encrypted estate (R-78) is specified and covered through `start`. The start
fails with the create's own text, which names the key path, the backup record and the
estate file; nothing is written. The create refuses on a ciphertext `*.sqlite` (the case
moot-mgr meets) or on an `estate.json` recording an encrypted estate. Authority: ruling R-78, under R-36 (the start's create) and
K-4. Paired with MOOT_MGR_SPEC.md 2.3.0. The Swift port changes nothing: it loads no
install key, and its admin estates stay plaintext at rest.

- Files table: `<estates-dir>/db.key` names the R-78 refusal and both of its triggers
  (a ciphertext `*.sqlite`, the case moot-mgr meets, or an `estate.json` recording an
  encrypted estate). Over an encrypted estate with no key file the create refuses before
  it writes anything, and the start reports the create's text. A create refused over a
  backup record writes nothing, except when the record appears after the create's own
  check, where the key file is already written.
- §5: `tests/install_key_tests.rs` 11 to 13 (two start-level R-78 tests: an
  `estate.json` manifest, and a real encrypted `<uuid>.sqlite` from the host's own
  lifecycle);
  `src/resident_host.rs` `#[cfg(test)]` 3 to 4 (the pass-through unit test); a
  `platform_log.rs` row (4 tests, compiled into the moot-mgr binary through `src/main.rs`).
- Anchors: the `ResidentHost` and handle anchors moved with the start-error comment
  rewrite. `ResidentHost` is `:225`. The §4 resident-host operations: `new` `:277`,
  `new_with_http_cap` `:295`, `start` `:316`, `stop` `:479`, `bound_http_port` `:495`,
  `manager_handle` `:503`, `admin_handle` `:510`, `run_retention_tick` `:518`,
  `retention_cadence_secs` `:523`, `default_port_file_path` `:530`,
  `daemon_port_file_path` `:537`, `lock_memory_from_swap` (unix) `:239`. BUG-2's
  `control.token` fallback is `:267-271`; BUG-5's port-file removal is `:486-487`;
  BUG-9's load-and-create block is `:320-394`; §4 `Storage` is `:60` and the `From`
  impl `:63-69`. The line-anchor note names version 2.3.0.

### 2.2.0 -- 2026-10-17

MINOR: the Rust resident host creates the install key when its load finds none,
and key custody comes through PersistenceKit. Authority: R-36 and R-37
(R-34 binds the second). R-36 changes, for the `<config>/moot-mgr/estates`
directory only, the missing-key rule that 2.1.0 took from R-12 (K-4). Paired with
MOOT_MGR_SPEC.md 2.2.0. The Swift port changes nothing: it loads no install key,
and its admin estates stay plaintext at rest.

- Open gap BUG-16: the mootx01 `db delete` anchors follow that code's move
  (`DbCommand.swift:544`, `:614`, `:628`; `commands/db.rs:974`, `:1053`).

- Files table: `<estates-dir>/db.key` is load, then create when the load finds
  none (R-36). The create uses PersistenceKit's `create_install_key`, which makes
  the estates directory, the `0700` backup folder, the key file and the backup
  record. A create refused over an unusable leftover backup record fails `start` with the load's fix-it text instead, and writes nothing; any other refusal from the create fails `start` with its own text.
- Dependency: moot-mgr (Rust) drops its direct dependency on `estate-encryption`.
  Key custody comes through PersistenceKit's re-exports (R-37), and
  `ResidentHostConfig.install_key_backup` is typed `persistence_kit::InstallKeyBackup`.
- Resident host row, Rust-only concordance note, and BUG-9: the Rust start loads
  the key, then creates it when none exists. The Swift start makes no key call.
- Anchors and §5: every `resident_host.rs` anchor in §2, §3, the concordance and
  BUG-2, BUG-5, BUG-9 and BUG-16 follows the file as it now stands; BUG-9 cites the
  backup, load and create block in `start`. §5 adds `FreshConfigurationStartTests.swift`,
  `tests/install_key_tests.rs` and the `src/resident_host.rs` `#[cfg(test)]` block,
  and the existing counts in both tables match their files.

### 2.1.2 -- 2026-10-16

PATCH: version alignment under ruling R-2. MOOT_MGR_SPEC.md and
MOOT_MGR_INTERFACE.md carry one version, 2.1.2, the version after the higher
of the pair (INTERFACE 2.1.1). No behaviour change.

### 2.1.1 -- 2026-10-16

PATCH: comment-trim. No behaviour change. The code-comment drift entries
above were fixed in the code comments: the prefs sidecar name
(`MootManager.swift`, `manager.rs`), the port-hunting and `mgr.port` citations
(`ResidentHost.swift`, `resident_host.rs`, `spec §3` to `spec §12`), the daemon
resolution order (`daemon_client.rs`), the crate scope (`lib.rs`), the static
allow-list (`HTTPReadAPI.swift`) and the `contentCounts` note
(`APIPayloads.swift`). Entries that no longer held when checked were dropped
(the `daemon_client.rs:18` pointer, the SSE slot comment, the `MootMgrMain.swift`
"prototype" wording, the `mgr_port_file_path` mirror note). Port-hunt test
comments cite `spec §12`; the Swift asset generator's source list names
`three.min.js` and `OrbitControls.js`; mission-plan tags left the source,
dashboard-asset, `Package.swift` and `Cargo.toml` comments. File:line anchors
for lines moved by these edits were re-pointed; five anchors that were stale
before this change now land on their symbols. The second review pass re-pointed
the table anchors for `APIJSON.encode`, the HTTP read API surface rows (start,
stop, port, route, control gate, verb dispatcher, verb wrappers, token, origin,
host and shed checks), the gate-helper concordance row, and the BUG-1 and BUG-14
route and return lines.

### 2.1.0 -- 2026-10-15

MINOR: additive Rust surface plus a start-up behaviour change. Authority:
ruling R-12 (K-4). Paired with MOOT_MGR_SPEC.md 2.1.0.

- §1/§5: `ResidentHostConfig.install_key_backup` (Rust), the install key
  backup location; `None` is `InstallKeyBackup::platform_default()`, and the
  memberwise `new` names `<estates_directory>.key-backup`.
- Files table: `<estates-dir>/db.key` is load only (was create if absent); the
  host loads it with `estate_encryption::load_install_key` and never creates
  it. New row: the backup record (`$HOME/.mootx01-key-backup`, registry on
  Windows), one record per key directory, written on a good load.
- Concordance, BUG-2, BUG-5, BUG-9, BUG-16 and code-comment drift: Rust
  `resident_host.rs` anchors re-pointed after the file grew; BUG-9 now states
  the host loads the key.
- New test entry points: `rust/tests/install_key_tests.rs` with
  `rust/tests/common/mod.rs`. New dependency: moot-mgr (Rust) on
  `estate-encryption`.

### 2.0.0 -- 2026-10-14

MAJOR: a documented surface leaves the interface (VERSIONING §3.3). Authority:
ruling R-13. Paired with MOOT_MGR_SPEC.md 2.0.0. moot-mgr does not remove
estates, and no command removes a single admin-plane estate (BUG-16).

- Removed in both ports: `EstateAdmin.destroy` / `EstateAdmin::destroy`, the
  `/api/control/estate/destroy` route and control-channel verb,
  `AdminError.destroyConfirmMismatch` / `AdminError::DestroyConfirmMismatch`,
  and `EstateLifecycleRequest.confirmName` / `confirm_name` (Swift `init` takes
  `estateUUID` only). Swift `EstateAdmin.Provenance.sqliteURL` goes with them.
- §5: Swift `AdminPlaneGatedTests.swift` 9 (destroy guard test out, three gates
  in), `EstateAdminTests.swift` 11 (three destroy tests out); Rust
  `tests/http_control_tests.rs` 18 (four gates in: `apply_control`, UDS, and
  the real HTTP listener with token and Origin),
  `tests/estate_admin_tests.rs` 13 (destroy test out).
- §6: the `estate/destroy` route row leaves; the files table no longer lists a
  delete on destroy, and says admin-plane estates are outside the mootx01
  catalog, so `mootx01 db delete` cannot remove them, and that at
  `<config-dir>/moot-mgr/estates` (the default when `daemon.stats_store` is at
  its default) `mootx01 install` reuse or replace and `uninstall --purge` trash
  them wholesale, elsewhere inside `<config-dir>` only `uninstall --purge`
  reaches them, and outside `<config-dir>` nothing does.
- Known gaps: BUG-4 moves to Closed gaps; BUG-10 and BUG-12 are reworded for a
  lifecycle of provision, quiesce and drain. New BUG-16 (both ports):
  orphaned admin-plane estates. moot-mgr never registers what `provision`
  creates, so there is no targeted removal. At
  `<config>/moot-mgr/estates`, the default when `daemon.stats_store` is at its
  default, they go to the Trash wholesale with `mootx01 install` reuse (also
  what `--yes` answers when the install prompts) or replace and with
  `uninstall --purge`, a data hazard. An estates directory outside
  `<config>/moot-mgr`, set by an explicit `MOOT_MGR_ESTATES_DIR` or by a
  `daemon.stats_store` outside `<config>/moot-mgr`, is reached only by
  `uninstall --purge` when it is inside `<config>`, and outside `<config>`
  nothing shipped removes them. The ruling is open.
- Line anchors into `EstateAdmin.swift`, `estate_admin.rs`, `AdminPayloads.swift`,
  `admin_payloads.rs`, `HTTPReadAPI.swift` (from `:543`) and `http_read_api.rs`
  (from `:639`) are re-derived.

### 1.4.1 -- 2026-10-14

Paired with MOOT_MGR_SPEC.md 1.4.1.

- Environment variables: the `MOOT_MGR_CONTROL_TOKEN` row states one contract
  default, none (the HTTP control plane stays closed), and marks the Rust
  `<store-dir>/control.token` fallback as a port gap (BUG-2) whose ruling stays
  open. BUG-2 in Known gaps is unchanged.
- SPEC §12 Stop no longer specifies a step order; nothing in this document
  stated one, so no row changes. Line anchors are unchanged from 1.4.0.

### 1.4.0 -- 2026-10-14

Initial interface, created at the version of its paired MOOT_MGR_SPEC.md
(1.4.0) and synced to the code in both ports: package layout, public types and
functions with file:line anchors, `ManagerError` and `AdminError`, HTTP error
responses, test entry points, the full wire surface (CLI, HTTP read and control
routes, control-channel line protocol, environment variables, files read and
written), the Swift/Rust concordance, and Known gaps BUG-1 to BUG-15.

Remediation before release, within 1.4.0:

- BUG-12: no outbound signal path to the daemon, so no governor signals; the
  lifecycle verbs reach only the admin plane's own hosted map.
- BUG-13: Rust daemon proxy connects to IP literals only and ignores an
  unparseable `ARIA_MCP_API_BASE`.
- BUG-14: the `404` body per port.
- BUG-15: token length in Characters (Swift) vs bytes (Rust).
- BUG-4 states what the surviving Rust `.sqlite` file holds; BUG-9 is
  established (Swift admin SQLite estates are plaintext) with its evidence.
- §3 adds `ManagerConfig.init(storeURL:retentionWindow:retentionCadence:)`,
  `MootManager.config`, `ControlResponse.of(_:)` / `of_control` / `of_admin`
  and `CompactEdge.edgeTypeOrdinal`, mapped in the concordance.
- §4 states the `404` body per port, the token-length rule per port, and the
  Swift-only `admin plane not available on this host` result.
- Code-comment drift adds `daemon_client.rs:16-18`, `lib.rs:31-35`,
  `HTTPReadAPI.swift:478-484` and `APIPayloads.swift:275-277`.

### 2.7.0 -- 2026-10-19

MINOR: `GET /api/estates` gains optional `dutyState`, passed through from the
daemon unchanged; absent values decode as `nil` / `None`, are omitted on encode,
and display as `—` (unknown). The reflected daemon-row vocabularies include
`PostgreSQL` / `closed` backends and `unmounted` / `closed` mount states.

- `admin.hosted` is a local-first union by ASCII case-insensitive `estateUUID`:
  the whole daemon entry wins a match, including UUID text, in the local row's
  position, then daemon-only entries follow in daemon order. For duplicate daemon
  UUIDs, the first daemon row wins a local match; unmatched rows, duplicates
  included, retain daemon order. An unavailable or undecodable daemon leaves the
  local section unchanged; older entries without
  `dutyState` still decode and take part in the same union.
- New public surface: Swift `EstateAdminPayload.merged(local:daemon:)` and Rust
  `merge_admin_sections`, re-exported from `lib.rs`. Both absent sources yield
  no section; an available empty section stays present.
- Known difference retained: the Swift admin proxy ignores HTTP status; Rust
  `daemon_client::get` rejects non-200. No claim of proxy acceptance parity.
- Current-code anchors in §2–§6, the concordance and Known gaps are refreshed,
  including the Rust admin payload declarations and the dashboard's shifted
  EventSource and perf-health calls. Historical changelog entries are unchanged.

Paired with MOOT_MGR_SPEC.md 2.7.0.

### 2.7.1 -- 2026-10-20

Private-doc nicknames re-cited to published sections or stated inline in
source and dashboard comments; historical authority references retain their
identifiers without a private-document nickname. No normative or behaviour change.
Swift line counts remain unchanged.

Paired with MOOT_MGR_SPEC.md 2.7.1.

### 3.0.0 -- 2026-10-20

MAJOR (K-73, VERSIONING.md §3.3): Swift now refuses daemon answers it used to
accept: non-200 statuses, unfollowed 3xx redirects, and bodies **>= 10 MiB**.
One shared `fetchARIAData(from:)` serves both the admin-estates and lattice
proxies. §3 states the cap accounting side by side: Swift counts body bytes
only, with bounded streaming and early Content-Length refusal; Rust counts
the status line, headers and body. Refusal preserves local admin rows on
`/api/estates` and returns the pending empty shape on `/api/lattice` (K-74).

- `MootManager.init(config:daemonBase:)` adds the defaulted `daemonBase: String? = nil`
  seam. §3 gives one per-manager initialization rule: explicit base, else
  `ARIA_MCP_API_BASE`, else `http://127.0.0.1:4242`; no process-wide environment
  snapshot.
- The real Swift route test in `EstatesRouteUnionTests.swift` covers union,
  non-200, unfollowed 302, declared and streamed over-cap bodies, and lattice
  refusal/success: seven tests in two suites. Rust `daemon_client` inline tests
  add 302 refusal, cap refusal and a one-byte-under-cap control (11 to 14).
- §5 test rows are counted from the current files: Swift estate merge 9, new
  route file 7; Rust estate merge 8, daemon client 14. All other counts are
  verified against their files (K-75).
- Current source anchors, daemon-base and proxy concordance, and BUG-3/8/12/13
  anchors follow the final code. The duty badge's accessible label is stated.
  Historical 2.7.0/2.7.1 entries are unchanged.

Paired with MOOT_MGR_SPEC.md 3.0.0.

### 3.0.1 -- 2026-10-20

PATCH: the version moves with MOOT_MGR_SPEC.md 3.0.1 (R-2), whose §5 states
that the retention pass also deletes rows in the year-9999 clamp-ceiling second
and counts them in the returned total. The `runRetention(now:)` and
`run_retention` doc comments carry the same sentence; the line counts of both
ports are unchanged, so every anchor stands. No public symbol changes.

Paired with MOOT_MGR_SPEC.md 3.0.1.

### 4.0.0 -- 2026-10-20

MAJOR (VERSIONING §3.3, a redefined requirement): the daemon proxy's 10 MiB
response cap counts **body bytes only** in both ports. The Rust port had counted
the status line and headers toward the cap; it now counts the body alone, as
Swift already did. Under Content-Length and close-delimited framings alike, a
body of 10 MiB minus one byte is accepted and a body of 10 MiB or more is refused
in both ports. The Rust status line and headers are bounded separately by a 64 KiB
inclusive head guard (`MAX_PROXY_HEADER_BYTES`, `daemon_client.rs:94`), a per-stack
heap bound that is not part of the cross-port contract; a head that exceeds it or
never terminates is refused. Swift's URLSession header limit is likewise a per-stack
heap guard, not part of the cross-port contract. Swift's `fetchARIAData(from:)` is
internal rather than private, a test-visible seam for the raw-byte boundary tests,
which call it directly and not through the routes. Tests: `EstatesRouteUnionTests.swift`
11 in three suites (7 routed, 4 direct raw-byte); `daemon_client.rs` inline 21. No
public symbol changes. The 3.0.0 and 3.0.1
entries are unchanged.

Paired with MOOT_MGR_SPEC.md 4.0.0.

### 4.0.1 -- 2026-10-21

PATCH (VERSIONING §3.3, a clarification and correction; R-190, K-211): the daemon
proxy's 3-second timeout is one total budget per request in both ports, covering
connect, the status line and headers, and the body together. Swift already bounded
the whole fetch through the URLSession resource timeout. Rust bounded each socket
read separately, so a daemon that trickled one header line or one body byte at a
time could hold a request well past 3 seconds; Rust now holds one deadline per
request and re-arms every socket call with the time remaining. The Daemon refusal
paragraph, the Daemon GET, proxy response cap and daemon proxy concordance rows, and
the BUG-12 and BUG-13 anchors state the budget and the moved Rust lines. Tests:
`EstatesRouteUnionTests.swift` 13 in four suites (two direct total-deadline vectors
in `ARIAProxyDeadlineTests`); `daemon_client.rs` inline 24 (the two shared
total-deadline vectors and a Rust-only fragmented-header vector). No public symbol,
wire format, cap or status rule changes. The 4.0.0 entry is unchanged. Line anchors
are to the code at 4.0.1 of this document.

Paired with MOOT_MGR_SPEC.md 4.0.1.

### 5.0.0 -- 2026-10-22

MAJOR (VERSIONING §3.3, a redefined requirement; R-219, K-274). The Rust admin plane
takes an identity folder: `EstateAdmin::new(estates_directory, identity_folder)` and
`EstateAdmin::with_cache_config(estates_directory, identity_folder, cache_config)`
replace the one-argument shapes, which are removed. The engine builds its
GeniusLocusKit coordinator with `EstateCoordinator::new().with_identity_folder(identity_folder)`.
A durable (SQLite) provision is a federating open that writes the estate identity key
to `<identity folder>/<uuid>.key`. A coordinator with no folder fails that open with
`IdentityFolderRequired`, which the admin plane returns as `EngineFailure`. The
production host names the folder `<config-dir>/identity`; the memberwise host names
`<estates-dir>.identity`. The `ResidentHostConfig` row gains `identity_folder`, the
Construct row shows the new signatures, the files-written table gains the
`<config-dir>/identity/<uuid>.key` row, and the BUG-16 row states that install reuse
and replace leave identity keys orphaned under `<config-dir>/identity`, while
`uninstall --purge` removes them. Swift is unchanged: it has no identity folder, and
its key custody is the Keychain. No Swift symbol changes. Line anchors are to the code
at 5.0.0.

Paired with MOOT_MGR_SPEC.md 5.0.0.

### 5.0.1 -- 2026-10-23

PATCH (VERSIONING §3.3, test-count drift only; no normative change). The stale-read
test pins the one-handle SQLite storage: a cached read sees a
write made through another path. Rust: `sqlite_cached_read_sees_write_from_other_path`
in the `src/estate_admin.rs` `#[cfg(test)]` module; Swift twin:
`sqliteCachedReadSeesWriteFromOtherPath` in `EstateAdminCacheTests.swift`. The test-count
table is brought to the files: `EstateAdminCacheTests.swift` 4 to 5, and the
`src/estate_admin.rs` inline row is added at 3 (its two storage-sharing tests were
never listed since they were added). The table has no totals to correct. No public symbol,
wire format, cap or status rule changes. The new tests sit inside existing test modules
after every code line this document cites, so the line anchors are unchanged.

Paired with MOOT_MGR_SPEC.md 5.0.1.

### 5.0.2 -- 2026-10-23

PATCH (VERSIONING §3.3): a correction and internal test seams; no normative change
(K-407). The 5.0.1 entry above says the stale-read test pins the one-handle SQLite
storage. For the Swift port that was wrong: `sqliteCachedReadSeesWriteFromOtherPath`
built its own storage, so it did not pin the wiring between the admin plane and the
estate it hosts. The Swift test now provisions a cache-on SQLite estate through
`EstateAdmin`, writes through the hosted kit (capture and `setSSCFacts`) and reads
through the retained storage from `backingStorage(for:)`. The read is a cache hit after
an out-of-band SQL update. The test fails if the admin plane holds a different
`SQLiteStorage` from the one its kit uses. The two seams are internal, added to
`EstateAdmin.swift` beside `backingStorageIsCaching(for:)`: `backingStorage(for:)` (`EstateAdmin.swift:589`)
and `hostedEstate(for:)` (`EstateAdmin.swift:595`). Rust has no `backing_storage` seam; its twins
`coordinator` (`estate_admin.rs:545`) and `handle_for` (`estate_admin.rs:558`) already exist. The Rust port is unchanged.

At 5.0.2 the seams moved `makeStorage` down by 13 lines, from lines 326–351 to
339–364 (BUG-9), and its SQLite `url` from line 341 to 354 (BUG-16). No other
EstateAdmin.swift anchor then was at or below line 315. Current locations are
`makeStorage` (`EstateAdmin.swift:638-668`) and the SQLite `url` (`:655`). No public
symbol, wire format, cap or status rule changes, and the test counts are unchanged.
The 5.0.1 entry is not rewritten.

Paired with MOOT_MGR_SPEC.md 5.0.2.

### 5.0.3 -- 2026-10-23

PATCH (VERSIONING §3.3): a test-only accessor and a correction; no normative change
(K-407). The 5.0.2 entry says Rust has no `backing_storage` seam. That is wrong now:
`EstateAdmin` has a `#[cfg(test)]` `pub(crate) fn backing_storage(&self, uuid: &str) ->
Option<Arc<dyn Storage>>` at `estate_admin.rs:721`, the Rust twin of Swift
`backingStorage(for:)`. It returns the `Storage` the admin plane retains for a provisioned
estate, and `None` for an unknown UUID. It sits after `make_storage` and is compiled only
under test, so the release build gains no symbol.

The Rust stale-read test, `sqlite_cached_read_sees_write_from_other_path`
(`estate_admin.rs:924-1092`), no longer builds its own storage. Its 5.0.1 form built a
storage with `make_storage`, which never reached the handle `provision` retains, so it did
not pin the admin plane's wiring. It now provisions a cache-on SQLite estate through
`EstateAdmin::provision`, writes through the coordinator's storage
(`inventory_snapshot_storage`, the drawer store's `Arc` that the coordinator holds), reads
through `backing_storage`, and asserts `Arc::ptr_eq` between the two. It then opens a second,
uncached `SqliteStorage` over the same path, updates a row through it out of band, and
confirms with a bounded retry (ten attempts) that the cached read still returns the old
value, which proves a cache hit. A coordinator write is then read back as "after". The test
fails when the admin plane's retained storage is not the one its kit uses.

The Rust test writes a `source_catalog` row where the Swift test writes a drawer. Rust
drawer ids are lowercase text, and only an `Eq(_, Uuid)` predicate enters the hot cache
tier, so a Rust drawer write would not exercise the cache. Both ports pin the same
property (a cached read sees a write made through another path), on different rows.

Anchors: every `estate_admin.rs` anchor in this document is at or before `:562` and did not
move; the new accessor is at `:566`, after the last of them. The `src/estate_admin.rs`
`#[cfg(test)]` row stays at 3, since the change alters the body of an existing test and adds
no test. No public symbol, wire format, cap or status rule changes.

Paired with MOOT_MGR_SPEC.md 5.0.3.

### 5.1.0 -- 2026-10-24

MINOR: the control-channel line protocol records a total 2 s Unix request-read
deadline from the start of the read. Short delayed writes within the deadline
are answered; stalls close without a reply or partial dispatch, and the next
client is served. The 64 KiB rule is unchanged. Swift reads off the actor on a
GCD worker; Rust serves a blocking accepted stream inline while retaining its
nonblocking listener and 20 ms accept poll.

- BUG-17 records that Rust Windows named-pipe reads remain blocking and
  unbounded because the transport does not support receive timeouts; the
  concordance marks the gap.
- Control-channel type, constructor, start/stop, Windows pipe-name and BUG-12
  source anchors are refreshed to the current Swift and Rust files.
- §5 counts `ControlChannelTests.swift` at 10 `@Test`s and
  `tests/http_control_tests.rs` at 20 `#[test]`s, including the paired Unix
  delayed-write and stalled-client vectors.

Paired with MOOT_MGR_SPEC.md 5.1.0.

### 5.1.1 -- 2026-10-24

PATCH: K-563 fixed. The Rust Windows control channel bounds the request-line
read at the same 2 s total deadline as Unix (SPEC §15). Expiry writes no
response and dispatches no verb, and the channel serves the next client. On
Windows the connection is not closed at expiry; the expired read keeps the pipe
until the client disconnects, finishes its line, overruns the 64 KiB cap, or the
read errors, then drops it without a reply. BUG-17 is removed from the open gaps,
and the concordance row reads Both ports. §5 lists the Rust control-channel
unit tests (9) and `tests/windows_control_tests.rs` (1, Windows only).

Paired with MOOT_MGR_SPEC.md 5.1.1.

### 5.1.2 -- 2026-10-24

PATCH, documentation sync; no normative change.

- §2/§3 and the host-config concordance now describe the existing Swift
  `ResidentHostConfig.daemonBase: String?` (`ResidentHost.swift:61`), its trailing
  init parameter defaulting to `nil` (`:72`), and its forwarding to
  `MootManager(config:daemonBase:)` (`:178`). The manager uses an injected base
  first, otherwise the environment at init, then the loopback default; `nil`
  preserves this rule (SPEC §13; INTERFACE §3 rule). Rust has no matching field and resolves the
  environment on each proxy call; this difference is
  recorded under the existing BUG-3. The `serial::DaemonBase` test guard is named.
- Shifted `ResidentHost.swift` and `manager.rs` citations outside the changelog are
  refreshed; earlier changelog entries other than 2.2.0 keep the anchors of their
  own version.
  BUG-16 and the 2.2.0 entry re-point the mootx01 `db delete` anchors:
  `DbCommand.swift:544` (catalog lookup), `:614` (entry removal), `:628`
  (empty-directory removal); `commands/db.rs:974` (catalog lookup), `:1053`
  (removal call), with the directory derived at `:1028` and helper at `:484-519`.

Paired with MOOT_MGR_SPEC.md 5.1.2.

### 5.1.3 -- 2026-10-24

PATCH: document internal `fetchARIAData(from:cap:)`, its 10 MiB default, the
internal `MAX_PROXY_RESPONSE_BYTES`, and the internal, `Equatable`
`ARIAProxyError`. §5's four raw-byte boundary vectors use a 64 KiB seam cap,
assert the production default, and require exactly `responseTooLarge` at the
cap, so a timeout fails the refusal tests. The 3 s total budget and production
callers are unchanged; no public API or documented production value changes.

Paired with MOOT_MGR_SPEC.md 5.1.3.

### 5.1.4 -- 2026-10-24

PATCH: the Rust port gains the twin of the Swift body-cap seam (K-564).
`get(host, port, path)` is unchanged for callers and equals
`get_capped(host, port, path, MAX_PROXY_RESPONSE_BYTES).ok()`; `get_capped` is
`pub(crate)`, returns `ProxyGetError` with distinct `ResponseTooLarge`, `Timeout`
and failure variants, and is the seam the boundary tests use. Those tests run at a
64 KiB cap and assert `ResponseTooLarge` at the cap and exact bytes at cap-1, so a
timeout cannot pass them; a new test asserts the 10 MiB constant and the 3 s
`TIMEOUT`. The 3 s total budget and production callers are unchanged; no public
API, wire format or production value changes. Current-state `daemon_client.rs` line
anchors were refreshed to the post-K-564 layout (`get` at `:172`, `get_capped` at
`:183`, `SocketAddr` parse at `:191`); no normative change.

Paired with MOOT_MGR_SPEC.md 5.1.4.

### 5.1.5 -- 2026-10-24

PATCH: K-565 fixed. A control-channel request line that is not valid UTF-8 is
dropped in both ports, on Unix and on Windows: no response is written, no verb
is dispatched, and the channel serves the next client. The line-protocol block
and the concordance row state the rule for both ports (SPEC §15). Rust decoded
such a line lossily before this change; the strict decode is in
`read_capped_line`. §5 counts `ControlChannelTests.swift` at 12 `@Test`s (the
`ControlChannelUTF8Tests` suite adds two), `tests/http_control_tests.rs` at 22
`#[test]`s (two added), and `src/control_channel.rs` `#[cfg(test)]` at 11, up from
9: two unit tests are added (`deadline_drops_a_non_utf8_line`,
`deadline_drops_non_utf8_bytes_at_eof`), and one existing unit test is renamed
`deadline_stops_at_first_newline` and no longer asserts lossy decoding. The control-channel anchors
are refreshed: Rust `start()` `:97`, `stop()` `:148`, `windows_pipe_name` `:214`.

Paired with MOOT_MGR_SPEC.md 5.1.5.

### 5.2.0 -- 2026-10-24

MINOR (R-14, K-596; VERSIONING §1.2): both ports now expose the optional
per-host daemon-base field. Rust adds public
`ResidentHostConfig::daemon_base: Option<String>` (`resident_host.rs:87`),
defaulted to `None` by `new` and `from_environment`, and forwards it through
`ResidentHost::new` (`:299-302`) to public
`MootManager::with_daemon_base(config, daemon_base: Option<String>)`
(`manager.rs:141-153`). `MootManager::new` delegates with `None`. The public
`proxy_lattice_snapshot(daemon_base: Option<&str>)` (`:1556-1596`) and
`proxy_admin_estates(daemon_base: Option<&str>)` (`:1609-1615`) signatures now
take that base; their manager callers and direct test callers are migrated.

**Correction to 5.1.2:** the public Swift
`ResidentHostConfig.daemonBase: String?` field and its trailing defaulted init
parameter were **added in the 5.1.2 push** (K-540), not pre-existing as that
entry implied. That addition required MINOR, not PATCH. The Rust twin is added
now under R-14, addressing K-596; the pair is booked at 5.2.0.

- §2/§3 and concordance list both fields, the Rust constructor and changed
  proxy signatures. An explicit base has no fallback. BUG-3 now covers only
  absent-base environment timing and `daemon.port`; existing BUG-13 distinguishes
  an unparseable explicit Rust base (degraded, no fallback) from an unparseable
  environment base (fallback), and states Swift's verbatim explicit-base use.
- §5 lists the Rust field-injection twin, V1/V2/V3/V5/V6 route twins, the
  no-fallback vector, and current per-file counts. `serial::DaemonBase` remains
  only for the `None` / environment-rule test and the no-fallback test. Other
  proxy tests inject a closed loopback base or the shared recording stub.
- Swift's `closedLoopbackDaemonBase()` moves from `HTTPReadAPITests.swift`
  to the shared `LoopbackHTTPTestClient.swift:38-60` helper (F6); Swift Sources
  are unchanged. Current-state Rust host/manager anchors, including BUG-12's
  GET calls, are re-pointed to the current source; historical changelog entries
  keep the anchors and wording they were written with.
- Booked over 5.1.4 and 5.1.5, whose rows and anchors it keeps. §5 counts
  `tests/http_control_tests.rs` at 24 `#[test]`s: the file held 21 before either
  change, not the 20 the earlier count gave, plus 5.1.5's two and this version's
  one. `tests/estate_admin_tests.rs` is corrected to the 14 `#[test]`s it holds.
- BUG-16 re-points the mootx01 `db delete` anchors to the current
  `DbCommand.swift`: `:478` (`catalog.record(named:)` in `refuseUndeletable`,
  called from `performDelete` at `:566`), `:625`
  (`removeEstateEntries(record.directory, removeEntry:)`) and `:639`
  (`removeEmptyEstateDirectory(record.directory)`).

Paired with MOOT_MGR_SPEC.md 5.2.0.

### 6.0.0 -- 2026-10-25

MAJOR (K-635, VERSIONING §1.1). This rebooks the 5.2.0 change. It was booked MINOR
because it was read as adding an optional field and an optional constructor, and
that reading was wrong. The Rust `proxy_lattice_snapshot(daemon_base: Option<&str>)`
(`manager.rs:1556`) and `proxy_admin_estates(daemon_base: Option<&str>)`
(`manager.rs:1609`) changed signature, and `ResidentHostConfig` (`resident_host.rs:56`,
no `#[non_exhaustive]`) gained the public `daemon_base` field (`:87`), so code written
against 5.1.5 no longer compiles. Consumer action: pass `None` (the environment and
default rule) or `Some(base)` to both proxies, and add `daemon_base` to any
`ResidentHostConfig` struct literal, or build the config through `new` or
`from_environment`. No zero-argument bridge is kept. No in-repo crate outside
moot-mgr calls either proxy. No behaviour change in 6.0.0.

K-636 (R-14, tests pair across ports by name). The field test pair shares one name:
Swift `proxiedRoutesReachDaemonBaseField` (`EstatesRouteUnionTests.swift:563-602`) and
Rust `proxied_routes_reach_daemon_base_field` (`tests/http_control_tests.rs:216-220`).
The Rust environment-rule test is renamed `proxied_routes_reach_environment_daemon_base`
(`:205-210`). It is Rust-only, with no Swift twin, for BUG-3: Swift resolves
`ARIA_MCP_API_BASE` once at manager init, Rust resolves per call, and the Swift suite
does not mutate process environment. The Rust helper `assert_proxied_routes_reach`
(`:165-193`) now asserts the parsed status code equals 200 exactly; it previously
checked that the raw status line contained "200". Test counts are unchanged.

Paired with MOOT_MGR_SPEC.md 6.0.0.

### 6.0.1 -- 2026-10-25

PATCH (K-618). Section 5 inventories the shared `UDSControlTestClient.swift`
support file and the thirteenth `ControlChannelTests.swift` test: a silent
listener proves the client's receive deadline. The helper moves blocking I/O
off Swift's cooperative pool, bounds sends and receives by a total deadline,
and caps replies at 64 KiB. No production API or wire-contract change.

### 6.0.2 -- 2026-10-25

6.0.2: PATCH (S-103/S-107): moot-mgr's own estateUUID wire string and hosted/provenance key are uppercase hyphenated in both ports; the Rust formatter moves from lowercase. Daemon row UUID text belongs to the daemon and passes through the union unchanged; a lowercase local UUID is not a lookup alias. Twin tests provisionWireEstateUUIDIsUppercaseHyphenated and provision_wire_estate_uuid_is_uppercase_hyphenated pin the production payload and exact hosted key.

No migration is required: the hosted map is in-memory. Merge behaviour is unchanged.
Paired with MOOT_MGR_SPEC.md 6.0.2.

### 6.0.3 -- 2026-10-25

6.0.3: PATCH (S-83; K-617, K-619, K-620, K-621). The control-channel line protocol states one strict UTF-8 rule in both ports: Swift decodes with `String(validating:as: UTF8.self)` and Rust with `String::from_utf8`, and a leading byte-order mark is kept as content and refused as an unknown verb. The §2 start/stop row records Swift `stop()`'s listener shutdown and accept-thread wait (`stop()` `:110`, `wakeAccept` `:145`), with Rust's join unchanged (`stop()` `:148`). The HTTP table adds the request-head decode row (Rust `read_request` `:918`; LoopbackHTTP `HTTPWire.swift:149`, outside this zone), and the concordance states the HTTP head rule: the entire head must be valid UTF-8, and a head that is not gets no response (SPEC §13). Test inventory: `ControlChannelTests.swift` 19, the new `ControlChannelParityTests.swift` 1, `tests/http_control_tests.rs` 26, `tests/http_gate_tests.rs` 20, `src/control_channel.rs` 14. K-617 is accepted on review with no production seam. Source anchors that moved are repointed: `request_gate` `:984-1007`, `drain_unread` `:1038`, `read_request` body bound `:957`, `not_found` `:1065-1067`, Swift `readLine` `:199-228` and `readLineOffPool` `:187-194`.

### 6.0.4 -- 2026-10-25

PATCH, lifecycle clarification, source anchors and test inventory. §2, the line
protocol and concordance now describe Swift's nonblocking 20 ms listener poll,
blocking accepted streams, shutdown-before-close, per-start actual thread wait
off the cooperative pool and listener descriptor lifetime, without a self-connect
or pathname dependency. Rust's join includes an in-progress request's read,
dispatch and response write; only the read has a 2 s deadline, not the whole
request or stop. Current anchors: Swift `start` `:85-126`, `stop` `:129-160`,
`readLineOffPool` `:187-194` and `readLine` `:199-228` (strict decodes `:205,224`);
Rust `stop` `:150-156`, `windows_pipe_name` `:218`, `serve` `:227-264`, `read_line` `:268-278`,
`read_line_with_deadline` `:284-309` and `read_capped_line` `:313-344`
(strict decodes `:321,339`). §5 counts Swift `ControlChannelTests.swift` at 20
`@Test` declarations (21 cases, including missing/rebound pathname cases) and
Rust `src/control_channel.rs` at 16 `#[test]` declarations (two new Unix pathname
lifecycle tests). The HTTP gate count remains 20: the two malformed-head tests
now include same-shape ASCII response controls before malformed-head refusal and
next-request liveness. `ControlChannelParityTests.swift` remains 1 and
`tests/http_control_tests.rs` remains 26. Counts describe source inventory, not
executed results. Strict control-line UTF-8/BOM handling and K-617's acceptance
without a private-reader production seam are unchanged.

No migration is required: no stored state, wire format or public symbol changes.
Paired with MOOT_MGR_SPEC.md 6.0.4.

### 6.0.5 -- 2026-10-25

PATCH, test-only SSE reader support and inventory sync. §5 counts five added
SSE reader regression tests (30 HTTP test declarations total), and inventories
`SSETestClient.swift`. The real-host live-tail test and fixture tests share the
same off-cooperative-pool reader, whose queue context is measured inside the
socket worker. Complete-frame and bounded total-deadline gates distinguish
successful delivery from silent, head-only and trickling partial responses;
fixtures are joined and the real host is stopped before assertions on either
outcome. No production endpoint, wire format or API promise changes; no migration.
Paired with MOOT_MGR_SPEC.md 6.0.5.

### 6.0.6 -- 2026-10-25

PATCH (K-682, K-683; S-127). Control-channel stop: Swift `stop()` now also awaits
every accepted control request of its start (its serve: read, verb dispatch and reply
attempt, then descriptor close) after the accept thread exits. Rust's production inline serve and join are
unchanged. The shared wait rule is stated in §3 (the control-channel start/stop row), the §6
line-protocol paragraph and the concordance row. It covers serve completion only: a
failed read gives no reply, Rust does not check reply write or flush errors, and on
Windows an expired read can keep its pipe after serve returns (SPEC §15). HTTP
read-plane connections and retention passes are not drained, and no total deadline is
added; only the 2 s request read is bounded. These limits are stated in SPEC §12.
Internal test seams are listed in §3: Swift `setControlDispatchEntryHook` and
`setServeCompletionHook` are compiled into every build with a nil default, and Rust
`ControlSeam` is `cfg(test)` only. None is public API.

§5 inventory: `ControlChannelTests.swift` 22 declarations and 22 cases (was 20 and
21; the path-mutation test is split into two, and the held-dispatch test is new);
`ControlChannelParityTests.swift` 2 (was 1; the head test is split by vector);
`src/control_channel.rs` `#[cfg(test)]` 18 `#[test]` (was 16; two Rust lifecycle
tests are new); `tests/http_control_tests.rs` 26 and `tests/http_gate_tests.rs` 20,
unchanged in count (the two BOM tests are renamed). The renamed and split tests pair
across ports by name (K-683). Source anchors in §2, §3, §4, §5, §6 and the known gaps
are refreshed for the four source files this change touches. Counts are source
inventory; this entry makes no test-run claim.

No public symbol, wire format, stored state or migration changes.
Paired with MOOT_MGR_SPEC.md 6.0.6.

### 6.0.7 -- 2026-10-26

PATCH (K-714, S-165). Rust control channel: the accept loop checks `running` before each
nonblocking accept and serves whatever that accept returns, so a connection the accept
returns after a stop cleared `running` is served, as Swift's accept thread serves it.
Before this, the check ran after accept and dropped such a connection unserved. The §3
start/stop row states the order. Swift `stop()` and Rust `stop(&self)` are unchanged
(SPEC §12).

Test seams, listed in §3: Rust `ControlChannel.accept_hook`, `#[cfg(test)]`, set by
`set_accept_hook` in Unix test builds, run on the accept thread after `accept` returns and
before `serve`; Swift `ControlChannel.acceptedConnectionHook`, internal, set by
`setAcceptedConnectionHook(_:)` before `start()`, compiled into every build with a nil
default, run synchronously after `POSIXSocket.acceptOne` returns a descriptor and before the
handoff. Neither is public API. Two tests pair by name across the ports:
`stop_serves_connection_held_between_accept_and_serve` and
`stopServesConnectionHeldBetweenAcceptAndServe`; both check that stop has not returned
while the accepted connection is held before serving.

§5 inventory: `ControlChannelTests.swift` 23 declarations and 23 cases (was 22); the
accept-thread lifecycle suite holds 8 (was 7). `src/control_channel.rs` `#[cfg(test)]` 19
`#[test]` (was 18), of which the accept-thread lifecycle tests are eight (was seven). The
source anchors for `control_channel.rs` and `ControlChannel.swift` in §3, §6 and the BUG-12
known gap are refreshed to the files as they stand.

No public symbol, wire format, stored state or migration changes. Counts are source
inventory; this entry makes no test-run claim.

Paired with MOOT_MGR_SPEC.md 6.0.7.

### 6.0.8 -- 2026-10-26

PATCH: wording only. The 2.6.0 and 5.2.0 history entries and the BUG-10 and BUG-16 known-gap text are reworded to cite ids and versions only; R-79, R-14, K-596 and every version fact are unchanged. The line anchors in §1 to §6 are unchanged. No normative change; no public symbol, wire format, stored state or migration changes. This entry makes no test-run claim.

Paired with MOOT_MGR_SPEC.md 6.0.8.

## Earlier entries, moved from MOOT_MGR_SPEC.md on 2026-11-11

### 7.2.11 -- 2026-11-10

MOOT_MGR docs: restore dated history lines that an earlier annotation pass changed to their original text

### 7.2.10 -- 2026-11-09

PATCH: Mark removed test files in history. No behaviour or public interface change.

### 7.2.9 -- 2026-11-09

PATCH: Observer timestamp text in both ports follows PersistenceKit ISO8601: half-up
milliseconds, proleptic Gregorian, and a years 0001-9999 clamp, as specified by
the ObserverSink store rule. Swift uses the shared formatter and parser; Rust uses
the shared formatter. Test inventory and anchors are refreshed; no public symbol
or wire-format change.

### 7.2.8 -- 2026-11-09

PATCH, test support only: the Swift UDS provision probes wait on the server's close (`udsRoundTripToClose`), as Rust's do, rather than a 30 s client deadline (R-329); no public symbol, wire format or contract changes.

### 7.2.7 -- 2026-11-08

PATCH: Comment and citation corrections; interface file:line anchors re-pointed to current source; no normative change.

### 7.2.6 -- 2026-11-07

PATCH: On Unix, a valid UTF-8 line read in full within the 2 s deadline and
64 KiB cap is dispatched even after the client fully closes; the reply write
finds no reader. A line not read before expiry is still dropped. Swift waits for
readability with `poll()` on the remaining deadline; Rust re-arms the receive
timeout and switches to nonblocking reads if the re-arm is refused, as on
Darwin after full client close. Buffered bytes and EOF are read at once; a read
that would wait fails with `WouldBlock` and drops the request. A stream that
cannot be made nonblocking is dropped, so no read waits past the deadline. Swift retries interrupted `recv` calls
(`EINTR`), matching Rust. Regression tests cover dispatch after client close in
both ports and a buffered reply after half-close in the Swift UDS test client.
Windows is unchanged.

### 7.2.5 -- 2026-11-06

PATCH (R-334 steps 2-5, R-338): align with MOOT_MGR_INTERFACE.md's recounted
inventory of 20 Swift test files and 13 Rust integration-test modules plus the
inline tests: contract boundaries and refusal details, injected FDC labels,
monitoring OFF across restart, sorted lexicon acceptance and the Rust one-shot
fatal-line twin. Remove deleted SIGPIPE and harness tests, duplicate and
other-kit assertions, and unsupported slow-test labels after serial timing;
refresh proxy-test anchors. No production behaviour or public interface change.

### 7.2.4 -- 2026-11-06

PATCH (mgr-r326-no-keychain consolidation, Orc #10314; R-326, S-348 R1/R2,
S-350/S-377, S-370, S-323, R-329): tests reach database-key custody through
PersistenceKit's `DatabaseKeyStore` with `InMemoryDatabaseKeyStore`, using the
internal `ResidentHost` lifetime/key-store initializer. MOOT_MGR_INTERFACE.md
records the Swift session/delegate seam, estate-free storage/hosted-row and FDC
facts seams (including the enrichers' `fdc` parameter), test rewrites and test
support dependency. Ruling 4: the Rust lifetime twin proves the Durable default
by value and provisions only Ephemeral; S-349 is the one Durable provision.
Control-channel probes in both ports wait on the server's close (R-329).
116 tests are re-enabled, gate f under the Coord-moot-mgr ruling; the disabled
inventory is the four permanent (R-327). Source anchors are remapped. No production behaviour or
public interface change.

### 7.2.3 -- 2026-11-06

PATCH (R-326, S-359): Rust integration test lifetime support and SSE deadline test details are documented in MOOT_MGR_INTERFACE.md; anchors refreshed. No production behaviour change.

### 7.2.2 -- 2026-11-06

PATCH (R-326, S-348 R2, S-350): internal estate lifetime seams and the disabled test inventory are documented in MOOT_MGR_INTERFACE.md; anchors refreshed; no public interface change.

### 7.2.1 -- 2026-11-05

PATCH (test-migration-fixes-rust; S-323/S-327): Rust test inventory and anchors
are refreshed for estate-free unit tests and the internal FDC and hosted-row test
seams. No public interface change.

### 7.2.0 -- 2026-11-01

MINOR (VERSIONING §1.2, §3.3): the fatal line, with new public API in both ports
(MOOT_MGR_INTERFACE.md 7.2.0, Orc-Moot #3881).

- §7: a failure that stops the binary prints one line in both ports,
  `moot-mgr: <context>: <detail>`, with the exact contexts `cannot open store`,
  `command failed` and `cannot start resident host`. The detail is the error's
  Display (Rust) / `String(describing:)` (Swift) form; Rust printed the Debug form,
  and Swift printed `moot-mgr error:` and `moot-mgr serve error:` with no context
  split between the one-shot start and run. Every private path the configuration
  names is replaced by `[private-path]` before printing: a known-string replace of
  each path and each of its ancestors (never `""`, a bare separator or a drive root),
  each as written, escaped one to three layers deep, as its last component in curly
  quotes (the quotes replaced too), and in Swift as its file-URL form, longest first;
  over-redaction of an unrelated string sharing an ancestor is accepted. Rust `serve` sends the same redacted line to stderr and the
  Windows Event Log, so stderr no longer carries the complete diagnostic that
  `platform_log.rs` describes, by ruling.
- §7: UTF-8 byte identity preserves NFC/NFD spellings; dot-only bases and
  quoted dot components contribute no form. Both ports collect paths before
  start/run; the Swift file-URL and language-specific escape exceptions are
  explicit. Rust config enumeration avoids a raw-value panic on non-UTF-8 env.
- §12: a list of what `serve` prints on stderr: the fatal line on a failed start,
  and the non-fatal lines (the R-79 restore line, the memory-lock failure, the
  port hunt, the port-file write failure, the serving line, the store-directory
  mode warning, the retention-override save failure and the worker spawn
  failure), which are not redacted.
- §12, §13: the line citations into `ResidentHost.swift`, `resident_host.rs`,
  `manager.rs` and `lib.rs` follow the lines this change inserts; no normative
  change.

### 7.1.4 -- 2026-10-29

PATCH (VERSIONING §3.3), lockstep bump. The version moves with MOOT_MGR_INTERFACE.md
7.1.4, whose §5 rows for the SIGPIPE gate twins (`TestClientSIGPIPETests.swift`,
`tests/sigpipe_tests.rs`) state what each test proves as it now stands. No behaviour,
public symbol, wire format or contract changes.

### 7.1.3 -- 2026-10-29

PATCH (VERSIONING §3.3), lockstep bump. The version moves with MOOT_MGR_INTERFACE.md
7.1.3, whose §5 test inventory adds the SIGPIPE gate twins (`TestClientSIGPIPETests.swift`,
`tests/sigpipe_tests.rs`) and says which Rust posture tests hold the catalog seam. No
behaviour, public symbol, wire format or contract changes.

### 7.1.2 -- 2026-10-29

PATCH (VERSIONING §3.3), lockstep bump. The version moves with MOOT_MGR_INTERFACE.md
7.1.2, which renames the Rust new-estate posture tests to the snake_case names of their
Swift twins (K-771, R-14) and adds the missing twins. No behaviour, public symbol, wire
format or contract changes.

### 7.1.1 -- 2026-10-29

PATCH (VERSIONING §3.3), lockstep bump. The version moves with MOOT_MGR_INTERFACE.md
7.1.1, which describes the stale-read test by what it checks rather than by a request
label. The 5.0.1 entry below drops the same label. No behaviour, public symbol, wire
format or contract changes.

### 7.1.0 -- 2026-10-28

MINOR (S-222): a changed behaviour of which catalog record decides the new-estate
posture; no public symbol, wire format, stored state or migration changes.

- §16 New-estate posture: the default estate is the catalog record named `default`
  (`EstateCatalog.defaultName` / `EstateCatalog::DEFAULT_NAME`, looked up with
  `record(named:)` / `record_named`), the estate `mootx01 install` creates, whose
  plaintext declaration `install --no-encrypt` writes. 7.0.0 to 7.0.5 read the
  catalog's active record. The active record and the first record play no part: an
  activate can change the active estate, and an estate created plaintext for itself
  (`mootx01 db create --no-encrypt`) is not the install's choice. No record named
  `default` gives an encrypted estate, like every other unreadable outcome. Both
  ports.
- §16 Upgrades (new): moot-mgr does not upgrade, convert or migrate its admin-plane
  estates. `mootx01 upgrade` reaches them through moot-mgr's estates directory, since
  they are not in the mootx01 estate catalog, and runs the same steps on each
  `<uuid>.sqlite` there, in both ports (R-285, R-286, R-36). No step exists yet: the
  posture rule changes only how a new file is created.
- §12 Configuration: the production source reads the catalog record named `default`.
  The Rust daemon-base anchors follow `resident_host.rs`: `new` `:111,131`,
  `from_environment` `:148,191`, and the forward to `MootManager::with_daemon_base`
  `:266-269`.
- §13 admin merge: the Rust re-export anchor is `lib.rs:56-59`.

No migration: existing estate files are left as they are, and an admin estate whose
posture came from an active record that was not `default` keeps the form it was
created with. Paired with MOOT_MGR_INTERFACE.md 7.1.0. This entry makes no test-run
claim.

### 7.0.5 -- 2026-10-28

PATCH: a corrected refusal guarantee; no public symbol, wire format, stored state,
behaviour or migration changes.

- §16 Key custody: one rule, stated the same way in both ports' comments, AGENTS.md
  and MOOT_MGR_INTERFACE.md. A refusal never creates the estate file or its manifest.
  Rust: the key step's custody writes (the key file and the backup record) are made by
  EstateEncryption, and those writes are not atomic. A failed or raced write while
  creating a key, recreating one from its backup, or backing one up can leave a key
  file (partial or complete) in place, and the next start or create reports its state
  with the library's fix-it. Swift has no such case: a Keychain add is atomic, and a
  duplicate add adopts the existing item. 7.0.3 and 7.0.4 named only
  `create_install_key` as able to leave a key file, and 7.0.4 stated what the next
  start or create then does; `load_install_key` also writes the key file (an absent
  one recreated from its backup record), and a failed write or sync there can leave a
  short or complete key file and return an error. That text is replaced, and the 7.0.4
  account of the next start or create is withdrawn.
- §12 Start order: the Rust paragraph states the same rule for the create's writes and
  the load's recreate and backup writes; the Swift paragraph names the duplicate add.

Paired with MOOT_MGR_INTERFACE.md 7.0.5. This entry makes no test-run claim.

### 7.0.4 -- 2026-10-28

PATCH: a corrected recovery statement; no public symbol, wire format, stored state,
behaviour or migration changes.

- §16 Key custody, Rust, after PersistenceKit's `create_install_key` fails having
  written the key file: the next start and the next encrypted create load that key
  file against its backup record (`load_install_key`). They go on under that key when
  the record holds the same bytes, or when no record is there and the load writes
  one, so a key file left by a record write that failed on a full disk is backed up
  and used once the disk has room. They refuse while that write still fails
  (`InstallKeyUnavailable`), and for a record that holds other key bytes
  (`InstallKeyBackupMismatch`) or is unusable or belongs to another directory
  (`InstallKeyUnavailable`); a record is never overwritten, so those two do not clear
  on their own. 7.0.3 said the next start and encrypted create always refused,
  including when the record was never written. That text, and its summary in the
  7.0.3 entry below, are corrected.

Paired with MOOT_MGR_INTERFACE.md 7.0.4. This entry makes no test-run claim.

### 7.0.3 -- 2026-10-28

PATCH: a key-custody correction and a qualified guarantee; no public symbol, wire
format, stored state or migration changes.

- §16 Key custody, one account for every spelling (Swift): the Keychain account is
  derived from the estates directory standardized and with every symbolic link
  resolved, and the R-78 scan reads that resolved directory. A link to the directory,
  `/var` against `/private/var`, and a `..` spelling name one item, and the deepest
  existing ancestor is resolved so the account is the same before and after the
  directory exists. Before this, a plaintext create through an alias missed an
  existing key and wrote a plaintext file, and an encrypted create through an alias
  could mint a second key (security finding 1). For a path that holds no symbolic
  link the account is unchanged.
- §16 Key custody, the refusal guarantee: a refusal creates no estate file and no
  manifest, and writes no key, except on Rust when PersistenceKit's
  `create_install_key` fails after writing the key file (a backup record that appeared
  after its own check, or a record write that failed). That key file stays with the
  estates directory and backup folder made to hold it, the next start or encrypted
  create loads it against its backup record (what follows is stated in 7.0.4), and a
  plaintext create there is refused with `PlaintextWithEstateKey`. Swift has no such
  case: minting is one atomic Keychain add. The section said a refusal wrote nothing,
  unconditionally.
- §12 Start order, Swift: the account is named with links resolved (§16), and a key
  step that fails leaves no key.

Paired with MOOT_MGR_INTERFACE.md 7.0.3. This entry makes no test-run claim.

### 7.0.2 -- 2026-10-28

PATCH: anchors only, no normative change; no public symbol, wire format, stored state
or migration changes.

- §12 Resident host, daemon base: the Rust citations follow a comment that grew by one
  line in `resident_host.rs` (the `posture_source` field's doc comment): `new`
  `:110,130`, `from_environment` `:147,190`, and the forward to
  `MootManager::with_daemon_base` `:264-267`.

Paired with MOOT_MGR_INTERFACE.md 7.0.2, which refreshes its own anchors and adds the
Rust test file `tests/new_estate_posture_shipping_tests.rs` to its inventory. This entry
makes no test-run claim.

### 7.0.1 -- 2026-10-28

PATCH: wording only, no normative change; no public symbol, wire format, stored state
or migration changes.

- §16 New-estate posture: the `estateKeyUnavailable` / `EstateKeyUnavailable` detail
  was described as always the custody error's own text. It now names each reason: the
  custody error's text when the key custody fails a load or create (on Rust including
  the load's text after a create refused over an unusable backup record, and an
  unresolvable product backup location), and moot-mgr's own text for the Swift
  no-Keychain case, the Rust refusal of a restore over an unusable key file, and the
  Rust fallback for a key step that returns no key.
- §12 Start order: the Rust start's refusal of a load that would restore the key over
  an unusable key file, with moot-mgr's own text, is stated beside K-2.
- The 7.0.0 entry is moved from the bottom of this changelog to sit directly under
  this one, newest first as VERSIONING §4 requires; its text is unchanged. Older
  entries keep their order.

Paired with MOOT_MGR_INTERFACE.md 7.0.1. This entry makes no test-run claim.

### 7.0.0 -- 2026-10-28

MAJOR (VERSIONING §1.1; R-298, amending S-209; S-172; BUG-9 closed). A new
admin-plane SQLite estate takes the encryption setting the owner gave the default
estate, in both ports. Before this, Swift created every admin estate as plaintext
SQLite and Rust keyed it only through the sibling `db.key`. Swift `EstateAdmin.init`
and `ResidentHostConfig.init` gain required parameters (`postureSource`, and
`keychainService` / `estateKeyService`), the Rust `ResidentHostConfig` gains the
public field `posture_source`, and both ports' `AdminError` gain two cases, so code
built against 6.0.8 no longer compiles.

- §12 Configuration: the posture source and, on Swift, the Keychain service of the
  estates directory's key; the production configuration reads the default estate,
  Rust's memberwise `new` is always encrypted, and Swift's memberwise `init` has no
  default. The daemon-base anchors follow the files.
- §12 Start order: both ports resolve the posture and settle the key before the
  store opens. The encrypted posture loads or creates the key; the plaintext posture
  only loads, creates none, and still stops on a key it cannot read (R-12). Swift
  custody is one Keychain item per estates directory, through
  `loadOrCreateKey(inDirectory:)` (R-78) or `loadExistingKey()`, with no backup
  record, so R-79 stays Rust only. Rust's restore of an absent key file from its
  backup runs under either posture.
- §16 SQLite backend: the file is encrypted or plaintext by the posture; the
  `<uuid>` of `<uuid>.sqlite` is a storage id the engine mints for the file, not the
  estate UUID `provision` returns.
- §16 New-estate posture and Key custody (new): the posture rule (only a readable
  `plaintext` gives plaintext; every read failure gives encrypted; key presence never
  decides, R-32), the posture source, each port's custody of the one key (S-209
  item (a)), the create order (posture, then key, then directory and file; a refusal
  writes nothing), and the two refusals with their verb text. InMemory estates read
  neither. No create or start opens, rewrites or re-keys an existing estate file
  (S-172 part 2).
- §16 Estate removal: at rest each file keeps the posture it was created with; the
  Swift key item outlives a wholesale removal of the directory.

No migration: no stored schema changes, and existing estate files are left as they
are. Paired with MOOT_MGR_INTERFACE.md 7.0.0. This entry makes no test-run claim.

### 2.6.2 -- 2026-10-19

PATCH: the version moves with MOOT_MGR_INTERFACE.md 2.6.2 (R-2), where the connection
gate's code anchors are re-pointed after both ports dropped the gate's blocking second
phase (`waitForSlot` / `wait_for_slot`, R-120). No normative change: §Connection cap
already described one phase, a non-blocking cap check on the accept thread with a `503`
over the cap.

### 2.6.1 -- 2026-10-19

PATCH: comment-only edits to the Rust and Swift ports (comment-review-1019). No normative change.
The SPEC names no line anchors into the Rust files, so no SPEC text moved.
Paired with MOOT_MGR_INTERFACE.md 2.6.1.

### 2.6.0 -- 2026-10-19

MINOR: the Rust resident host states once on stderr when `start()` recreates an
absent `db.key` from its backup record (R-79). `ResidentHost::start`
is the only code that prints it, once per start, with this text:

    moot-mgr: restored the estate key file <estates-dir>/db.key from its existing backup in Directory("/…/.mootx01-key-backup")

The backup is shown in its Debug form. The line is printed for the
`RecreatedFromBackup` load result only. A usable key file and a key created fresh
print no restore line. An unusable key file still fails the start with its error text.
Library code (GeniusLocusKit, EstateEncryption) prints nothing. The Swift port has no
such path: it loads no install key, so it prints no line. Paired with
MOOT_MGR_INTERFACE.md 2.6.0.

- §7: the `serve` stderr outputs name the restore line (Rust only).
- §12: the start order states the line, its trigger and the once-per-start rule.

### 2.5.0 -- 2026-10-18

MINOR: `stop()` removes `mgr.port` only when this host's `start()` wrote the file,
and a failed write means `stop()` does not remove the file. The write differs by
port: Swift writes atomically, so a failed write leaves the old file intact; Rust
writes in place, so a write that fails after the open can leave the file truncated.
The port-file paragraph (§12)
and the Stop contract state the residual: removal does not check the file's
contents, so a file another instance wrote over the path after our write is
removed too. The BUG-5 gap (no `serve` entry point installs a signal handler or
calls `stop()`) is unchanged. Implemented in Swift and
Rust. The BUG-2 port-gap paragraph drops the Windows-only qualifier: the Rust
fallback is read on every OS. Paired with MOOT_MGR_INTERFACE.md 2.5.0.

### 2.4.0 -- 2026-10-18

MINOR: the HTTP request gate is specified for every method, not only `GET` and
control `POST`. Host is checked first, then Origin, then the request body (413),
and the gate runs before routing and before the SSE upgrade. The Host rule gains
its suffix test, the body cap and its 413 rule are stated, and the rule that no
response carries `Access-Control-Allow-Origin` is recorded. Implemented in
Rust and Swift. Paired with MOOT_MGR_INTERFACE.md 2.4.0.

- §13 Host check is now the request gate, with the order Host, Origin, body. The
  exemption that let `POST /api/control/*` skip the Host check is removed.
- §13 Host rule: the value is trimmed and lowercased; a loopback name may be
  followed only by `:` and ASCII digits, so `[::1]evil`, `localhost:`,
  `127.0.0.1:abc` and an unbracketed `::1` are refused.
- §13 body cap: 64 KiB in both ports. A declared Content-Length above the cap, or a
  body short of its declared length, is `413 {"error":"payload_too_large"}`. An
  absent, negative or non-numeric Content-Length counts as 0.
- §13 Rust drain: `drain_unread` reads and discards up to 1 MiB or 2 seconds after
  the reply is written.
- §13 SSE: the stream passes the request gate before the upgrade.
- §14: the Origin check is the request gate's and applies to every request. The
  bearer token gate is unchanged.

### 2.3.0 -- 2026-10-18

MINOR: the Rust resident host's refusal to create an install key over a directory that
holds an encrypted estate (R-78) is specified in the start order and the admin-plane
SQLite row, and covered through the real `start`. Authority: ruling R-78, under R-36 and
K-4. Paired with MOOT_MGR_INTERFACE.md 2.3.0. The Swift port changes nothing: it loads
no install key.

- Start order: a directory that holds an encrypted estate and no key file is refused by
  the create before it writes anything. The create refuses on a ciphertext `*.sqlite`
  (the case moot-mgr meets) or an `estate.json` recording an encrypted estate; the
  start fails with the create's message, which names the key path, the backup record
  and the estate file.
- Start order: a create refused over a backup record writes nothing, except when the
  record appears after the create's own check, where the key file is already written.
- §16 SQLite backend: the create is refused over an encrypted estate (R-78).

### 2.2.0 -- 2026-10-17

MINOR: the Rust resident host creates the install key when its load finds none,
and key custody comes through PersistenceKit. Authority: R-36 and R-37
(R-34 binds the second). R-36 changes, for the `<config>/moot-mgr/estates`
directory only, the missing-key rule that 2.1.0 took from R-12 (K-4). Paired with
MOOT_MGR_INTERFACE.md 2.2.0. The Swift port changes nothing: it loads no install
key, and its admin estates stay plaintext at rest.

- Start order and §16 SQLite backend: the host loads the shared install key from
  the estates directory first. It creates the key only when the load returns
  `InstallKeyUnrecoverable` and nothing is at the key path, making the estates
  directory, the `0700` backup folder, the key file (created exclusively, `0600`)
  and the backup record. Any other load error stops the start with its fix-it
  message. A create refused over an unusable leftover backup record stops the
  start with the load's fix-it message instead, and the create writes nothing;
  any other refusal from the create stops the start with the create's own
  message. A corrupt or unreadable key file is
  never replaced.
- Installers and `mootx01` do not create this key (R-36).
- Key custody reaches PersistenceKit's re-exports. moot-mgr drops its direct
  dependency on `estate-encryption` (R-37).

### 2.1.2 -- 2026-10-16

PATCH: version alignment under ruling R-2. MOOT_MGR_SPEC.md and
MOOT_MGR_INTERFACE.md carry one version, 2.1.2, the version after the higher
of the pair (INTERFACE 2.1.1). No behaviour change.

### 2.1.0 -- 2026-10-15

MINOR: the Rust resident host's start-up behaviour for the install key
changes. Authority: ruling R-12 (K-4). Paired with MOOT_MGR_INTERFACE.md 2.1.0.

- Start order and §16 SQLite backend: the host loads the shared install key
  from the estates directory and never creates it. An installer or
  first-encryption path creates the first key. A missing or unreadable key with
  no usable backup fails the start with a fix-it message; a link or directory at
  the key path fails the start and nothing is replaced; a good key gets a
  backup record written; an absent key file with a good backup is recreated; an
  unreadable key file fails the start. Key custody rules: ESTATEENCRYPTION_SPEC.md §8.

### 2.0.0 -- 2026-10-14

MAJOR: a documented requirement leaves the spec (VERSIONING §3.3). Authority:
ruling R-13. Paired with MOOT_MGR_INTERFACE.md 2.0.0.

- Estate destroy is removed from moot-mgr in both ports: the
  `/api/control/estate/destroy` route and control-channel verb,
  `EstateAdmin.destroy`, the `confirmName` field of `EstateLifecycleRequest`, and
  the destroy name-mismatch error. moot-mgr does not remove estates.
- Admin-plane estates are outside the mootx01 estate catalog, so
  `mootx01 db delete` cannot remove them: there is no targeted removal. At
  `<config>/moot-mgr/estates`, the default estates directory when
  `daemon.stats_store` is at its default, they are removed only wholesale, to
  the Trash, by `mootx01 install` reuse or replace and by
  `mootx01 uninstall --purge`; reuse, which is also what `--yes` answers when
  the install prompts, takes every admin-plane estate with it (a data hazard).
  An estates directory outside `<config>/moot-mgr`, set by an explicit
  `MOOT_MGR_ESTATES_DIR` or by a `daemon.stats_store` outside
  `<config>/moot-mgr`, is reached only by `uninstall --purge` when it is inside
  `<config>`, and outside `<config>` nothing shipped removes them.
  Recorded as port gap BUG-16 (§1, §16); the ruling is open.
- §1: the admin lifecycle is provision, quiesce and drain; moot-mgr does not
  remove estates, and admin-plane estates have no targeted removal (BUG-16).
- §14: the destroy row leaves the verb table; `/api/control/estate/destroy` is
  an unknown control verb.
- §16: the Destroy paragraph, with its Rust file-retention port gap (BUG-4), is
  replaced by an Estate removal paragraph (moot-mgr does not remove estates) and
  the BUG-16 port gap. Quiesce and drain ignore body keys beyond `estateUUID`.

### 1.4.1 -- 2026-10-14

Architecture review corrections. Paired with MOOT_MGR_INTERFACE.md 1.4.1.

- §12: `MOOT_MGR_CONTROL_TOKEN` states one contract default, none (the HTTP
  control plane stays closed, §14). The Rust `<store-dir>/control.token`
  fallback is marked below the table as a port gap (BUG-2), with the ruling on
  whether it becomes contract left open.
- §12: Stop is one contract in place of two per-port step orders: `stop()` is
  idempotent, its step order is unspecified, and it lists what holds when it
  returns. A reader may briefly see `mgr.port` out of step with the listener
  during shutdown and must treat the file as advisory (BUG-5).

### 1.4.0 -- 2026-10-14

Spec-sync to the code in both ports. Paired with the new
MOOT_MGR_INTERFACE.md 1.4.0.

- §1: the Rust port builds for Windows, Linux and macOS (not "PC/Linux"). The
  "pure observer" scope keeps the 1.3.0 statement that the monitoring switch,
  the retention window, the admin lifecycle and governor signals flow from
  moot-mgr to the daemon over the control channel, and marks it as a port gap
  in both ports (BUG-12): the channel is inbound only, the only outbound
  traffic is the two read-proxy `GET`s, and the admin plane acts on its own GLK
  instance.
- §2: target table adds the Rust crate, the `GenStaticAssets` plugin and the
  `DashboardAssets`/`StaticAssets.swift` pair. The dependency hierarchy lists
  the real Swift and Rust manifests.
- §3: the store is at schema version 5 (was "schema v2"); the schema is
  referenced to OBSERVERSINK_SPEC.md rather than restated. `start()` creates the
  store directory at `0700` and restores the retention override.
- §3a: `model_version` falls back to the bundled model version, not `"1.0"`;
  adds `native_package` and the asset-resolution order; drops a reference to a
  document that is not in this tree. Keeps the statement that `mootx01 install`
  does not seed the keys.
- §4: monitoring defaults ON in the store, and a manager set writes
  `monitoring_source = "user"`, in both ports.
- §5: the resident retention loop ships in both ports (was described as future
  work); documents the runtime override and its `<store-stem>-prefs.json`
  sidecar.
- §6: totals, sort order and the store-health absence case stated.
- §7: adds `moot-mgr serve`, the help aliases, and the one-shot outputs.
- §8: stdio mode opens no store.
- §10: removes the retention-loop follow-up; adds the open port gaps.
- §11: V3 level resolution rules, the `__other__` aggregate and its slices,
  node-truncation order, `viewLevel`/`focusKey`, the Rust projection cache.
- New §12 resident host, §13 HTTP read plane (routes, Host check, connection
  cap, SSE, `/api/review`, `/api/perf-health`, daemon proxy), §14 HTTP control
  plane, §15 local control channel, §16 admin plane. Port gaps are marked inline
  and listed in the INTERFACE.
- §11: the `codes`/`codeIndex` size note points at the 5 MB ceiling's real
  location and states the bound.
- §12: stop order stated per port.
- §13: the `404` body per port (BUG-14); the Rust `ARIA_MCP_API_BASE` handling
  of host names and unparseable values (BUG-13).
- §14: token length counted as characters in Swift and bytes in Rust
  (BUG-15); the Swift "admin plane not available on this host" result and why
  Rust has none.
- §16: the SQLite backend is encrypted at rest in Rust and plaintext in Swift
  (BUG-9); what the Rust `.sqlite` file holds after destroy (BUG-4).

### 1.3.0 -- 2026-09-18

§8: The stats store is opened for registered estates only; a transient
(`--db`) estate opens none in any mode, both ports. Measured cause: every
Swift benchmark unit serve wrote its one-drawer topology snapshot into the
operator's store, and the dashboard's default newest-snapshot view showed
that estate instead of the operator's.

### 1.2.0 -- 2026-09-14

§3a: Documents the three `fact_extraction` config keys
(`coreai_asset`, `coreai_tokenizer`, `model_version`) read by the resident
daemon at estate open to provision the CoreAI NuExtract extractor
(FACT_EXTRACTION_WIRE §2b). Describes priority order (CoreAI → Apple FM →
inert), recipe ID formula, and the three-case activation contract.

### 1.1.3 -- 2026-09-09

§8: Restate wiring as always-active: `mootx01 install` seeds `daemon.stats_store`
before any client is wired, so the key is present on every fresh install and the
resident daemon opens the store unconditionally. No reader consults any env var
for the store path; the setting is the only override (W-6 ruling, 2026-09-09).
Removes the phrase "executable-only and opt-in" that implied wiring was optional.

### 1.1.2 -- 2026-09-09

§3: Replace `MOOT_MGR_STORE` env-var resolution table with `daemon.stats_store`
in `config.json` (R6 ruling 2026-09-09). No env override for the store path;
`mootx01 install` seeds the computed default when the key is absent.

§8: Replace `ARIA_MCP_STATS_STORE` env-var wiring description with the
settings-file wiring path that `AriaResident.statsStorePath` and `mootx01
install` implement.

### 1.1.1 -- 2026-08-26

Hedging-vocabulary sweep (Bob ruling 2026-08-25): normative prose now states facts as facts. No contract change.

### 2.7.0 -- 2026-10-19

MINOR: §13 and §16 define `GET /api/estates` as a local-first union of local
`EstateAdmin` and daemon admin entries, not a local section with a daemon
fallback. ASCII case-insensitive UUID collisions take the whole daemon entry,
including UUID text, in the local row's position; daemon-only rows follow in
daemon order, without re-sorting. For duplicate daemon UUIDs, the first row wins
a local match; unmatched daemon rows, duplicates included, retain daemon order.
The merge helpers are public in both ports.

Entries gain optional `dutyState` with the daemon vocabulary passed through
unchanged; absence decodes as `nil` / `None`, omits the JSON key and displays
as `—` (unknown). Daemon rows widen the reflected backend and mount-state
vocabularies to include `PostgreSQL` / `closed` and `unmounted` / `closed`.
Unavailable or undecodable daemon sections leave local rows unchanged; older
daemon rows without the new key still decode and participate in the union.
Both absent sources yield no admin section; a present empty section remains.

The Swift admin proxy's ignored HTTP status and Rust's non-200 rejection are
recorded as a known difference, not a parity claim. New source anchors name the
final helper, route and proxy sites. Historical changelog entries are unchanged.
Paired with MOOT_MGR_INTERFACE.md 2.7.0.

### 2.7.1 -- 2026-10-20

Private-doc nicknames re-cited to published sections or stated inline in
source and dashboard comments; historical authority references retain their
identifiers without a private-document nickname. No normative or behaviour change.
Swift line counts remain unchanged.

Paired with MOOT_MGR_INTERFACE.md 2.7.1.

### 3.0.0 -- 2026-10-20

MAJOR (K-73, VERSIONING.md §3.3): Swift now refuses daemon answers it used to
accept: non-200 statuses, unfollowed 3xx redirects, and bodies **>= 10 MiB**.
One shared `fetchARIAData(from:)` serves both the admin-estates and lattice
proxies, with bounded streaming reads and early Content-Length refusal. Rust
already refuses non-200 and responses reaching its cap; Swift counts body
bytes only, while Rust counts the status line, headers and body. On refusal,
the estates route keeps local admin rows only and lattice answers the pending
empty shape (K-74).

`MootManager.init(config:daemonBase:)` adds the defaulted `daemonBase: String? = nil`
seam: explicit base, else `ARIA_MCP_API_BASE`, else `http://127.0.0.1:4242`,
resolved once per manager at initialization rather than once per process.
The real Swift route test covers the local/daemon union and daemon refusals;
two suites in `EstatesRouteUnionTests.swift` contain seven tests, including
lattice refusal and its successful control. Rust inline tests pin unfollowed
302 refusal, the cap and a one-byte-under-cap control.

The duty badge keeps its visible unknown dash and carries an accessible
`duty: unknown` / `duty: <state>` label (K-75). Current proxy text replaces the
former status-acceptance difference; historical 2.7.0/2.7.1 entries are unchanged.

Paired with MOOT_MGR_INTERFACE.md 3.0.0.

### 3.0.1 -- 2026-10-20

PATCH: §5 states what the retention engine already does after ObserverSink
1.7.0 (telemetry-seconds-parity): a pass deletes rows with `ts < cutoff` and
also every row in the year-9999 clamp-ceiling second
(`9999-12-31T23:59:59Z`, any fractional part), regardless of the cutoff, and the
returned count includes them. The `runRetention` and `run_retention`
doc comments say the same in both ports. No moot-mgr code or behaviour change.

Paired with MOOT_MGR_INTERFACE.md 3.0.1.

### 4.0.0 -- 2026-10-20

MAJOR (VERSIONING §3.3, a redefined requirement): the daemon proxy's 10 MiB
response cap counts **body bytes only** in both ports. The Rust port had counted
the status line and headers toward the cap, as the Daemon proxy section and the
3.0.0 entry stated; it now counts the body alone, as Swift already did. A body of
10 MiB minus one byte is accepted and a body of 10 MiB or more is refused in both
ports, under Content-Length and close-delimited framings alike. The Rust status
line and headers are bounded separately by a 64 KiB inclusive head guard
(`MAX_PROXY_HEADER_BYTES`), a per-stack heap bound that is not part of the
cross-port contract; a head that exceeds it or never terminates is refused.
Swift's URLSession header limit is likewise a per-stack heap guard, not part of the
cross-port contract. Swift's `fetchARIAData(from:)` is internal rather than private,
a test-visible seam for the raw-byte boundary tests, which call it directly and not
through the routes. No public symbol changes. The 3.0.0 and 3.0.1 entries are
unchanged.

Paired with MOOT_MGR_INTERFACE.md 4.0.0.

### 4.0.1 -- 2026-10-21

PATCH (VERSIONING §3.3, a clarification and correction; R-190, K-211): the daemon
proxy's 3-second timeout is one total budget per request in both ports. It covers
connect, the status line and headers, and the body together, and no read restarts
it. Swift already bounded the whole fetch through the URLSession resource timeout.
Rust bounded each socket read separately, so a daemon that trickled one header line
or one body byte at a time could hold a request well past 3 seconds. Rust now holds
one deadline per request, and each socket call inside the head and body reads
re-arms with the time remaining. The Daemon proxy section states the budget for both
ports and refreshes the Rust anchors that moved: `get`, the non-200 refusal, the
chunked body read and the body-byte check. Tests: `EstatesRouteUnionTests.swift` 13
in four suites (`ARIAProxyDeadlineTests` adds two direct vectors, a twelve-line
header trickle and a twelve-byte body trickle paced at 400 ms, each nil within a
4.5 s limit); `daemon_client.rs` inline 24 (adds the two shared total-deadline
vectors and a Rust-only fragmented-header vector). No public symbol, wire format,
cap or status rule changes. The 4.0.0 entry is unchanged.

Paired with MOOT_MGR_INTERFACE.md 4.0.1.

### 5.0.0 -- 2026-10-22

MAJOR (VERSIONING §3.3, a redefined requirement; R-219, K-274). The Rust admin plane
takes an identity folder: `EstateAdmin::new(estates_directory, identity_folder)` and
`EstateAdmin::with_cache_config(estates_directory, identity_folder, cache_config)`
replace the one-argument shapes, which are removed. The engine builds its
GeniusLocusKit coordinator with `EstateCoordinator::new().with_identity_folder(identity_folder)`.
A durable (SQLite) provision is a federating open that writes the estate identity key
to `<identity folder>/<uuid>.key`. A coordinator with no folder fails that open with
`IdentityFolderRequired`, which the admin plane returns as `EngineFailure`. The
production host names the folder `<config-dir>/identity`; the memberwise host names
`<estates-dir>.identity`. §16 states the folder and what omitting it yields; the
backend table and the BUG-16 paragraph state that install reuse and replace leave
identity keys orphaned under `<config-dir>/identity`, while `uninstall --purge`
removes them. Swift is unchanged: it has no identity folder, and its key custody is
the Keychain. No Swift symbol changes.

Paired with MOOT_MGR_INTERFACE.md 5.0.0.

### 5.0.1 -- 2026-10-23

PATCH (VERSIONING §3.3), lockstep bump. The version moves with MOOT_MGR_INTERFACE.md
5.0.1, which adds the stale-read test to the test-count table. No
behaviour, public symbol, wire format or contract changes.

Paired with MOOT_MGR_INTERFACE.md 5.0.1.

### 5.0.2 -- 2026-10-23

PATCH (VERSIONING §3.3), lockstep bump. The version moves with MOOT_MGR_INTERFACE.md
5.0.2, which corrects the 5.0.1 account of the Swift stale-read test (K-407) and adds two
internal test seams. No behaviour, public symbol, wire format or contract changes.

Paired with MOOT_MGR_INTERFACE.md 5.0.2.

### 5.0.3 -- 2026-10-23

PATCH (VERSIONING §3.3), lockstep bump. The version moves with MOOT_MGR_INTERFACE.md
5.0.3, which records a `#[cfg(test)]` Rust accessor and the source of the Rust stale-read
test's storage (K-407). No behaviour, public symbol, wire format or contract changes.

Paired with MOOT_MGR_INTERFACE.md 5.0.3.

### 5.1.0 -- 2026-10-24

MINOR: §15 states the total 2 s Unix control-request read deadline, measured
from the start of the read. A short delayed write within the deadline is
answered; expiry closes the connection without a response or verb dispatch,
and the channel serves the next client. The 64 KiB rule is unchanged.
Swift reads off the actor on a GCD worker; Rust serves a blocking accepted
stream inline while its listener remains nonblocking with a 20 ms poll.

The Rust Windows named-pipe read remains blocking and unbounded because the
transport does not support receive timeouts (BUG-17). §9 records the paired
Unix delayed-write and stalled-client vectors; §10 includes the Windows gap.

Paired with MOOT_MGR_INTERFACE.md 5.1.0.

### 5.1.1 -- 2026-10-24

PATCH: K-563 fixed. The Rust Windows control channel bounds the request-line
read at the same 2 s total deadline as Unix (§15). Expiry writes no response
and dispatches no verb, and the channel serves the next client. On Windows the
connection is not closed at expiry, so the client sees no end of stream; the
expired read keeps the pipe until the client disconnects, finishes its line,
overruns the 64 KiB cap, or the read errors, then drops it without a reply. BUG-17
is removed: both ports enforce the deadline.

Paired with MOOT_MGR_INTERFACE.md 5.1.1.

### 5.1.2 -- 2026-10-24

PATCH, lockstep documentation sync with MOOT_MGR_INTERFACE.md 5.1.2; no
normative change. The interface describes the existing optional Swift
`ResidentHostConfig.daemonBase`, its default `nil` and forwarding to
`MootManager(config:daemonBase:)`, and records the Swift init-time versus Rust
per-call resolution difference under BUG-3. Shifted host/manager citations and
the BUG-16 and 2.2.0 mootx01 `db delete` anchors are refreshed to the current
`DbCommand.swift` and `commands/db.rs`.

Paired with MOOT_MGR_INTERFACE.md 5.1.2.

### 5.1.3 -- 2026-10-24

PATCH: the internal Swift `fetchARIAData(from:cap:)` seam accepts a body-byte cap
with the unchanged 10 MiB production default. Raw-byte boundary tests use a
64 KiB cap, assert that default, and require `ARIAProxyError.responseTooLarge`
rather than accepting a timeout. The shared 3 s total budget and both production
callers are unchanged; no public API, wire format or production value changes.

Paired with MOOT_MGR_INTERFACE.md 5.1.3.

### 5.1.4 -- 2026-10-24

PATCH: the Rust port gains the twin of the Swift body-cap seam (K-564). `get`
delegates to the internal `pub(crate)` core `get_capped(host, port, path, cap)`,
which returns `ProxyGetError` with a distinct `ResponseTooLarge` variant; `get`
maps any error to `None`, so its callers and the 10 MiB production cap are
unchanged. The Rust boundary tests run at a 64 KiB seam cap and assert the
too-large error at the cap, so a timeout cannot pass them; a new test asserts the
10 MiB constant and the 3 s budget. No public API, wire format or production
value changes. Current-state `daemon_client.rs` line anchors were refreshed to the
post-K-564 layout (`get` at `:172`, `get_capped` at `:183`, `deadline` at `:189`);
no normative change.

Paired with MOOT_MGR_INTERFACE.md 5.1.4.

### 5.1.5 -- 2026-10-24

PATCH: K-565 fixed. A control-channel request line that is not valid UTF-8 is
dropped in both ports, on Unix and on Windows: no response is written, no verb
is dispatched, and the channel serves the next client. The rule covers a
newline-terminated line and bytes at EOF without a newline. Rust previously
decoded such a line lossily and could dispatch it; Swift already dropped it. The
rule is stated in §15.

Paired with MOOT_MGR_INTERFACE.md 5.1.5.

### 5.2.0 -- 2026-10-24

MINOR (R-14, K-596; VERSIONING §1.2): Rust adds public
`ResidentHostConfig::daemon_base: Option<String>` (`resident_host.rs:87`),
defaulted to `None` by `new` and `from_environment`, and forwarded by the host
(`:299-302`) through public
`MootManager::with_daemon_base(config, daemon_base: Option<String>)`
(`manager.rs:141-153`). The public
`proxy_lattice_snapshot(daemon_base: Option<&str>)` (`:1556-1596`) and
`proxy_admin_estates(daemon_base: Option<&str>)` (`:1609-1615`) now take the
per-instance base; `MootManager::new` delegates with `None` and both manager
proxy paths pass the stored base.

**Correction to 5.1.2:** the public Swift
`ResidentHostConfig.daemonBase: String?` field and its trailing defaulted init
parameter were **added in the 5.1.2 push** (K-540), not pre-existing as that
entry implied. That addition required MINOR, not PATCH. The Rust twin is added
now under R-14, addressing K-596; the pair is booked at 5.2.0.

§12/§13 state both fields and the per-instance rule: an explicit base serves
both proxies with no fallback. BUG-3 remains only for absent-base resolution:
Swift reads the environment once at init and ignores `daemon.port`; Rust
re-reads both per call. Existing BUG-13 distinguishes Rust's unparseable
explicit base (degraded, no fallback) from its unparseable environment base
(fallback), and states Swift's verbatim explicit-base use.

The Rust `serial::DaemonBase` guard remains only for the `None` / environment
rule and the explicit-base no-fallback test; other proxy tests inject a closed
loopback base or the shared recording stub. Rust gains the host-config
injection twin and the V1/V2/V3/V5/V6 route twins. Swift's shared
`closedLoopbackDaemonBase()` moves from `HTTPReadAPITests.swift` to
`LoopbackHTTPTestClient.swift:38-60` (F6); Swift Sources are unchanged. The
INTERFACE refreshes current host/manager citations and per-file test counts.
Booked over the 5.1.4 and 5.1.5 entries above, whose content it keeps. The
INTERFACE also re-points the BUG-16 mootx01 `db delete` anchors to the current
`DbCommand.swift` (`:478`, `:625`, `:639`).

Paired with MOOT_MGR_INTERFACE.md 5.2.0.

### 6.0.0 -- 2026-10-25

MAJOR (K-635, VERSIONING §1.1). This rebooks the 5.2.0 change. It was booked MINOR
because it was read as adding an optional field and an optional constructor, and
that reading was wrong. The public Rust `proxy_lattice_snapshot()` and
`proxy_admin_estates()` (`manager.rs:1556`, `:1609`) changed signature to take
`daemon_base: Option<&str>`, and the public Rust `ResidentHostConfig`
(`resident_host.rs:56`, no `#[non_exhaustive]`) gained the `daemon_base` field
(`:87`), so code written against 5.1.5 no longer compiles. Consumer action: pass
`None` (the environment and default rule) or `Some(base)` to both proxies, and add
`daemon_base` to any `ResidentHostConfig` struct literal, or build the config through
`new` or `from_environment`. No zero-argument bridge is kept. No in-repo crate outside
moot-mgr calls either proxy. No behaviour change in 6.0.0.

K-636 (R-14, tests pair across ports by name). Swift
`proxiedRoutesReachConfiguredDaemonBase` is renamed `proxiedRoutesReachDaemonBaseField`
and twins Rust `proxied_routes_reach_daemon_base_field`. Rust
`proxied_routes_reach_configured_daemon_base` is renamed
`proxied_routes_reach_environment_daemon_base` and has no Swift twin, for BUG-3: Swift
resolves `ARIA_MCP_API_BASE` once at manager init (`MootManager.swift:301-305`), Rust
resolves environment, then `daemon.port`, then the default, per call
(`daemon_client.rs:56-68`), and the Swift suite does not mutate process environment
(`EstatesRouteUnionTests.swift:14`). The Rust helper `assert_proxied_routes_reach`
now asserts the parsed status code equals 200 exactly; it previously checked that the
raw status line contained "200". Test counts are unchanged.

Paired with MOOT_MGR_INTERFACE.md 6.0.0.

### 6.0.1 -- 2026-10-25

PATCH (K-618, VERSIONING §5.6). Version-pairing bump for the
MOOT_MGR_INTERFACE.md §5 test-inventory revision. No SPEC behaviour change.

Paired with MOOT_MGR_INTERFACE.md 6.0.1.

### 6.0.2 -- 2026-10-25

6.0.2: PATCH (S-103/S-107): moot-mgr's own estateUUID wire string and hosted/provenance key are uppercase hyphenated in both ports; the Rust formatter moves from lowercase. Daemon row UUID text belongs to the daemon and passes through the union unchanged; a lowercase local UUID is not a lookup alias. Twin tests provisionWireEstateUUIDIsUppercaseHyphenated and provision_wire_estate_uuid_is_uppercase_hyphenated pin the production payload and exact hosted key.

No migration is required: the hosted map is in-memory. Merge behaviour is unchanged.
Paired with MOOT_MGR_INTERFACE.md 6.0.2.

### 6.0.3 -- 2026-10-25

6.0.3: PATCH (S-83; K-617, K-619, K-620, K-621). One strict UTF-8 rule for the local control channel in both ports: the line is validated, never replaced, and a leading byte-order mark is kept as content and refused as an unknown verb (§15). Swift `stop()` shuts the listener down, wakes accept where needed, and waits for the accept thread to exit; Rust's stop remains the existing join (§12). The Rust read API drops a request head that is not valid UTF-8 with no response, and the Swift listener refuses an undecodable head the same way (§13). K-617 is accepted on review: the tests pin the observable outcome and no production seam is added to the private line reader. §12 records the limit of the shared lifecycle: Rust serves inline on the accept thread and Swift does not, so an in-flight control request is waited for in Rust only.

### 6.0.4 -- 2026-10-25

PATCH, lifecycle clarification and source sync. §12 corrects the Rust join's scope:
it waits for an in-progress request's read, dispatch and response write, but only
the read has a 2 s deadline; neither the whole request nor stop has that bound.
Swift's listener is nonblocking with a 20 ms readiness poll, so completed stop
does not depend on a self-connect or on its pathname remaining present or
unrebound. Stop attempts shutdown before close, waits for actual per-start thread
completion off the cooperative pool and retains the listener descriptor until
that wait ends. §15 records blocking accepted streams in both ports. The strict
UTF-8/BOM control-line rule and S-83's K-617 acceptance without a private-reader
production seam are unchanged. This clarification makes no reproduction or test
execution claim.

No migration is required: no stored state, wire format or public symbol changes.
Paired with MOOT_MGR_INTERFACE.md 6.0.4.

### 6.0.5 -- 2026-10-25

PATCH, paired metadata sync with MOOT_MGR_INTERFACE.md 6.0.5, whose §5 records
the test-only bounded GCD SSE reader and five added regression tests. §9 and
§13's production SSE behavior are unchanged. No production API, wire format,
stored state or migration changes.

### 6.0.6 -- 2026-10-25

PATCH (K-682, K-683; S-127). §12: Swift `stop()` of the control channel now also
waits for every control request accepted before the accept thread exits to return
from serving it: its read, verb dispatch and reply attempt, so no accepted verb is
still running when `stop()` returns. A reply is not guaranteed: a failed read returns
with none, and the Windows expired-read exception (§15) is unchanged. The statement that the
two ports differ beyond the accept thread is replaced by one shared wait rule for
accepted control-channel requests, and its limits are stated: it does not drain HTTP
read-plane connections or a retention pass, and no total deadline is added (only the
2 s request read is bounded). Rust's production inline serve and join are unchanged.
§12 also records that a `start()` during a suspended Swift stop is a no-op. §15 names the
accepted-stream handoff order, including restoration failure. Public signatures are unchanged: `stop()` stays `async`, and
Rust's `stop(&self)` is the same. The internal test seams are documented in
MOOT_MGR_INTERFACE.md 6.0.6 and add no public symbol. No wire format, stored state or
migration changes.

Paired with MOOT_MGR_INTERFACE.md 6.0.6.

### 6.0.7 -- 2026-10-26

PATCH (K-714, S-165). §12: the Rust control channel's accept loop now checks `running`
before each nonblocking accept and serves whatever that accept returns. Before this, the
check ran after accept, so a connection the accept returned after a stop cleared
`running` was dropped unserved, while Swift's accept thread served it. Both ports now serve
such a connection, and the shared wait rule covers it in both; that rule's paragraph is
unchanged. §15 is unchanged: the Windows expired-read exception is the same, and the same
check-before-accept order now applies on Windows. The internal test seams, one per port,
are documented in MOOT_MGR_INTERFACE.md 6.0.7 §3, and each has a paired test: the Rust
`stop_serves_connection_held_between_accept_and_serve` and the Swift
`ControlChannelLifecycleTests.stopServesConnectionHeldBetweenAcceptAndServe`. No public
symbol, wire format, stored state or migration changes. This entry makes no test-run claim.

Paired with MOOT_MGR_INTERFACE.md 6.0.7.

### 6.0.8 -- 2026-10-26

PATCH: wording only. The 2.6.0 and 5.2.0 history entries and the §16 open-ruling note are reworded to cite ids and versions only; R-79, R-14, K-596 and every version fact are unchanged. No normative change; no public symbol, wire format, stored state or migration changes. This entry makes no test-run claim.

Paired with MOOT_MGR_INTERFACE.md 6.0.8.

## 7.2.12 -- 2026-11-11

- 2026-11-11 — agent-ad39c0f8031cff6b7 (mgr-test-groups; no K or R id in the order): moot-mgr Swift tests split by path into the unit group (Tests/MootManagerTests, 78 declarations) and the integration group (Tests/Integration/MootManagerIntegrationTests, 180), with shared helpers in Tests/MootManagerTestSupport; the same 258 declarations, moved without body change. SPEC and INTERFACE describe the layout; AGENTS updated; comment anchors re-pointed to the moved SPEC lines.

## 7.2.13 -- 2026-11-12

- 2026-11-12 — agent-ae9cb0c67ba278f51 (no K or R id in the order): five NewEstatePosture Swift tests (the custody account directory, gate f with its three cases, and the three rule P resolution tests) move, bodies unchanged, from the unit group to the integration group, which is filesystem-bound under rule 11. Package.swift declares MootManagerIntegrationTests only when GROUP=integration. The INTERFACE and AGENTS counts now read 73 unit and 185 integration declarations.

## 7.2.13 -- 2026-11-12

- 2026-11-12 — agent-ad1af89ea21e87a4f (R-14, R-1): moot-mgr test groups split for Rust; the SPEC test cites follow the moved paths, and the T14 fatal-line test cites MOOT_MGR_INTERFACE:585 with the one-shot fatal line. Comment and doc lines only in the last two commits. No public surface change.

## 7.2.14 -- 2026-11-12

- 2026-11-12 — agent-a2c3f5eb69f218867 (R-190, R-14): moot-mgr tests move between test groups, bodies unchanged. The R-190 total-deadline tests move to a new validation group in each port (Swift target `MootManagerValidationTests`, declared only under GROUP=validation; Rust `tests/validation`, declared test = false). ManagerConfig scratch-directory tests move from unit to integration in each port. Swift's fake ARIA daemon moves to MootManagerTestSupport so both groups reach it. Docs give the three-group counts (Swift 69/187/2, Rust 123/136/3).

## 7.2.15 -- 2026-11-12

- 2026-11-12 — agent-ac4538d98bf1b0e26 (no K or R id): the four Rust body-cap vectors of the moot-mgr daemon client run over in-memory bytes through the private read_capped_response, which get_capped now calls on its socket; the wire behaviour and the vectors' assertions are unchanged, and the inline unit group drops four tests from its real-resource count (39 to 35).

## 7.3.0 -- 2026-11-13

- 2026-11-13 — mgr-spec-17 (R-356 step 4, R-358, R-359, R-363, S-515 to S-517): MOOT_MGR_SPEC §17 states the Community features moot-mgr provides, the manager lane, the no-grant page policy, the review features on provider 1.3.0, and start and stop through the service manager.

## 7.3.1 -- 2026-11-13

- 2026-11-12 — agent-aef2d261e6411aeca (S-501, K-742): moot-mgr's Rust admin plane mints GeniusLocusKit's NewEstateDatabase token from the storage or path before the drawer store opens, and passes it to provision.

## 7.4.0 -- 2026-11-14

- 2026-11-14 — agent-a2170a38edb3e9c57 (S-523): moot-mgr creates estate databases through a new-database token: makeStorage returns it, with new SQLite and new in-memory constructors in Swift and Rust, and source refusals match across both ports.

## 7.5.0 -- 2026-11-14

- 2026-11-14 — agent-a84e88be2e32db383 (no K or R id named; settled S-527 item 4): MOOT_MGR_INTERFACE's manager-lane rows and MOOT_MGR_HTTP_API's manager-lane verbs now cite the settled item that names the Rust follow-up; the Swift test counts in the moot-mgr guide are corrected to the current declarations. No behaviour change, and no SPEC section changes.
- 2026-11-14 — mgr-spec-17-1-settled (S-522, S-527): MOOT_MGR_SPEC section 17.1 states that moot-mgr proves the password and the daemon proves its verifier (SCRAM-SHA-256), and the first-party provider documents state the four admitted tuples for the manager session.
- 2026-11-14 — mgr-lane-set-docs (no K or R id named; settled S-527 item 4): MOOT_MGR_SPEC's two Rust port-gap notes (the lane client, and the Rust client following the Rust daemon lane) cite the settled item that names that follow-up; wording only, and no behaviour or INTERFACE section changes.
- 2026-11-14 — agent-a1875aaf7e3befbc3 (no K or R id named; no settled item): moot-mgr's admin-plane source-database helpers (newSQLiteDatabase, newInMemoryDatabase) and the SourceDatabaseRefusal type move out of EstateAdmin.swift into their own files, with no behaviour change; the INTERFACE Admin engine table's Provision row cites the new file lines. No SPEC section or public-surface change.

## 7.6.0 -- 2026-11-14

- 2026-11-14 — agent-a431b414c257bf41f (no K or R id named; settled S-554, S-527 item 4): moot-mgr's served /app.js is composed from the parts app.parts lists (app.js, then modules/lanePanel.js), by gen_static_assets.sh and by a new rust/build.rs under the same refusals; the lane page code moves to modules/lanePanel.js with no change to its statements, and the manager-lane client and the lane/* verb handler move into their own Swift files (ManagerLaneClient+Defaults, ManagerLaneWire, URLSessionManagerLaneTransport and others, HTTPReadAPI+LaneControl); MOOT_MGR_INTERFACE and MOOT_MGR_SPEC name the new files, and the public twins are identical to their sources; no SPEC section changes beyond the file names, and the public surface is unchanged.
- 2026-11-14 — mgr-spec-dashboard-parts (no K or R id named; settled S-554): MOOT_MGR_SPEC names the composed served /app.js (the parts app.parts lists, joined in order, with app.js first) and the Rust build.rs that composes it, and drops the EE-only commit id from its two section 5.6 citations; SPEC text only, and the published twin is identical to its source.

## 7.7.0 -- 2026-11-14

- agent-a7e16a8e57ebda27b: moot-mgr Rust: R-14 twins for the new SQLite database refusal and fresh-path token (Added: fn new_sqlite_database_for_test (apps/moot-mgr/rust/src/estate_admin_test_support.rs))

## 8.0.0 -- 2026-11-15

- 2026-11-15 — agent-a3e61685ea1bb107b (S-555, S-572, S-573, S-577): moot-mgr keeps the verified lane session token, pings with it on the 5-second automatic check, clears it on any failed held-token ping, and serves the last lane result at GET /api/lane on the Swift host; MOOT_MGR_INTERFACE and MOOT_MGR_HTTP_API carry the route and the rule, and the Rust host answers the lane verbs as before.
- 2026-11-15 — mgr-keepalive-spec (S-573, S-577): MOOT_MGR_SPEC §14 and §17.1 state the held-token ping rule, with a failed ping of any kind, lane_unreachable included, dropping the token; the next-major list gains the keep-alive item; no code changes.

## 9.0.0 -- 2026-11-15

- 2026-11-15 — agent-a8f29d71f3c1a5b71 (S-555, S-572, S-573, S-577): the manager lane client takes one FIFO lane lock per client, so lane verbs and the automatic check never interleave; a stop latch keeps the automatic check silent after an unverified finish failure until a user verb called after it runs; user verbs feed their checks to the keep-alive policy; a failed ping on a fresh token clears that token.

## 9.0.1 -- 2026-11-15

- 2026-11-15 — agent-adab181e284b429ae (fixes agent-a8f29d71f3c1a5b71#1, small-files): the manager lane client's lane lock, stop latch and user-verb runner move from ManagerLaneClient.swift into ManagerLaneClient+Lane.swift, with the lane test file renamed to match; the code moves unchanged and its stored state stays in the actor; no behaviour change.

## 9.1.0 -- 2026-11-17

- 2026-11-16 — agent-a900e4c3970bf5e98 (S-609): moot-mgr's two new page modules get node tests in DashboardAssets/tests/. laneCall.test.mjs pins the token gate and the 200, 401, 404 and 502 mapping, with a fetch failure; hostedEstatesPanel.test.mjs pins the refresh rendering, the clearing of rows on a failed refresh, and the button state. Test-only change; no product line changes.
- 2026-11-16 — mgr-cs-lane-call-spec (R-356, R-369, S-572, S-577): MOOT_MGR_SPEC §14 and §17.1 now state the Swift lane method call (one call at a time under the lane lock; a 1 MiB reply cap that fails `reply_too_large`; one exchange and one resend on `token_invalid`; no send after an unverified `finish` failure until a user lane verb), feature 3 at `GET /api/lane/hosted-estates`, and the `/api/lane/` gate for GET and POST alike (Origin, then the constant-time bearer token, else 401). Documentation of the behaviour as landed in the moot-mgr lane work; no behaviour change. The EstateEncryption public twins follow the S-594 command mapping.
- 2026-11-17 — agent-a9d2e38a1180b1d38 (R-370, R-354, R-363, S-515 items 2-4, F-1, F-2): moot-mgr's gated lane routes for recall, contradictions, fact review and proposal review (features 4, 12, 13, 14) and their page panels; review outcomes come from the request moot-mgr sent, not the reply's echo; the review lists ask the daemon for its largest limit (500) and say when a list may be cut; a refusal code on the gated routes passes only from the known-code list; the token compare takes no length short-circuit. MOOT_MGR_INTERFACE rows and tests match. Moot-mgr behaviour as landed; the Rust port keeps its documented gap (BUG-17).

## 10.0.0 -- 2026-11-17

- 2026-11-17 — mgr-cs-recall-review-spec (R-363, R-369, S-515, S-527): MOOT_MGR_SPEC §17 states the Swift review features 4, 12, 13 and 14 over the lane: the route gate (Host, Origin, body, then the bearer token), the 500-row lists with their partial-list signs, the counts the page shows, one lane call per route and one POST per checked row in bulk actions; the port-gap paragraph names their lane calls as the exception to reading through §13's proxy. Documentation of the moot-mgr G1 work; no behaviour change.
- 2026-11-17 — agent-a5dc19cfd88a7ca6c (no K or R id): MOOT_MGR_INTERFACE anchors re-pinned to the tip (the estate setup routes, the lane keep-alive and GET /api/lane, the gate, auth and connection rows, the gated-routes row at HTTPReadAPI.swift:550-553, and the DashboardAssets app.js cites); the estate routes row says lifecycle state. Documentation only, both twins; Doc-Level patch.
- 2026-11-17 — mgr-cs-estate-setup-spec (R-370): MOOT_MGR_SPEC (reference and public twin) records feature 2 estate setup as landed: feature 2 joins the Swift port-gap list and the lane-call list, §17.1 says estate setup's Community calls carry no provider tuple, and new §17.7 describes inspect, create and open, recover's two gates, migrate with progress and cancel, reply rules, refusal codes and today's daemon refusals. Documentation only; Doc-Level minor.
- agent-a82d6ba2e08291d85: moot-mgr: estate writes clear the offered set, and migrate accepts only an offered plan id (Perkins B, C)
- 2026-11-17 — mgr-cs-estate-setup-hardening-spec (no K or R id): MOOT_MGR_SPEC §17.7 (reference and public twin) states the hardening landed: the recover confirm is a page step and the offered set is the server gate; every estate write (create, open, migrate, cancel, recover) clears the offers before its reply is read; migrate accepts only the offered plan id. Documentation only; Doc-Level minor.
- 2026-11-17 — agent-af42d1db19280a849 (no K or R id): moot-mgr's Review Center: six /api/lane/review routes (dashboard, session, apply, reverse, resolve-duplicate, complete) over the Community review tools, the review page panel, and INTERFACE rows; a read records its offer only when no review or estate write overlapped it, and an estate write records only its own reply. Swift port only; the Rust port answers 404 for these routes (BUG-17, on the Rust owed list).
- 2026-11-17 — mgr-cs-review-center-spec (R-354, R-358, R-363, R-370; S-515 item 2): MOOT_MGR_SPEC §17 records the Review Center (feature 6) as landed: Swift serves it under `/api/lane/review` behind the lane gate; §17.1 states the review write offer and in-flight rules; §17.2 notes that today's daemon session read reports no `skippedCount`; §17.7 restates the read/write offer rule; §17.8 describes the six review routes, their bodies, the confirm steps, the reply and refusal handling. ESTATEENCRYPTION_SPEC marks the Rust key custody row external, because its paths sit inside the package. Documentation only; Doc-Level minor and patch.

## 10.0.1 -- 2026-11-17

- 2026-11-17 — agent-a8011f454e9d9f625 (no K or R id; SPEC §17 features 7-9): moot-mgr's HTTP read plane serves the LAN control, Obsidian sync and transfer routes under `/api/lane/` behind the lane gate, with their payloads, offers and reason codes, and its page shows them in three panels; a failed or unreadable review or estate read clears its offer. Swift only; the Rust port answers 404 for these routes (INTERFACE BUG-17). Doc-Level minor.
- 2026-11-17 — mgr-cs-service-spec-launchagent (S-625, R-359): MOOT_MGR_SPEC §17.4 states the macOS LaunchAgent as the installer writes it, RunAtLoad and KeepAlive both true, in the user's GUI domain; stop is bootout, start is bootstrap then kickstart. Doc-Level patch.

## 10.1.0 -- 2026-11-17

- 2026-11-17 — agent-adcfe9005f21cea31 (S-625, R-359): moot-mgr starts and stops the daemon's launchd job (MOOT_MGR_SPEC 17.4, feature 11) through a launchctl seam with its time and output bounds: GET /api/lane/service and POST /api/lane/service/start and /stop, with five service codes and the page's service control panel; Swift port only. Doc-Level minor.
- 2026-11-17 — mgr-cs-lan-obsidian-transfer-spec (R-369): MOOT_MGR_SPEC 17.9 adds LAN control, Obsidian sync and transfer (features 7 to 9): their routes, bodies, typed paths, refusal codes and the daemon's current gaps; the replies in 17.7 to 17.9 state moot-mgr's own reply rule with no ruling cited. Doc-Level minor.

## 10.1.1 -- 2026-11-18

- 2026-11-17 — mgr-g5-spec-and-external-markers (no K or R id; settled S-625): MOOT_MGR_SPEC § 17 says Swift serves feature 11 under /api/lane/service behind the lane gate, with launchctl on the daemon's LaunchAgent, and the port-gap list names feature 11; the slow-18 report marks its external tooling paths. Doc-Level none.
- 2026-11-17 — agent-a26a59174f193ada7 (no K or R id): the moot-mgr Swift tests LanePathBookmarkTests and the HTTPReadAPI LanStatus, ObsidianStatus and TransferExportScopes suites move to the integration group; the shared lane fixtures move to MootManagerTestSupport; INTERFACE §5 inventory rows and group counts follow the move. Moves and test-support only; no assertion changed; no SPEC section touched.

## 10.2.0 -- 2026-11-18

- 2026-11-18 — mgr-spec-skipped-count (no K or R id): MOOT_MGR_SPEC §17.2 says a contract 1.2 daemon sends skippedCount on every review session reply, and the page shows it when present; public twin regenerated.

## 10.2.1 -- 2026-11-18

- 2026-11-18 — agent-a2727c037426d5f36 (no K or R id): moot-mgr's currentIdentity test moves to the integration group and the SystemLaunchctl timeout test to validation; productionPathIsFixed is dropped, its assertion already in productionValues; INTERFACE section 5 counts follow.

## 10.2.2 -- 2026-11-18

- 2026-11-18 — mgr-s619-accept-spec (S-619, R-369): MOOT_MGR_SPEC §17.3 proposal review says Approve sends moot_review_tunnel accept, the manager lane reviews as the user (ARIA_MCP_INTERFACE, security boundaries for review), and accept activates the proposed tunnel. The refusal sentence and its 'daemon closes that gap' note are removed. The SPEC text lands from an orc tree (R-369); the public twin is identical.

## 10.3.0 -- 2026-11-19

- 2026-11-18 — agent-af27f3a8aceaba8fd (S-619 item 4, R-370): the moot-mgr proposal accept test is now proposalAcceptForwardsOneCallAndReportsReplyState (it replaces proposalAcceptIsRefusedByTodaysDaemon): eight cases vary the request id, lowercase an uppercase id, ignore an echoed tunnel and decision, and read withdrawn and contested only as JSON booleans; each case asserts one exact moot_review_tunnel call and a 200 answer with the request's id and decision. The INTERFACE proposal-review row and its test inventory row drop the old refusal and say the manager lane reviews as the user, in both twins.

## 10.3.1 -- 2026-11-19

- 2026-11-19 — ce-doc-sha-leaks-19b0 (Orc ruling #36573): the public reference changelogs and two INTERFACE documents no longer name commits that exist only in the private repository; each sentence keeps its meaning, and the one test-record anchor that named such a commit now gives its develop date and request. Documentation only, both twins.

## 10.3.2 -- 2026-11-19

- 2026-11-19 — ce-doc-sha-leaks-carry (Orc ruling #36573): completes the earlier cleanup of commit references that exist only in the private repository, which the first change left in the SubstrateKernel, moot-bridge, moot-mgr, LocusKit and FactExtractionKit changelogs; the GeniusLocusKit and GeniusLocusKit architecture changelogs lose the same references, and the moot-mgr interface's test-record anchor now gives its develop date and request. Documentation only, both twins.

## 10.4.0 -- 2026-11-21

- 2026-11-20 — mgr-job-interrupted-spec: The moot-mgr specification lists the job-interrupted failure code among the codes the transfer page shows.

## 11.0.0 -- 2026-11-22

- 2026-11-18 — agent-a4484430aa5582919 (S-641; Kong #34705 findings 1-3 closed): the moot-mgr keep-alive and lane-client tests that run code on a task or thread move to the integration group, and the Swift SCRAM suite moves there too, reading the shared fixture at run time; the Rust SCRAM tests embed the same fixture with include_str!, so they stay unit. The INTERFACE keep-alive test row names its real threads and tasks, and the §5 counts (378 unit, 309 integration, 3 validation, 690 Swift) match the files.
- 2026-11-18 — rust-half-docs (S-529, S-533, S-538, S-547, S-549, R-364): the Rust half of moot-mgr closes its daemon gap lines in the design documents.
- 2026-11-20 — rust-half-docs (R-364, R-369 item 3, S-529, S-533, S-538, S-539, S-563; Kong rust-half-docs#1): the spec set states the Rust half as built: the Rust community half and manager lane (MOOTX01_CLI_SPEC §5.18 and §5.23, D-23), the Rust resident vault sync (VAULTKIT_SPEC), the stable first-party provider and community hook on the manager lane (ARIA_MCP_SPEC §12.5, §13), the Rust manager-lane client (MOOT_MGR_SPEC §14, §17) and the Rust default host (§5.23: the dispatcher always holds its default estate). Open: the LAN paragraph's ledger-count sentence is a comment finding for orc (rust-half-docs#1).
- 2026-11-21 — agent-a6bf3c22b307c7263 (no K or R id recorded): the moot-mgr interface's fatal-line row names the tests that spawn the built binary. Three sit in the Rust binary test file, which runs on Unix only: two Rust-only tests and the Rust twin of the Swift one-shot test; the Swift-only list no longer includes that one-shot test. The change is documentation only, and both copies of the interface carry it.

## 11.1.0 -- 2026-11-22

- 2026-11-21 — agent-a1e828ef5e5d99b7e (no K or R id recorded): moot-mgr passes the job-interrupted transfer reason to the dashboard with its own text, and the waiting state keeps the reason.

## 12.0.0 -- 2026-11-28

- 2026-11-22 — sppnlolnzlrqrpzpktnpltrlpzmwptvo (moot-mgr, v5.4 carry ff2 and the R-370 comment cites; fixes v54-backlog-moot-mgr#2): the fatal-line test T7 and the three R-326 custody gates (d1, d3, g3) run in-memory, with the malformed key item planted in the test's shared store, so no enabled test reaches a Keychain; the Swift T7 asserts the key store's reason and the redaction of an error that names a path is proved by T7b; the Community reply comments no longer cite R-370 and say what the reply carries.
- zptrpuxsyntlusprzvrurqsrpvmpxuno: moot-mgr: header whitespace is SP and HTAB only, and Rust timestamps come from PersistenceKit
- wtxsnlskptxtmkqzuxyuqsyzvklnnuqu: moot-mgr: request head parsed the same way in both ports
- rslquylwrtqvumpyzwskrlvlmvtxvtzl: orc: header-ows spec lines and public copies. LOOPBACKHTTP_SPEC states the hardened head read (only CRLF ends a line, names as written with ASCII-only folding, nil for a bare CR or LF, obs-fold, an empty name or SP/HTAB before the colon) and its test counts. MOOT_MGR_SPEC puts the header-name token check ahead of Host, Origin and body, adds the malformed-head no-response rule for both ports, and states the Bearer scheme is matched without ASCII case. The public copies of both SPECs and of LOOPBACKHTTP_INTERFACE are regenerated.
- xmkrpoonnvowkumuqkssrynlxuuyslvq: moot-mgr: non-token header names and invalid Content-Length get no reply in both ports; destination-exists passes through as a transfer reason
- vlxoxuusvrykqwwnxsoskqsxtwmntkmn: moot-mgr: Swift host-start key error names the estates path (fatal line redacts it, T7 parity); SPEC: a non-token header name gets no reply in both ports
- oxunvozpzlvownpytuwnzlwkzuyxywmz: moot-mgr: topology view B groundwork (Rust SSE live tail with T14a/T14b twins, GET /api/topology/estates topology-v4 estate list, saved default topology view, view switcher with B as its one entry, pure atlas model); INTERFACE re-cites LoopbackHTTP's shared head parse. Doc-Level minor.
- slmuxqvuzmzolxqlrywppusxlvpsuvkz: moot-mgr: topology view B on the v4 levels in both ports; v3 renderer and drill removed
- rumyzxmmoyplmyqqvyzkkvuxnpxlumru: moot-mgr: topology view A on the v4 levels in both ports, as a second entry in the view switcher. A reads the same v4 routes as B and switches with B on the fly, keeping the place in the estate. "a" is a valid default view (TopologyDefaultView.views is b and a; the fallback stays b), and a Make-default button sets the shown view as the default. The pure area modules of A carry node tests, including a withheld-name audit at scale 1 and 4; rooms open to unnamed chest groups. A is served from DashboardAssets/area through atlas.list; StaticAssets.swift regenerated. SPEC sections 14 and 17.1, INTERFACE sections 1 and 5, HTTP_API, README and the management GUI spec name the second view, the a value and the button. Doc-Level: minor (additive: a new view id and a control; nothing leaves the wire).
- tluvmxppwmxlltqnstvmwlwwvrqqrpop: moot-mgr: R-370 tunnel review reply reads nothing from the empty reply; job-interrupted sentence asks for a new plan
- rpmnktwrnlpxxyztlkvquopoutsnnsky: orc: R-370 in ARIA_MCP_SPEC (a v2 write reply carries only what the server minted, chose or changed; moot_file_memory answers one line; the scored reclassify apply refuses a duplicate source id); the manager lane takes a capability only the first-party authenticator issues (ARIA_MCP_SPEC, FIRST_PARTY_PROVIDER_INTERFACE, MOOTX01_CLI_SPEC); MOOTX01_CLI_SPEC: interrupted transfer jobs, dream refusals exit 1 in both ports while any other Rust fact-extraction error is logged and the run goes on, the Swift no-stamp serve text and re-anchored ServeCommand cites; MOOT_MGR_SPEC daemon gaps; the embedded installer bundle regenerated for the AriaMcpKit selected release; every public twin regenerated on the set's merge
- vuwswnnwzxslmsuoywkqsqvulmwouqwn: moot-mgr: remove dead code in the lane review payloads
- qsoxvryplzowpzrvsnzmrxkuokvqzmmr: moot-mgr docs: re-pin install-reuse and AriaMcpKit cites; drop drift items no longer true

## 12.0.1 -- 2026-12-09

- upslvzvzqzkuzopuqnsxnsooksrtsnuz: land upslvzvzqzkuzopuqnsxnsooksrtsnuz (zone/moot-mgr)
- slnyzqllvtorszqyonqrutvrntqoztpl: land slnyzqllvtorszqyonqrutvrntqoztpl (zone/moot-mgr)
- wrqpomklkxrvzqmyyzxkxpywqovunxwz: land wrqpomklkxrvzqmyyzxkxpywqovunxwz (zone/moot-mgr)
- mtmtplrmtxvzlwtwnrkssqtptpytlwtx: land mtmtplrmtxvzlwtwnrkssqtptpytlwtx (zone/moot-mgr)
- vylmlxnzmqktkyopusoozznrkozokvou: land vylmlxnzmqktkyopusoozznrkozokvou (moot-mgr)
- xtmtrvnnunownpkzmyxrooyvtrloosqm: land xtmtrvnnunownpkzmyxrooyvtrloosqm (moot-mgr)

## 13.0.0 -- 2026-12-10

- psytrrqozxvourkvukqkpspqnlspyspz: moot-mgr: a new estate is stamped with the caller's now in both ports.

## 13.0.1 -- 2026-12-10

- srysztoulpnrqpkkvlsmtqukystruoyx: land srysztoulpnrqpkkvlsmtqukystruoyx (orc)

## 13.0.2 -- 2026-12-10

- mpuwqtvvsyzoxovkkvvlmsxulruywmsl: moot-mgr: provision stamps a new estate in whole seconds from the route's clock, in both ports

## 13.0.3 -- 2026-12-10

- npxkkpnrzmvykqksoosqznxzsxprzxll: land npxkkpnrzmvykqksoosqznxzsxprzxll (orc)

## 13.0.4 -- 2026-12-14

- ymlrtvrpmysuuvslzmvykkwnnrurvlpl: land ymlrtvrpmysuuvslzmvykkwnnrurvlpl (moot-mgr)

## 13.1.0 -- 2026-12-15

- rqmonwsnluwzsqrouxvloqoxvysuxuxx: feat(moot-mgr): an admin-plane SQLite provision refuses an estates directory at or inside the install tree (ADR 0103)

## 13.1.1 -- 2026-12-15

- pxwwwtplpqktmynqwmsrqlpmyoyuspyz: fix(moot-mgr): the Rust shipping posture tests use the one LocusOnly request helper in new_estate_posture_tests::support; the private copy goes

## 13.1.2 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 13.1.3 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)

## 13.1.4 -- 2026-12-28

- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
