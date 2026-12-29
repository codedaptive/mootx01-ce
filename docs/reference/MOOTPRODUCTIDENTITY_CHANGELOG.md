# MOOTPRODUCTIDENTITY changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries from the kit changelog


One line per accepted request. Contract documents: docs/reference/MOOTPRODUCTIDENTITY_SPEC.md and _INTERFACE.md.

- 2026-10-23 — mpi-twin-names-k420 (K-420): four Rust test names follow their Swift twins under R-14 (`fact_extraction_keys_*` and `seed_writes_the_path_with_slashes_unescaped`), no behaviour or count change; SPEC/INTERFACE 3.5.3 (PATCH), AGENTS 0.16.3.
- 2026-10-23 — mpi-i2-twins (K-301, K-403, K-404, K-405): both ports check the same I-2 rules with paired rejection tests and no queue-label exemption, Rust's unreadable-seed twins assert the kept modes and its absent signal-log case includes an unrelated key; the remaining three port-difference notes gain R-235, and the three one-port coverage notes (C-5 sync-tier, C-6 writer `/`, C-8 `native_package`) gain `BUG K-403`, `K-404` and `K-405`, and live source references and counts are refreshed (R-235 item 4); SPEC/INTERFACE 3.5.1 (PATCH), AGENTS 0.16.1.
- 2026-10-23 — mpi-twins-k403-405 (K-403, K-404 and K-405 closed): both ports pin the sync-tier service for a non-empty tier, the writer's raw `/` bytes, and the `native_package` present, absent and empty cases, each as an assertion inside its paired test (R-14; no test added, counts unchanged at 106 Swift and 133 Rust); SPEC/INTERFACE 3.5.2 (PATCH), AGENTS 0.16.2.
- 2026-10-23 — mpi-signal-log-settings (K-300): `Settings` in Swift gains `signalLog` and `signalLogRun`, read under B-8a in both ports (R-236; Rust already read both keys), with five twin tests per port (`signalLogKeys_*` and `signal_log_keys_*`); the K-300 labels leave SPEC, INTERFACE and AGENTS; SPEC/INTERFACE 3.5.0 (MINOR), AGENTS 0.16.0.
- 2026-10-22 — mpi-install-dir-relative (K-269): `install_dir` / `installDirectory` return an absolute directory for a relative input in both ports (R-215; Rust joins the working directory, Swift the URL's recorded base), with four relative-input tests per port; I-10 lists its two groups of contract difference (R-235); BUG K-301 and K-300 labels added to the untested and signal-log notes; SPEC/INTERFACE 3.4.0 (MINOR), AGENTS 0.15.0.
- 2026-10-22 — db-create-cleanup-parity-2: adds `Storage.identityFolder` / `storage::IDENTITY_FOLDER` (`identity`), the per-user folder for the federation identity key files (R-219 item 2), in both ports with fixture leaf `storage.identityFolder`; the constant only, nothing reads it; SPEC/INTERFACE 3.3.0 (MINOR), AGENTS 0.14.0.
- 2026-10-22 — mpi-swift-scan-parity (K-298): Rust gains `read_scanned_source`, a wrapper over `fs::read_to_string` that keeps every BOM, and the reader is now twinned by `scanned_source_reader_and_classifier_strip_exactly_one_leading_bom`; C-4 names eleven scan tests in each port with no "Swift only" reader note; SPEC/INTERFACE 3.2.1, AGENTS 0.13.1.
- 2026-10-22 — mpi-swift-scan-parity: applies R-214 (K-266, K-267): both root-literal scans match Unicode scalars byte-exactly at every step, without normalization or canonical equivalence; both trim the same nineteen scalars, split on LF keeping carriage returns and the empty line after a trailing LF, and strip one leading U+FEFF in the file classifier with neither reader stripping it; C-4 names eleven Swift and ten Rust tests, including four new scalar classifier twin pairs; SPEC/INTERFACE 3.2.0, AGENTS 0.13.0.
- 2026-10-22 — mpi-k171-rust-scan: Rust now enforces the spelled-once rule with a repo-relative root-literal scan, three classifier tests and one file-text BOM test (five tests); one leading U+FEFF is stripped per file, as Swift's reader does; both trim Foundation's nineteen-scalar `CharacterSet.whitespaces` set, but Rust matches by scalar and Swift by `Character`, so grapheme-boundary effects, including combining marks adjacent to `//` or a root literal, can classify a line differently; K-171 closed, D-6 and AGENTS item 12 removed; SPEC/INTERFACE 3.1.0, AGENTS 0.12.0.
- 2026-10-21 — mpi-port-parity-b: empty-topic logging category returns the module in both ports (K-170); installDirectory keeps the canonical spelling of an existing executable in both ports (K-172); seven public constant values lose their hyphens under R-173 (K-173); SPEC/INTERFACE 3.0.0 (MAJOR; D-2, D-12, D-13 removed from SPEC § 10.1 under R-164 item 3), AGENTS 0.11.0.
- 2026-10-20 — mootai-wire-in-3: SPEC body lib.rs anchors moved (K-167); open defects D-2/D-6/D-12/D-13 carry K-170..K-173 (R-164 item 7); SPEC/INTERFACE 2.0.1, AGENTS 0.10.1
- 2026-10-20 — mootai-wire-in: removes the Rust settings field for the deleted extraction worker; installed worker_executable keys remain parseable and preserved by the writers and seeder; SPEC/INTERFACE 2.0.0 (MAJOR public-field removal), AGENTS 0.10.0.
- 2026-10-19 — identity-seeder-defects-eacces: Swift removeValues now refuses an unsearchable config directory or a non-directory path component with the write-failure reason, as Rust does (V17, V18); SPEC/INTERFACE 1.6.1.
- 2026-10-19 — identity-seeder-defects-followup: writers keep the file mode and write through config.json symlinks (resolve first, 40-hop cap); SPEC/INTERFACE 1.6.0, AGENTS 0.9.0.
- 2026-10-16 — seeder-unreadable-config round 2: the shipped config.json readability rule is ported into both ports (SPEC B-8a, same verdicts); the seeder refuses rather than replaces a non-object root, refuses unreadable, empty and non-object-daemon files (B-14, D-7), and D-14 is fixed (R-65); SPEC/INTERFACE 1.4.0, AGENTS 0.7.0.
- 2026-10-16 — comment-trim: comments in both ports now state current behaviour only (history, other-port narration and restatements removed; stale D-3, D-4, D-10 comments corrected); SPEC/INTERFACE 1.2.1, AGENTS 0.5.1.
- 2026-10-16 — seeder-unreadable-config: the settings seeder in both ports leaves an existing config.json it cannot read untouched and reports failure (Swift false, Rust Err); D-8 fixed, D-14 recorded; SPEC/INTERFACE 1.3.0, AGENTS 0.6.0.
- 2026-10-21 — mpi-port-parity: Rust empty logging topic fixed (K-170), Swift installDirectory keeps /private (K-172), seven values renamed words-joined under R-173; SPEC/INTERFACE 3.0.0.
- 2026-10-24 — test-migration-MootProductIdentity: MootProductIdentity's four Rust integration-test files run as one program (the same 133 tests); the two Swift scans that guard against hard-coded product root names run in 2-3 s instead of about 27 s, with the same rule and expectations; test paths no longer name lab or user folders (MOOTPRODUCTIDENTITY_SPEC and MOOTPRODUCTIDENTITY_INTERFACE 3.5.4). Test and doc only; no API change.
- 2026-10-26 — mpi-comment-fidelity-3: MootProductIdentity source comments now describe what the code does; SPEC and INTERFACE 3.5.6.


## Earlier entries, moved from MOOTPRODUCTIDENTITY_INTERFACE.md on 2026-11-11

### 4.0.0 -- 2026-11-10

MAJOR. Spelled-once (I-3, C-4) and the fixture-parity list (I-4, C-1) are checked in change review, not by tests (R-350); the source-reading tests are removed. The tests that use real files on disk (settings, installed share) move to the integration group in both ports.

### 3.5.11 -- 2026-11-10

Recorded under 4.0.0.

### 3.5.10 -- 2026-11-09

Recorded under 4.0.0.

### 3.5.9 -- 2026-11-09

- Patch, paired with SPEC 3.5.9 and AGENTS 0.16.7.
  § 7 names the test command `make test-one`; no interface surface change.

### 3.5.8 -- 2026-11-08

- Patch: Swift `keychainStringsArePinnedToTheirLiterals` and Rust
  `keychain_strings_are_pinned_to_their_literals` pin the Keychain literals. The Swift
  repo scan and every-scalar sweep carry slow reasons. Counts: 107 Swift and
  134 Rust tests on macOS. No API change.

### 3.5.7 -- 2026-11-05

- Patch, paired with SPEC 3.5.7 and AGENTS 0.16.5 (mpi-test-time-audit).
  SPEC I-3 describes the file prefilter; no interface surface change.

### 3.5.6 -- 2026-10-25

- Patch, paired with SPEC 3.5.6. Prose accuracy only: the Swift `Storage.unixDataFolder`
  line and the § 5.1 note now name LatticeLib's non-Apple pool reader, outside this
  library, as a Swift reader of the constant. No API or body change.

### 3.5.5 -- 2026-10-25

- Patch, paired with SPEC 3.5.5. Version and date only; no API or body change.

### 3.5.4 -- 2026-10-24

- Patch (test-migration-MootProductIdentity). §1 names `tests/main.rs`, the single
  integration-test program; no API change.

### 3.5.3 -- 2026-10-23

- Patch, paired with SPEC 3.5.3 and AGENTS 0.16.3 (mpi-twin-names-k420; K-420, R-14).
  Four Rust test names follow their Swift twins; no API change.

### 3.5.2 -- 2026-10-23

- Patch, paired with SPEC 3.5.2 and AGENTS 0.16.2 (mpi-twins-k403-405; K-403, K-404 and
  K-405 closed, R-235 item 4). Each of the three one-port coverage notes (SPEC § 7 C-5,
  C-6 and C-8) gains its twin as an assertion inside an existing paired test (R-14; no
  test is added): the sync-tier service for a non-empty tier, the writer's raw-byte `/`
  check, and the `native_package` present, absent and empty cases. No signature changed.
  Counts are unchanged: Swift 106 and Rust 133 on macOS.

### 3.5.1 -- 2026-10-23

- Patch, paired with SPEC 3.5.1 and AGENTS 0.16.1 (mpi-i2-twins; K-301 closed,
  R-235 item 4). § 7 C-3 now names three twin pairs with one shared I-2 rule set,
  no queue-label exemption, and a paired rejection test; the Rust normalisation
  test is `every_value_is_normalised_under_a_root` (R-14). C-6's unreadable-seed
  twins now both assert the kept mode as well as the bytes, and the absent
  signal-log twins both cover an unrelated-key config. Live labels are removed.
- § 5.1's `Settings.WriteError` bullet gains R-235. Source inventories confirm
  C-6's 69 Swift settings plus 4 readability tests and Rust's 90 settings plus
  15 library unit tests; package totals are 106 Swift and 133 Rust on macOS.
  C-7 distinguishes 11 Rust declarations from the 10 enabled on macOS. No
  production code or public interface changes.

### 3.5.0 -- 2026-10-23

- Minor, paired with SPEC 3.5.0 and AGENTS 0.16.0 (mpi-signal-log-settings; R-236 and
  K-300). § 2.10 lists `signalLog` and `signalLogRun` (`String?`, `nil` when the key is
  absent, not a string, or empty): the Swift twins of `settings::ProductSettings.signal_log`
  and `signal_log_run` (§ 3.10), which already existed unchanged. § 4's two rows now
  name the Swift field and the Rust field. § 5.1 drops its Rust-only bullet for the pair.
  § 7 C-6 counts grow to 69 Swift and 90 Rust settings tests, with five R-236 twins per
  port. Both keys are read under B-8a in both ports, and neither is gated on
  `MOOTX01_DEVELOPER`. No Rust source changed. The K-300 labels are removed, as
  R-236 authorises. Minor, because `Settings`
  gains two public fields in Swift.

### 3.4.0 -- 2026-10-22

- Minor, paired with SPEC 3.4.0 and AGENTS 0.15.0 (mpi-install-dir-relative;
  R-215, K-269, and R-235). § 3.3 `install_dir` states that the install directory
  is absolute in both ports: a relative input is taken against the working
  directory (Rust at the call; Swift from the URL's recorded base when present,
  or at the call otherwise), an existing
  path resolves its links before any `..` is folded, a missing path folds
  lexically from the joined path, and absolute inputs are unchanged. No consumer
  changes. R-235 adds the ids the port-difference notes lacked: `R-235` where a
  contract accepts a difference (§§ 2.2, 2.3, 2.10, 3.2, 3.3, 4, 5, 5.1, 5.2, 5.3
  and 6). The § 6 reason-string sentence now says
  the platform detail differs by port. The § 7 C-7 counts grow with the four R-215 tests in each port and five
  Swift-only URL tests (four with a base, one baseless): 13 Swift and 11 Rust.
  Swift's join keeps an
  absolute path as given even in a URL that carries a base, and joins a relative
  one to the base's directory as Foundation resolves it; its four tests need no
  Rust twin (R-235 item 4, first bullet).
  F-1 adds the baseless non-file relative URL case and its call-time working-directory
  read to §§ 2.3, 3.3 and the `installDirectory` concordance row: 13 Swift installed-share
  tests, five Swift-only URL tests in all (R-235 item 4, first bullet). The Swift
  package count grows from 99 to 100. Shifted live source line references in the
  companion SPEC were re-pointed; this INTERFACE cites no source line numbers.
  Audit correction: § 5.3 identifies all six retained SPEC § 10.1 entries as fixed,
  rather than implying they remain open. Earlier changelog entries are unchanged.

### 3.3.0 -- 2026-10-22

- Minor, paired with SPEC 3.3.0 and AGENTS 0.14.0 (db-create-cleanup-parity-2;
  R-219 item 2). Adds `Storage.identityFolder` (Swift, `"identity"`) and
  `storage::IDENTITY_FOLDER` (Rust), the per-user folder that holds the federation
  identity key files, to §§ 2.2 and 3.2 beside `communityDaemonFolder`. Its fixture
  leaf is `storage.identityFolder`. The constant is the only addition: nothing reads
  it, and key custody is not in this change. The SPEC's shifted source and test line
  anchors were re-pointed. Earlier changelog entries are unchanged.

### 3.2.1 -- 2026-10-22

- Patch, paired with SPEC 3.2.1 and AGENTS 0.13.1 (mpi-swift-scan-parity; K-298).
  Rust gains `read_scanned_source`, a wrapper over `fs::read_to_string` that keeps
  every BOM and fails on invalid UTF-8, which `scan_sources` calls. The reader is
  now twinned by `scanned_source_reader_and_classifier_strip_exactly_one_leading_bom`,
  so C-4 and the test inventory name eleven scan tests in each port, every one
  twinned. Earlier changelog entries are unchanged.

### 3.2.0 -- 2026-10-22

- Minor, paired with SPEC 3.2.0 and AGENTS 0.13.0 (mpi-swift-scan-parity; K-266
  and K-267). Applies R-214: C-4 states byte-exact scalar matching in both ports
  at every step, without normalization or canonical equivalence, including the
  nineteen-scalar trim. Its inventory names eleven Swift and ten Rust tests:
  four new scalar classifier twin pairs, plus the CRLF split, whitespace sweep
  and one-BOM classifier tests; the Swift reader test has no Rust twin. Lines
  split on U+000A, keeping carriage returns and the empty line after a trailing
  LF. The classifier strips one leading U+FEFF per file; neither reader strips
  a BOM. Earlier changelog entries are unchanged.

### 3.1.0 -- 2026-10-22

- Minor, paired with SPEC 3.1.0 (mpi-k171-rust-scan). Closes K-171 (SPEC's
  removed D-6): the Rust test inventory and C-4 now name the live root-literal
  scan, its two classifier twins, a comment-trim test and a file-text BOM test,
  five tests in `root_literal_scan.rs`. Rust enforces the spelled-once rule with
  repo-relative test and build-output exclusions, a pinned root, a nonzero
  scanned-file count, and the same nineteen-scalar Foundation
  `CharacterSet.whitespaces` trim set as Swift. One leading U+FEFF is stripped
  per file, as Swift's reader does; a second or later BOM remains. Rust matches
  by scalar and Swift by `Character`, so grapheme-boundary effects, including combining
  marks adjacent to `//` or a root literal, can classify a line differently (SPEC I-3).
  C-6 corrects the existing `lib.rs` unit-test count from 10 to 11, including
  `a_leftover_worker_executable_key_survives_the_writers_and_the_seeder`.

### 3.0.0 -- 2026-10-21

- Major, paired with SPEC 3.0.0 (mpi-port-parity-b). Seven public constant values
  change, as R-173 rules: the six queue labels and `services.contractHostOwner`
  lose their hyphens. Symbol names are unchanged, so a caller that matched the old
  strings must move to the new ones (`ariaHTTPAccept` and `ARIA_HTTP_ACCEPT`
  now return `com.mootx01.ariamcp.http.accept`). The values are listed in §§ 2.5, 2.9, 3.5 and 3.9.
  - `category(m, Some(""))` returns `m` in both ports (SPEC B-2; the removed D-2),
    and `installDirectory` keeps the canonical spelling of an existing executable in
    both ports (SPEC B-23; the removed D-12). §§ 3.3 and 3.4 say so.
  - § 5.3 no longer lists the two removed defects. § 7 names the new hyphen check
    (C-3) and the four Swift and seven Rust installed-share tests (C-7).

### 2.0.1 -- 2026-10-20

- Patch, paired with SPEC 2.0.1 (mootai-wire-in-3). The open-defect markers for
  SPEC § 10.1 D-2 and D-12 carry their ids (`BUG K-170`, `BUG K-172`), as R-164
  item 7 requires. No requirement is added or redefined.

### 2.0.0 -- 2026-10-20

- Major, paired with SPEC 2.0.0. Removes the public Rust `ProductSettings`
  field for `fact_extraction.worker_executable`, whose worker binary is deleted.
  Removing an existing public field requires MAJOR under VERSIONING.md
  § 3.3. An installed `fact_extraction.worker_executable` key is ignored and
  remains untouched by the writers and seeder; the four supported Rust
  `fact_extraction` fields still parse.

### 1.6.1 -- 2026-10-19

- Patch, paired with SPEC 1.6.1. Both ports report path-examination failures
  (EACCES / ENOTDIR) with the write-failure reason; missing files and dangling
  links remain remover no-ops. The Swift and Rust settings notes, error concordance
  and conformance entries state the same rule, including V17 and V18.

### 1.6.0 -- 2026-10-19

- Minor, paired with SPEC 1.6.0. The write notes in § 2.10, § 3.10 and the § 5.2 table say
  what a write does to a symbolic `config.json`: the link chain is resolved first, one link
  at a time and at most 40 hops, and the write goes to the file it names. A loop, or a chain
  still a link after 40 hops, is a failed write. The write keeps the file's permission bits,
  and a dangling link is completed at the path it names. The rules are SPEC B-18 and B-19.
  § 7 gains C-9, and the C-6 counts are re-measured: `SettingsTests.swift` 61 tests (was 35)
  and `rust/tests/settings_tests.rs` 82 tests (was 58). No signature changed.
  § 2.10 and § 3.10 also state, for `load`, that it reads `config.json` through the link as
  the kernel does, so a chain the kernel refuses to read through reads as missing (SPEC
  B-12); `load` is unchanged.

### 1.5.0 -- 2026-10-18

- Minor, paired with SPEC 1.5.0. The seeder return notes in § 3 and the § 5.2 table say
  the write is atomic: a failed write leaves an existing `config.json` unchanged and no
  temporary file behind (SPEC I-8, B-14). The Swift seeder path is written with `/`
  unescaped (SPEC B-20; D-9 closed). No signature changed.
- § 7 C-6 counts follow the new seeder tests: `SettingsTests.swift` 35 tests (was 32) and
  `rust/tests/settings_tests.rs` 58 tests (was 55).
- § 5.3 no longer lists slash escaping as a divergence (D-9 closed).

### 1.4.0 -- 2026-10-16

- Minor, paired with SPEC 1.4.0. The seeder return notes and § 5.2 gain the refusal
  outcome: Swift `false`, Rust `Err`, for an existing `config.json` the seeder
  refuses (unreadable under B-8a, empty, or a root or `daemon` value that is not an
  object), which is left unchanged. § 5.3 records D-7 and D-14 as fixed in both
  ports. § 6 names the refusal, and names `config.json is unreadable` for a file
  that fails the readability rule. § 7 C-6 counts the tests of the readability rule
  and of the seeder refusals. No signature or constant changes.

### 1.3.0 -- 2026-10-16

- Minor, paired with SPEC 1.3.0. The seeder returns its failure outcome (Swift
  `false`, Rust `Err`) for an existing `config.json` it cannot read, and leaves that
  file unchanged; § 5.2 gains the outcome row and § 6 names it. D-8 leaves § 5.3 as
  fixed; D-14 (the parsing of readable text) joins § 5.3 as an open defect.
  No signature or constant changes.

### 1.2.1 -- 2026-10-16

- Patch, paired with SPEC 1.2.1, which records the comment-only fixes for D-3,
  D-4 and D-10 and re-anchors its code line references. No signature, value or
  statement in this document changes; the version moves so the two documents
  keep one shared number.

### 1.2.0 -- 2026-10-14

- Minor, paired with SPEC 1.2.0, which adds the exact-literal exemption for the
  OSLog subsystem `"com.mootx01.kit"` to I-3 and makes the scan's path
  exemptions repository-relative, with a location-independent scan that pins
  its root and asserts it scanned files. The § 7 C-4 row names the two new classifier
  tests (`rootLiteralClassifierExemptsOnlyTheExactSubsystem`,
  `scannedSourcePathClassifierIsRepoRelative`), three tests in all. No
  signature or value changes.

### 1.1.1 -- 2026-10-14

- Patch correction. Removes D-1 (Swift reading a whole-valued float such as
  `16.0` for an integer key) from the § 5.3 divergences: SPEC 1.1.1 records it
  fixed, with both ports rejecting a float literal under B-10. The § 7 C-6 row
  counts the new twin test in each port (17 Swift, 11 Rust). No signature or
  value changes.

### 1.1.0 -- 2026-10-14

- Additive. Adds the `mootai.*` settings fields to both ports
  (`mootaiIdleSeconds` / `mootai_idle_seconds` 120,
  `mootaiMaximumRequests` / `mootai_maximum_requests` 256,
  `mootaiLoadTimeoutSeconds` / `mootai_load_timeout_seconds` 600) and the
  mootai executable resolver (`InstalledShare.mootaiExecutable(executableURL:)`,
  `installed_share::mootai_executable`) with its concordance row; the Windows
  `mootai.exe` leaf is listed as Rust-only. Updates the § 7 test counts, with
  the Rust installed-share count broken down by `cfg`.

### 1.0.0 -- 2026-10-14

- First edition. Full public surface of both ports with every constant's value,
  every function signature, and the `Settings` / `ProductSettings` fields with
  their JSON key and default; a Swift/Rust concordance naming the port-only items
  and the intentional seeder return-value divergence. Written from the code.
  Notes that `preserve_order` reaches the crate through Cargo feature
  unification, and that in shipped builds the writer and seeder keep key order
  while the remover swap-removes; key order is outside the contract. The
  seeder return value is one of three documented I-10 exceptions. The document version is the kit's documentation version, shared
  with the SPEC.

---

*End of MootProductIdentity Interface.*

## Earlier entries, moved from MOOTPRODUCTIDENTITY_SPEC.md on 2026-11-11

### 4.0.0 -- 2026-11-10

MAJOR. Spelled-once (I-3, C-4) and the fixture-parity list (I-4, C-1) are checked in change review, not by tests (R-350); the source-reading tests are removed. The tests that use real files on disk (settings, installed share) move to the integration group in both ports.

### 3.5.11 -- 2026-11-10

Recorded under 4.0.0.

### 3.5.10 -- 2026-11-09

Recorded under 4.0.0.

### 3.5.9 -- 2026-11-09

- Patch, paired with INTERFACE 3.5.9 and AGENTS 0.16.7.
  § 7 names the test command `make test-one`. C-8 states that Rust covers
  the writer creating a missing configuration directory and the Swift twin is
  owed (R-14); no behaviour change.

### 3.5.8 -- 2026-11-08

- Patch: Swift `keychainStringsArePinnedToTheirLiterals` and Rust
  `keychain_strings_are_pinned_to_their_literals` pin the Keychain literals. The Swift
  repo scan and every-scalar sweep carry slow reasons. Counts: 107 Swift and
  134 Rust tests on macOS. No API change.

### 3.5.7 -- 2026-11-05

- Patch, paired with INTERFACE 3.5.7 (mpi-test-time-audit). I-3 describes the
  byte-exact file prefilter, its Swift fallback and why classification is unchanged;
  Swift classifier and reader line anchors are corrected. C-4 records five added
  cases in the existing exact-subsystem classifier twins, pinning the empty-pattern
  rule and matching across the joined boundary after token removal at line and file
  level. The walk, exclusions and scanned-file count are unchanged; test counts remain 106 Swift
  and 133 Rust on macOS.

### 3.5.6 -- 2026-10-25

- Patch, paired with INTERFACE 3.5.6. Prose accuracy only: B-4 and the I-4 note now
  say that LatticeLib's non-Apple pool path, outside this library, reads the Swift
  `Storage.unixDataFolder` constant, and that the Swift `configurationDirectory` does
  not. No behaviour, API, constant, count or ID change.

### 3.5.5 -- 2026-10-25

- Patch, paired with INTERFACE 3.5.5. Team attributions are removed from eight notes:
  the three § 9 closures, § 10.1 D-7 and D-14, and the 1.4.0, 2.0.1 and 3.0.0 changelog
  entries. Dates, IDs (R-173 included), cross-references and prior version headings are
  unchanged. D-14 drops a process label from its discovery note. No behaviour, API or
  count change.

### 3.5.4 -- 2026-10-24

- Patch, paired with INTERFACE 3.5.4 (test-migration-MootProductIdentity). The
  Rust integration tests build as one program; no behavioural change.

### 3.5.3 -- 2026-10-23

- Patch, paired with INTERFACE 3.5.3 and AGENTS 0.16.3 (mpi-twin-names-k420; K-420,
  R-14). Four Rust tests are renamed to the snake-case form of their Swift twins:
  `fact_extraction_keys_all_present_return_values`,
  `fact_extraction_keys_absent_return_nil`,
  `fact_extraction_keys_empty_string_treated_as_absent` (in `rust/src/lib.rs`) and
  `seed_writes_the_path_with_slashes_unescaped` (in `rust/tests/settings_tests.rs`). C-6 and C-8 name them. No
  behaviour, API or count changes; line references are unchanged.

### 3.5.2 -- 2026-10-23

- Patch, paired with INTERFACE 3.5.2 and AGENTS 0.16.2 (mpi-twins-k403-405; K-403,
  K-404 and K-405 closed, R-235 item 4). The three one-port coverage notes lose their
  labels: C-5 pins the sync-tier service for a non-empty tier in both ports, C-6 pins the
  writer's unescaped `/` on the raw bytes in both ports, and C-8 pins
  `fact_extraction.native_package` in both ports. Each new assertion sits inside an
  existing paired test (R-14), so no test is added.
- Counts are unchanged: Swift 106 (20 identity/scan, 69 settings, 4 readability,
  13 installed share); Rust 133 on macOS (7 fixture parity, 90 settings, 15 library unit,
  10 installed share, 11 root-literal scan).
- Line references into `MootProductIdentityTests.swift` and `rust/src/lib.rs` are
  re-pointed at HEAD: the I-3 Swift anchors move (`:301` to `:302`; `:544`, `:556`,
  `:568` to `:545`, `:557`, `:569`; `:598` to `:599`; `:591` to `:592`), and the D-10 Rust
  `paths` comment moves from `lib.rs:1018-1022` to `:1024-1028`. Historical anchors in
  earlier entries are retained.

### 3.5.1 -- 2026-10-23

- Patch, paired with INTERFACE 3.5.1 and AGENTS 0.16.1 (mpi-i2-twins; K-301 closed,
  R-235 item 4). Three one-port coverage notes gain their ids: C-5 sync-tier `BUG K-403`,
  C-6 writer `/` `BUG K-404`, C-8 `native_package` `BUG K-405` (each twin owed). C-3 describes one shared set of seven named rules, including
  lowercase queue labels, roots, the dot continuation and root-named storage
  folders. Each Bonjour type and the URL scheme has its own applicable check;
  these forms are the tests' reading of I-2's literal values, not an invariant
  change. The Rust test is renamed under R-14, and each port adds one rejection
  test over seven broken and four valid forms. The hyphen twins are unchanged.
- C-6 records the unreadable-seed twins' kept-mode assertions for `0o000` and
  `0o200` in both ports: the mode check pins preservation, and the byte check
  catches a rewrite. Both absent signal-log cases also cover a file containing
  only `daemon.stats_store`. C-8 drops the I-2 entry, and obsolete live-label
  clauses are removed from earlier history.
- Re-measured counts: Swift has 106 tests (20 identity/scan, 69 settings,
  4 readability, 13 installed share); Rust has 133 on macOS (7 fixture parity,
  90 settings, 15 library unit, 10 installed share, 11 root-literal scan).
  C-6's file counts are recorded. Live source references were checked at HEAD:
  I-3's Swift scan and five helper anchors, C-3's test/helper spans and hyphen
  twins, and D-10's Rust canonical-path and C-2 labels are re-pointed. Unshifted
  live references and historical source anchors are retained.
- R-235 is added to INTERFACE § 5.1's `Settings.WriteError` bullet and AGENTS'
  engine-key `ignored` cells and process-home/Apple-helper mapping bullet.
  No production behaviour, public API or invariant changes.

### 3.5.0 -- 2026-10-23

- Minor, paired with INTERFACE 3.5.0 and AGENTS 0.16.0 (mpi-signal-log-settings;
  R-236 and K-300). `Settings` in Swift gains `signalLog` and `signalLogRun`
  (`String?`, default nil), read under B-8a like every other key: a non-empty string
  is returned verbatim, and an absent, non-string or empty value reads as nil. Rust
  already read `signal_log` and `signal_log_run`; its `lib.rs` is unchanged and it
  gains five twin tests. Neither key is gated on `MOOTX01_DEVELOPER`. B-11 marks both
  keys read in both ports, and its port-only note no longer names the signal log. C-8
  no longer lists the two keys as untested and records Rust's existing `native_package`
  tests and the Swift gap; C-6 names the five signal-log twin cases in each port. The mootx01
  builder moves onto `Settings.load` in the mootx01 half of R-236, which this document does not describe.
- R-236 removes the K-300 labels, as it authorises: the two B-11 rows, the port-only
  note and the 3.4.0 entry's K-300 clause. The D-10
  Swift bullet now also names the signal-log keys, which the Swift JSON-shape comment
  gained at `MootProductIdentity.swift:464`.
- Line references. The Swift insertions in `MootProductIdentity.swift` at lines 464
  (one line), 548 (eleven), 652 (two), 1079 (two) and 1099 (two) moved the live
  references below them. Re-pointed: D-3 `:661-662` to `:675-676`; D-8 `:714-715` to
  `:728-729`; D-10 `:433-466` to `:433-467`; the `load` doc comment `:562-575` to
  `:574-587`; the `WriteError` doc `:761-765` to `:775-779`. Re-pointed as already
  stale before this change, and not moved by it: D-3 `:433-434` to `:434-435`; the
  D-10 `applicationSupportFolder` comment `:61-63` to `:60-62`; the header of
  `SettingsTests.swift` `:1-12` to `:1-23`; and the header of
  `rust/tests/settings_tests.rs` `:1-12` to `:1-31`. The test-file headers were wrong
  before this change, not because of it: the new tests are appended below the headers
  and do not shift them, so the earlier claim that the test-file references held
  because the tests are appended was wrong. Each target was read at HEAD. References
  that did not move are unchanged: lines above 464 in the Swift file, and every
  `lib.rs` reference (its source is unchanged). The AGENTS anchors `:407-440` and
  `lib.rs:217-232` were already stale and are re-pointed to `:433-467` and
  `lib.rs:223-238`; AGENTS item 14's `lib.rs:797-798` is re-pointed to `:803-804`,
  also stale before this change.
- Counts: the Swift package suite has 105 tests (was 100), including 13 installed-share
  tests. `rust/tests/settings_tests.rs` has 90 (was 85), counted in INTERFACE § 7 C-6.
- Minor, because `Settings` gains two public fields in Swift.

### 3.4.0 -- 2026-10-22

- Minor, paired with INTERFACE 3.4.0 and AGENTS 0.15.0 (mpi-install-dir-relative;
  R-215 and K-269). B-23 states that the install directory is always absolute in
  both ports. A relative input is taken against the working directory: Rust
  joins it to the directory read at the call, and Swift uses its URL's recorded
  base when present, or the working directory read at the call otherwise.
  An existing path resolves its links before any `..`
  is folded; a missing path folds lexically from the joined path; absolute inputs
  are unchanged; an unreadable working directory is unspecified, with no panic.
  B-27 names the working-directory reads in both ports. C-7
  describes the four relative-input tests of R-215 item 6, twinned in each port.
  No consumer changes: no production caller passes a relative path. R-215 closes
  K-269, and no document records it as a divergence. Swift's join keeps an
  absolute path as given even in a URL that carries a base, and joins a relative
  one to the base's directory as Foundation resolves it; C-7 describes the four
  Swift-only tests of a URL's base that pin it, which need no Rust twin (R-235
  item 4, first bullet).
- The same bump, R-235 (the id for port differences): I-10 now lists the two
  groups of difference that are contract. Group A has three value differences
  (B-15, B-19, B-20). Group B is platform-bound behaviour: B-3 to B-6, the
  Apple-only helpers, B-28, and the B-11 engine keys. The contract-difference
  notes gain `R-235`. The R-164 item 7 sweep covers this SPEC and the INTERFACE
  in full. The R-235 items change no behaviour; they correct the record.
- The `MootProductIdentity.swift` line references after `installDirectory` were
  re-pointed in § 10.1. Audit correction: B-16's Swift
  upgrade call-site references now point to `UpgradeCommand.swift:392` and `:2576`.
  Earlier changelog entries are unchanged.
- Audit correction: dates the introduction's live line references to 2026-10-22
  and excludes historical references in earlier changelog entries.
- F-1: B-23 and B-27 include the call-time working-directory read for a relative
  path in a baseless URL, including an empty reference. C-7 adds its Swift-only
  regression (R-235 item 4, first bullet): 13 installed-share tests, and 100 Swift
  package tests rather than 99. Rust scratch directories are removed before
  assertions in all five allocating installed-share tests. Shifted live source
  line references were re-pointed; historical changelog references stay unchanged.

### 3.3.0 -- 2026-10-22

- Minor, paired with INTERFACE 3.3.0 and AGENTS 0.14.0 (db-create-cleanup-parity-2;
  R-219 item 2). Adds the per-user folder `identity`, which holds the federation
  identity key files, as `Storage.identityFolder` in Swift and
  `storage::IDENTITY_FOLDER` in Rust, both pinned by the fixture leaf
  `storage.identityFolder`. The constant is the only addition: nothing reads it,
  and key custody is not in this change. Three places follow: I-2 lists `identity`
  among the exempt on-disk names, I-4 counts 57 fixture leaves (was 56), and B-3
  lists the folder among the configuration-directory names. The folder sits under
  the configuration directory, and LocusKit never derives its path: the host passes
  it. The shifted source and test line anchors were re-pointed. Earlier changelog
  entries, including the 3.0.0 count, are unchanged.

### 3.2.1 -- 2026-10-22

- Patch, paired with INTERFACE 3.2.1 and AGENTS 0.13.1 (mpi-swift-scan-parity;
  K-298). Rust gains `read_scanned_source`, a wrapper over `fs::read_to_string`
  that keeps every BOM and fails on invalid UTF-8; `scan_sources` calls it. The
  reader is now twinned: `scanned_source_reader_and_classifier_strip_exactly_one_leading_bom`
  pins it in Rust beside the Swift test, so C-4 names eleven scan tests in each
  port, every one twinned. C-4 no longer carries a reader-only note or an
  exception clause. Earlier changelog entries are unchanged.

### 3.2.0 -- 2026-10-22

- Minor, paired with INTERFACE 3.2.0 and AGENTS 0.13.0 (mpi-swift-scan-parity;
  K-266 and K-267). Applies R-214: I-3 requires byte-exact Unicode scalar matching
  in both ports at every step, with no normalization or canonical equivalence.
  Lines split on U+000A, keeping carriage returns and the empty line after a
  trailing LF. The same nineteen scalars are trimmed from both ends, stopping at
  a mark outside the trim set; comment prefixes, every exact subsystem token and
  root patterns are matched by scalar. Neither reader strips a BOM; the file
  classifier strips exactly one leading U+FEFF in each port. Swift's
  `readScannedSource` keeps the BOM, unlike Foundation's
  `String(contentsOf:encoding:)`. C-4 names eleven Swift and ten Rust tests,
  including the four new R-214 scalar classifier twin pairs, the CRLF split,
  whitespace sweep and one-BOM classifier tests, and the Swift reader test with
  no Rust twin. Earlier changelog entries are unchanged.

### 3.1.0 -- 2026-10-22

- Minor, paired with INTERFACE 3.1.0 (mpi-k171-rust-scan). Closes K-171: Rust
  now enforces I-3 with `rust/tests/root_literal_scan.rs`, a live `.rs` scan,
  three classifier tests (Swift's six line cases, its repo-relative path
  discipline, and the comment trim), and a file-text BOM test: five Rust tests.
  I-3's comment exemption names Foundation's `CharacterSet.whitespaces`: tab,
  the seventeen `Zs` separators and U+200B. Rust trims the same nineteen scalars,
  and C-4 names the test that sweeps every scalar to pin it. The file classifier
  strips one leading U+FEFF per file, as Swift's reader does, leaving a second
  or later BOM intact. The scan matches by scalar in Rust and by `Character`
  in Swift, so grapheme-boundary effects, including combining marks adjacent to `//` or a root literal, can classify a line differently; I-3 records that distinction. The scan builds its patterns and
  exact-subsystem exemption from the identity constants, pins `CLAUDE.md` plus
  the library location, refuses missing roots, unreadable UTF-8 and zero
  scanned files, and reports relative `path:line` offenders and the
  scanned-file count. Lowercase `tests`, `target`
  and `cargo-target` join the Swift directory exclusions. I-3 and C-4 name both
  ports; § 9's Rust-scan question is closed and § 10.1's D-6 entry is removed
  because a second Rust spelling now fails a test. Historical entries stay.

### 3.0.0 -- 2026-10-21

- Major, paired with INTERFACE 3.0.0 (mpi-port-parity-b). Seven public constant
  values change, as R-173 rules: the six queue labels and
  `services.contractHostOwner` lose their hyphens, so
  `com.mootx01.aria-mcp.http.accept` becomes `com.mootx01.ariamcp.http.accept`, and
  the other six follow the same rule. Symbol names and the 56 fixture keys are
  unchanged; the fixture and both ports change together (I-4). A changed public
  constant value is a MAJOR change (VERSIONING.md § 3.3).
  - I-2 states the hyphen scope in words (R-173 item 3). C-3 and C-8 name the new
    check in both ports: `everyReverseDomainFixtureValueIsHyphenFree` and
    `every_reverse_domain_fixture_value_is_hyphen_free`. The § 9 hyphen question is
    closed: "Closed 2026-10-20 (R-173)".
  - Removes the defect entries D-2 (`BUG K-170`), D-12 (`BUG K-172`) and D-13
    (`BUG K-173`), as R-164 item 3 requires, because each is fixed. An empty topic
    returns `module` in both ports (B-2; C-5). An existing executable keeps its
    canonical spelling in both ports, Swift `realpath` matching Rust `canonicalize`;
    an unresolvable path folds lexically from the original input; the `.app` folding
    of I-9 is unchanged (B-23; C-7). The seven values are renamed (I-2).
  - Refreshes the shifted Swift anchors in C-3, I-3, D-3, D-8 and D-10, and
    corrects the writer caller anchors and D-10's Rust comment spans. B-23's
    prose is updated; its text contains no numeric anchors. D-6
    (`BUG K-171`), the § 9 Rust root-literal question and the I-3 note that there
    is no Rust equivalent of the scan are unchanged.

### 2.0.1 -- 2026-10-20

- Patch, paired with INTERFACE 2.0.1 (mootai-wire-in-3). Corrects the record; no
  requirement is added or redefined (VERSIONING.md § 3.3).
  - Moves the body `lib.rs` anchors that the 2.0.0 field removal shifted (K-167):
    the remover lines (`lib.rs:797-798`), D-3, D-4, D-8, D-10 and D-11 anchors.
  - Gives the open defects their ids, as R-164 item 7 and R-159 item 10 require
    at this document's next bump: D-2 `BUG K-170`, D-6 `BUG K-171`, D-12
    `BUG K-172`, D-13 `BUG K-173`, beside each row and each marker that
    points to it. D-13 awaits a ruling.

### 2.0.0 -- 2026-10-20

- Major, paired with INTERFACE 2.0.0. Removes the public Rust `ProductSettings`
  field for `fact_extraction.worker_executable`, whose worker binary is deleted.
  Removing an existing public field requires MAJOR under VERSIONING.md
  § 3.3. An installed `fact_extraction.worker_executable` key is ignored and
  remains untouched by the writers and seeder; the four supported Rust
  `fact_extraction` fields still parse.

### 1.6.1 -- 2026-10-19

- Patch, paired with INTERFACE 1.6.1. B-18, B-19, B-21 and B-22 state that both
  ports refuse an unexaminable config.json path (EACCES or ENOTDIR) with the
  write-failure reason, while missing files and dangling links remain remover no-ops.
  C-9 adds V17 and V18; V12 and V17 skip as root. Test counts and source anchors
  are re-pinned.

### 1.6.0 -- 2026-10-19

- Minor. B-18 states, in both ports, what the atomic write does to a symbolic
  `config.json` and to the file's mode. The chain is resolved first, one link at a time,
  to at most 40 hops; the read and the write both name the file the chain ends at, and no
  link is replaced, removed or retargeted. A loop, or a chain still a link after 40 hops,
  is a failed write (B-19). The replacement keeps the existing file's permission bits, and
  a new file gets `0666 & ~umask`. A dangling link is completed: the file is created at
  the path the link names, the link stays, and `removeValues` on it is a no-op. A
  missing directory there is a failed write, with no directory created. A directory at the
  resolved path is refused as unreadable, and no temporary file is left by any refusal or
  failure. The existing B-18 guarantees stand unchanged; rules 1 to 5 are added to them.
  I-8 and the B-15 and B-19 rows point to these rules. B-12 states that `load` reads
  `config.json` through the link as the kernel does, so a chain the kernel refuses to
  read through reads as missing; `load` is unchanged.

### 1.5.0 -- 2026-10-18

- Minor. The seeder writes atomically in both ports, and the contract says so. B-14
  and the B-15 table row drop "no atomicity promise": a failed write leaves an existing
  `config.json` unchanged and no temporary file behind (I-8, B-18).
  - Rust: `seed_defaults_if_absent` writes through `write_atomically` (`lib.rs:517`), a
    temporary sibling renamed over `config.json`. Its test
    `seed_leaves_config_untouched_when_directory_is_read_only` failed before the fix: the
    old `std::fs::write` overwrote the existing file in place, while the temporary-sibling
    write fails in the read-only directory and leaves the bytes intact.
  - Swift: `seedDefaultsIfAbsent` writes with `.atomic` inside a `do`/`catch`. Its test
    `seed_failedRewriteKeepsTheFileBytesAndLeavesNoTempSibling` passes before and after this
    change. Foundation's `createFile` on macOS already writes temporary-then-rename, so the
    guarantee held on this platform before the option; the option makes it explicit.
- B-20 adds the seeder to the writers and the remover that write `/` unescaped. D-9 is
  closed: the Swift seeder encodes with `.withoutEscapingSlashes`, and
  `seed_writesThePathWithSlashesUnescaped` failed before the fix. The bytes of the two
  ports are not promised to match; the JSON value is the contract (B-20, the § 10.2 D-11
  exception). The D-9 entry is removed and no IDs are renumbered.
- D-5 is closed: the private Swift `Settings.positiveInteger` helper, which had no caller,
  is removed, and `positiveIntegerOrDefault` is the only helper. No public surface was
  removed. The D-5 entry is removed.
- The Rust crate carries no "seam for model updates" claim. The statement that nothing in
  `settings` fetches the catalog (`lib.rs:322`) stays.
- § 7 C-6 names the seeder tests. C-8 records that no test asserts the failed-write reason
  text, while the seeder's read-only-directory tests reach a failed write.
- Anchors re-pinned to the current code: D-3 Rust `lib.rs:517-518` to `:559-560`; D-8 Swift
  `:638-639` to `:642-643` and Rust `lib.rs:528` to `:570-576`; D-10 `lib.rs:850` to
  `:866-870`, `lib.rs:772` to `:791`, Swift `:677-680` to `:688-691`,
  `settings_tests.rs:837-838` to `:861-862`, and the Rust C-2 labels `:826, :835, :864` to
  `:849, :859, :888`; D-13 Swift `:372-379` to `:372-380` and Rust `lib.rs:203-210` to
  `:207-214`; B-20 and D-11 `lib.rs:642-643` to `:672-673`.
- The INTERFACE moves to 1.5.0 to keep the shared number.

### 1.4.0 -- 2026-10-16

- Minor, under the ruling of 2026-10-16 (option a). § 5.4 states the
  shipped `config.json` readability rule as B-8a, ported into both ports with the
  same verdicts. I-7, I-8 and B-12 name it.
- B-14 is rewritten. The seeder refuses an existing file that is unreadable under
  B-8a, empty or whitespace-only, whose root is not an object, or whose `daemon`
  value is not an object. It leaves the file unchanged and reports failure. A
  readable non-object root was replaced by `{}`, and a non-object `daemon` value was
  replaced in Swift and reported as written in Rust; both now refuse. A missing
  file is still created.
- B-13 orders the refusals before the already-set test. B-15's table gains the
  refusal row. B-16 records that a seeder refusal is a non-fatal install warning.
  B-19 gains the readability refusal. § 5.6 records that a writer refusal fails
  `mootx01 models install` (Swift `ModelsCommand.swift:118`, Rust `models.rs:824`):
  it is not a warning.
- § 6 and § 9 are updated. The seeder and readable-text questions in § 9 are closed
  by the same ruling.
- D-7 and D-14 are fixed in both ports. D-8 is restated for the refusal rule.
- C-6 names the rule vectors and the U1 to U7 matrix. C-8 drops the cases the tests
  now cover.
- The INTERFACE moves to 1.4.0 to keep the shared number.

### 1.3.0 -- 2026-10-16

- Minor. The seeder's contract for an existing `config.json` it cannot read is now
  stated in B-14 and B-15. Such a file (an I/O error, or bytes that are not UTF-8)
  is left byte-for-byte unchanged and the seeder reports failure: Swift `false`,
  Rust `Err`. A readable file that is not a JSON object is still replaced by `{}`.
  The B-15 table gains that outcome row; § 6 and § 7 (C-6) cover it.
- D-8 is fixed in both ports and marked so in § 10.1, with the test names. The
  Swift seeder now refuses the file before it writes; the Rust seeder's read
  already returned `Err`. The Rust `seed_defaults_if_absent` doc comment is
  corrected in the same change (comment only).
- New open defect D-14 (§ 10.1, and an open question in § 9): a UTF-8 file with a
  byte-order mark, or a BOM-less UTF-16LE file, is parsed by Swift and replaced by
  Rust; a UTF-16LE file with a byte-order mark that holds `daemon.stats_store` gets
  `true` from Swift's seeder and `Err` from Rust's. Not fixed; no ruling.
- C-8 narrows its untested list: the unreadable-file seeder cases and the readable
  non-JSON root are covered now; a valid-JSON non-object root and the `daemon`
  value remain untested.
- Code line references are re-anchored by content to the code as of 2026-10-16. The
  Rust seeder's references after `seed_defaults_if_absent` move +3; the Swift
  references after the seeder move +8 or +9 (D-5, D-7, D-9, D-10); the test
  anchors in D-10 move with the tests added. The Swift `seedDefaultsIfAbsent`
  comment anchor `:589-591` did not move, because the seeder edit starts at line 593.
- The INTERFACE moves to 1.3.0 to keep the shared number.

### 1.2.1 -- 2026-10-16

- Patch: records and anchors only, no contract change. The comment-only fixes for
  D-3, D-4 and D-10 landed in both ports (`MootProductIdentity.swift`, `lib.rs`, both
  settings test headers and `settings_tests.rs`). § 10.1 marks those three fixed and
  states what each comment now says. D-2, D-5, D-6, D-7 to D-9, D-12 and D-13 stay open.
- Every code line reference in this document is re-anchored to the code as of
  2026-10-16, found by content rather than by offset. The B-16 reference
  `UpgradeCommand.swift:406` was the stats backfill call, not an `InstallConvergence.run`
  call; the references are now the two upgrade calls, `:385` and `:2390`.
- § 5.3 and § 9 no longer quote comments that the change removed: the Enterprise
  sibling-folder wording and the Rust header's platform sentence.
- The INTERFACE moves to 1.2.1 to keep the shared number; none of its statements changes.

### 1.2.0 -- 2026-10-14

- Minor, additive exemption. I-3 exempts exactly the OSLog subsystem literal
  `"com.mootx01.kit"` (a logging namespace); `"com.mootx01.kit.x"`,
  `"com.mootx01.kitchen"` and any other root literal on the same line remain
  violations. I-3 states its path exemptions as repository-relative directory
  components and names this library as `packages/libs/MootProductIdentity/`:
  the scan decided exemptions on the absolute path, so a checkout under a folder
  named `MootProductIdentity` skipped every file and the test passed without
  scanning anything. The scan is now location-independent and asserts that it
  scanned files: the root search walks past a root marker file that does not
  place the test under this library's folder, a missing scan root is a failure,
  a scanned file that is not readable as UTF-8 is a failure, and zero scanned
  files is a failure. I-3 re-cites the test line and names the
  two classifiers; C-4 names the two new classifier tests.

### 1.1.1 -- 2026-10-14

- Patch correction. D-1 is fixed: the Swift port now rejects a float literal
  for an integer key, as the Rust port does, so both ports conform to B-10. A
  Swift `config.json` that relied on a whole-valued float such as `16.0` being
  read as `16` now gets the key's default, which is what B-10 specifies. B-10
  states that an exponent form (`1e3`) counts as a float and drops the note on
  the Swift divergence; D-1 leaves § 10.1, and the other defect numbers are
  unchanged. C-6 names the new twin tests and C-8 drops the float-literal
  case, now pinned by a test in each port across `duties.*`, `context_distill.*` and `mootai.*`,
  with a fractional value (`16.5` for `duties.subject_backfill_batch`) beside
  the whole-valued ones. D-5 quotes the rewritten comment above the two Swift
  integer helpers, which now says that only the uncalled `positiveInteger`
  clamps to one and that `positiveIntegerOrDefault` returns the fallback.
  Re-anchors the line references the change shifted.

### 1.1.0 -- 2026-10-14

- Additive. Adds the `mootai.*` keys to the reader (B-11, B-11a):
  `mootai.idle_seconds` (120), `mootai.maximum_requests` (256) and
  `mootai.load_timeout_seconds` (600), read in both ports under B-10, with this
  library as the place their defaults are stated. Adds the mootai executable
  resolver to the installed share (B-28), with the Rust-only Windows `.exe`
  leaf. Extends C-6, C-7 and C-8 with the new tests and the untested
  fractional case, extends D-1 to the `mootai` keys, adds the `mootai` keys to
  both JSON-shape comments (so D-10 no longer lists them), and re-anchors the
  line references the change shifted.

### 1.0.0 -- 2026-10-14

- First edition. Specifies the two roots, normalisation, the spelled-once scan
  and its exemptions, fixture parity, vendor-root Keychain stability, the
  configuration directory in each port, the `config.json` reader, seeder, writer
  and remover, installed-share resolution and the conformance tests, written from
  the code. Records twelve defects against the intended contract (§ 10.1),
  including the comment defects in both ports, the `/tmp` path strings and the
  shipped values that break the I-2 hyphen rule (D-13, with an open question in
  § 9), and one port difference outside the contract (§ 10.2): the Rust key
  order that `serde_json` feature unification produces, where the remover
  swap-removes in shipped builds. I-10 names its three documented exceptions
  (B-15, B-19's platform detail, B-20's key order). Conformance IDs
  are numbered so C-2 matches the configuration-directory label the tests
  already carry. The document version is the kit's documentation version,
  shared with the INTERFACE.

---

*End of MootProductIdentity Specification.*

## 4.0.1 -- 2026-11-11

- 2026-11-11 — agent-ab707c31b50b1a16c (mpi-r14-lib-tests-group, R-14, rule 11): MootProductIdentity moves the four file-touching Rust settings tests to the integration group and drops one duplicate; the lib unit tests touch no disk; AGENTS, SPEC and INTERFACE state the homes and counts.

## 4.0.2 -- 2026-11-21

- 2026-11-20 — agent-a3044549d78d2be9e (no K or R id): the identity package's fixture-parity list is checked by tests again, one per port, in place of a review rule. Each test reads the port's own source files and fails when a public identity constant is missing from the list, when a listed name is not declared, or when a constant name is declared twice. Each scanner has a test on fixed vectors. The package's spec, interface and agent notes name these tests, and their test counts are updated.

## 5.0.0 -- 2026-11-28

- ktpxywvktpursnxxuwwvonvmvomoumro: MootProductIdentity: small-files conversion in both ports (v5.4 carry of agent-a91d6e28d1ccd9cb1; no behaviour change)
- kwpolxywtxnvxtypykqmzplyzqrvpqsp: MootProductIdentity SPEC/INTERFACE: repoint citations to the split files of the small-files conversion (citation-only, no requirement changed)

## 5.0.1 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)

## 6.0.0 -- 2026-12-14

- mwlrkxsuunnktptyrnrzmlpqummwnwtx: squash zone/orc
- vzltykuploszwwwvoskownysxowvyxzo: land vzltykuploszwwwvoskownysxowvyxzo (MootProductIdentity)
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)

## 6.0.1 -- 2026-12-15

- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 6.1.0 -- 2026-12-15

- uxvspzrpplrnwmpxyoykkqqkkumpnyzm: MootProductIdentity: nested config writes, onnx-tiny settings keys, INTERFACE docs pass

## 6.1.1 -- 2026-12-16

- nzmnxokomlrrsswzokpunlpxpuovzvpp: land nzmnxokomlrrsswzokpunlpxpuovzvpp (orc)

## 6.1.2 -- 2026-12-16

- toovylmuqmkqvvxnymvvmnnxxxxmqprm: land toovylmuqmkqvvxnymvvmnnxxxxmqprm (orc)

## 6.2.0 -- 2026-12-16

- lrpxztxqtovwnspuqmrowzmwvlzzyolz: land lrpxztxqtovwnspuqmrowzmwvlzzyolz (MootProductIdentity)

## 7.0.0 -- 2026-12-20

- wxtqwwqwtvtzuqnxryynynkomrzrxvxk: land wxtqwwqwtvtzuqnxryynynkomrzrxvxk (MootProductIdentity)

## 7.0.1 -- 2026-12-21

- yompwssvnrotwlrqyvqnnzvyslqqqsuz: land yompwssvnrotwlrqyvqnnzvyslqqqsuz (MootProductIdentity)
- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 7.0.2 -- 2026-12-24

- sxlkukzkwruqkkxktrppvwozzqnuxtyo: land sxlkukzkwruqkkxktrppvwozzqnuxtyo (MootProductIdentity)
