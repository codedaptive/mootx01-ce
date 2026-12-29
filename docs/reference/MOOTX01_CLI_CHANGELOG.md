# MOOTX01_CLI changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from MOOTX01_CLI_INTERFACE.md on 2026-11-11

### 5.0.0 -- 2026-11-09

- serve-mount-skip-and-report re-landed (K-832). MAJOR under VERSIONING.md § 3.3 and S-216 R10: refusals 4 and 5 and the deeper-open exit are redefined as skips, and refusal 3 accepts `x/`. K-755 and K-756 close (S-215).
- Companion to MOOTX01_CLI_SPEC 5.0.0.

### 4.2.0 -- 2026-11-08

- § 10: documents the pre-schema audit chronology repair seams and the upgrade
  dispatcher's supplied instant (S-276, S-274).

### 4.1.0 -- 2026-11-06

- § 7: adds the `CommunityCaptureCoordinator` capture signatures and their caller-supplied
  instant. The GLK capture verbs require the caller's `now` (GLK 15.0.0,
  glk-locus-capture-now).

### 4.0.3 -- 2026-11-02

- k788-upgrade-line-repin (K-788). PATCH (VERSIONING § 3.3): corrects § 2.4's Swift
  `MOOTX01_VERSION` and `MOOTX01_REPO` citations, sibling `RequiredModels.swift` environment
  anchors and § 10's matrix-records and grant-report anchors against the current definitions,
  and corrects the 4.0.0 anchor-update claim.
  Already-correct manifest-refresh and estate-step anchors are unchanged. No command,
  signature, behavior or schema changes. Companion to MOOTX01_CLI_SPEC 4.0.3.

### 4.0.2 -- 2026-11-02

- Companion to MOOTX01_CLI_SPEC 4.0.2 (upgrade-converge-pg-parity, K-685, S-128). PATCH
  (VERSIONING § 3.3): corrects the Swift convergence route's PostgreSQL step membership,
  which now matches the estate-only route and the up-to-date path. No command, flag,
  signature, exit code or schema changes.
- § 2.3: the paragraph on PostgreSQL steps states that both ports run the ladder and the
  archive on every upgrade route, after the manifest refresh and before the preference-table
  migration. The K-685 known-gap sentence is removed.
- § 10: Swift anchors in the manifest-refresh row, and `runEstateSteps` in the
  estate step failure row, account for the inserted route entry.
- No new tests are claimed here. The paired tests and their evidence boundary are stated in
  MOOTX01_CLI_SPEC § 5.3 and § 5.5.

### 4.0.1 -- 2026-11-01

- Companion to MOOTX01_CLI_SPEC 4.0.1. PATCH (VERSIONING § 3.3): documentation
  correction only; no command, signature, behavior or schema changes. § 10's three upgrade
  rows now describe the current Swift and Rust matrix-records seams, manifest refresh
  outcomes and throwing/Result step propagation, and typed estate-step causes, with current
  source anchors. Failed key provision remains nonfatal (S-193 item 3); repair/write failures
  fail the step (S-134, S-212). Evidence boundaries remain explicit; no new tests are claimed.
- Corrects the 4.0.0 entry's upgrade-row deferral note. Only those three § 10 rows are
  corrected here; serve rows and the feature's 4.0.0 MAJOR classification are unchanged.

### 4.0.0 -- 2026-10-29

- Companion to MOOTX01_CLI_SPEC 4.0.0 (upgrade-floor-mark-and-results, S-134). MAJOR
  (VERSIONING § 3.3, row 1): the requirement that a step whose resident daemon will not
  stop is skipped and retried by the next upgrade is redefined; a quiesce failure, like
  every estate conversion step failure, now fails `upgrade` on that run. A failed step
  fails the command with one typed failure in both ports, naming the step and its cause
  (Swift `UpgradeCommand.UpgradeFailure.estateStep`, Rust `UpgradeFailure::EstateStep`).
  The types are internal to the CLI, and no public signature changes.
- § 4.1: no command, flag, argument or exit-code value is added. A failed step exits 1 on
  every route, so a run that exited 0 under 3.11.0 with a failed step exits 1. Rust prints
  one stderr line (`upgrade estate step <step> failed: <cause>` plus the retry advice,
  which an unsupported schema leaves out); Swift's argument parser prints `Error: ` and the
  same frame. A refusal both ports have renders the same cause text in both (Swift
  `StepRefusal.rendered`); a thrown owner error is each port's own rendering. A refused key
  provision during the manifest refresh is not a step failure (S-193 item 3).
  `mootx01 install` ends a failed Swift flat-layout adoption with exit 1 and no `Error:`
  line.
- § 2.3: the PostgreSQL steps print their failure line in both ports before the typed
  diagnostic, and their route membership is stated per port: Swift does not run them in
  the convergence after a new binary is placed. That gap is unchanged, pending K-685, a
  separate queued feature: a known gap, not intended parity.
- A `--converge-only` child that exits non-zero or is killed is a `child-convergence`
  failure and is not retried in the current image, reversing 3.11.0's one retry; only an
  unlaunchable child falls back to in-image convergence, after the one note both ports
  print (MOOTX01_CLI_SPEC § 5.3).
- Anchor update: § 2.2 `upgrade` row `UpgradeCommand.swift:40` to `:38`. The § 2.4
  environment anchors assigned here (`MOOTX01_VERSION` `:638`, `MOOTX01_REPO` `:475`)
  were inaccurate; 4.0.3 corrects them against the current reads.
- This feature's § 10 upgrade concordance corrections are recorded in 4.0.1: the
  matrix-records, manifest-refresh and estate-step failure rows describe the implementation
  and carry current anchors. The other § 10 rows are unchanged by that correction.

### 3.11.0 -- 2026-10-29

- Companion to MOOTX01_CLI_SPEC 3.11.0. MINOR (VERSIONING § 3.3): `upgrade` gains the plaintext
  declaration repair inside its manifest refresh, in both ports (SPEC § 5.16). No command, flag
  or argument changes. A failed removal prints a line naming the estate and its directory and
  makes the invocation that ran the estate steps exit 1 (a normal upgrade first retries once in
  its own image after a failed `--converge-only` child, SPEC § 5.16). § 10's upgrade manifest refresh row now names the required remover
  parameter (Swift `refreshManifest(estate:now:provideKey:removeManifest:)`; Rust
  `refresh_manifest_with(record, remove_manifest, resolve_backup) -> bool`), the predicate (Swift
  `needsPlaintextDeclarationRepair(estate:fileState:)`; Rust `plaintext_declaration_needs_repair`),
  the new outcome cases (`ManifestRefreshOutcome.declarationRepairFailed(String)`,
  `EstatePrefixOutcome.manifestRepairFailed`), the `Bool` returns of the Swift private wrapper
  and the Rust `refresh_manifest`, and the fail-closed mapping in every caller. "Leaves the
  manifest as found" is corrected for the repair case: a failed provision after a repair leaves
  no manifest. The pair shares one version (VERSIONING § 5, rule 6).
- Anchor re-pin: § 10's upgrade manifest refresh row, Swift `refreshManifest` `:2397-2425` to
  `:2428-2465`, `ManifestRefreshOutcome` `:2382-2391` to `:2405-2417`, `runEstatePrefix`
  `:2950-2959` to `:3006-3015`, `EstatePrefixOutcome` `:2932-2939` to `:2982-2992`,
  `runConvergence` `:2658` to `:2708` and its prefix call `:2671` to `:2721`, the private
  wrapper `:2428-2442` to `:2473-2492`, `homeDirectoryOverride` `:2965` to `:3021`,
  `releaseDownloaderOverride` `:2971` to `:3027`, `installStepsFactory` `:2979` to `:3035`,
  `installSteps` `:2983-2988` to `:3039-3044`, `codexPluginRunnerOverride` `:2994` to `:3050`,
  `codexPluginRunner()` `:2998-3000` to `:3054-3056`, `UpgradeAbsentEstateTests.swift` `:141`
  and `:155` to `:207` and `:221`; Rust `refresh_manifest_with` `:2903` to `:3136-3215`
  (provision `:2929-2947` to `:3183-3202`) and `refresh_manifest` `:2895-2899` to
  `:3112-3122`. § 10's matrix-records row, Rust `matrix_records_upgrade_in` `:401-407` to
  `:405-411` and `grant_reissue_lines` `:415-422` to `:419-426`.
- Anchor correction (the code had moved before this version): § 10's matrix-records row, Swift
  `matrixRecordsUpgrade` `UpgradeCommand.swift:690-712` to `:701-722` and `grantReissueLines`
  `:720-728` to `:730-738`; § 2.4's `MOOTX01_VERSION` row `:335` to `:345`.
- Anchor re-pin, same version, after the Rust repair's printed lines were brought to Swift's
  (one failure line, no success line): § 10's upgrade manifest refresh row, Rust
  `refresh_manifest_with` `:3136-3215` to `:3136-3213`, repair `:3142-3158` to `:3142-3156`,
  provision `:3183-3202` to `:3181-3200`.
- § 10's upgrade manifest refresh row: after the owner call reports a successful removal, both
  ports lstat this estate's own `estate.json` path (Swift `estate.manifestURL`; Rust
  `declaration_removed`), and only "no such file" counts as removed. A file or link left there
  gives the reason `the plaintext declaration is still present after its removal`; any other
  lstat failure gives `the plaintext declaration's removal could not be confirmed: <error>`, with
  `<error>` in Rust's `io::Error` form, e.g. `Permission denied (os error 13)`. Either fails the
  repair closed with the shared line, the same bytes in both ports. New gates named in the row:
  Swift `aRemovalThatLeavesTheDeclarationFailsClosed`,
  `convergeOnlyFailedDeclarationRemovalFailsClosed` and
  `alreadyUpToDateFailedDeclarationRemovalFailsClosed`; Rust
  `declaration_repair_that_leaves_the_declaration_in_place_writes_nothing_and_returns_false`,
  `declaration_repair_fails_closed_on_a_link_or_an_unconfirmed_removal` and
  `upgrade_converge_only_with_unremovable_manifest_fails_closed`.
- Anchor re-pin, same version: § 10's upgrade manifest refresh row, Swift `refreshManifest`
  `:2428-2465` to `:2430-2487` (repair `:2437-2444` to `:2439-2466`), `ManifestRefreshOutcome`
  `:2405-2417` to `:2405-2418`, `runEstatePrefix` `:3006-3015` to `:3028-3037`,
  `EstatePrefixOutcome` `:2982-2992` to `:3004-3014`, `runConvergence` `:2708` to `:2730` and
  its prefix call `:2721` to `:2743`, the private wrapper `:2473-2492` to `:2495-2514`,
  `homeDirectoryOverride` `:3021` to `:3043`, `releaseDownloaderOverride` `:3027` to `:3049`,
  `installStepsFactory` `:3035` to `:3057`, `installSteps` `:3039-3044` to `:3061-3066`,
  `codexPluginRunnerOverride` `:3050` to `:3072`, `codexPluginRunner()` `:3054-3056` to
  `:3076-3078`, `UpgradeForwardingRouteTests.swift` `:221`, `:238`, `:273` to `:310`, `:327`,
  `:405`; Rust `refresh_manifest_with` `:3136-3213` to `:3220-3300`, repair `:3142-3156` to
  `:3226-3243`, provision `:3181-3200` to `:3268-3287`, and `refresh_manifest` `:3112-3122` to
  `:3194-3204`.
- Same version, comment fidelity: § 10's upgrade manifest refresh row no longer says a throwing
  remover leaves the manifest as found. A failed repair promises that nothing later in that run of
  the estate steps is written for the estate (a normal upgrade's re-exec fallback runs the steps
  once more, SPEC § 5.16), not that `estate.json` is unchanged: a removal that ran but cannot be
  confirmed may already have changed it (SPEC § 5.16). The Swift `--backfill-only` help text now names a failed
  plaintext declaration repair, beside a refused schema version, as stopping the sequence; no flag,
  exit code or output line changes. Anchor re-pin in § 10's row: Swift `refreshManifest`
  `:2430-2487` to `:2437-2494`, `ManifestRefreshOutcome` `:2405-2418` to `:2405-2422`, repair
  `:2439-2466` to `:2446-2473`, post-removal lstat `:2446-2465` to `:2453-2472`, `runEstatePrefix`
  `:3028-3037` to `:3038-3047`, `EstatePrefixOutcome` `:3004-3014` to `:3012-3023`,
  `runConvergence` `:2730` to `:2738` and its prefix call `:2743` to `:2751`, the private wrapper
  `:2495-2514` to `:2503-2522`, `homeDirectoryOverride` `:3043` to `:3053`,
  `releaseDownloaderOverride` `:3049` to `:3059`, `installStepsFactory` `:3057` to `:3067`,
  `installSteps` `:3061-3066` to `:3071-3076`, `codexPluginRunnerOverride` `:3072` to `:3082`,
  `codexPluginRunner()` `:3076-3078` to `:3086-3088`; Rust `refresh_manifest_with` `:3220-3300`
  to `:3223-3303`, repair `:3226-3243` to `:3229-3246`, provision `:3268-3287` to `:3271-3290`,
  `declaration_removed` `:3302-3314` to `:3305-3317`, and `refresh_manifest` `:3194-3204` to
  `:3196-3206`.
- Same version: § 10's upgrade manifest refresh row names two new Swift seam gates,
  `aDanglingLinkLeftAtTheManifestPathFailsClosed` (`:478`) and `anUnconfirmableRemovalFailsClosed`
  (`:510`), the twins of Rust `declaration_repair_fails_closed_on_a_link_or_an_unconfirmed_removal`;
  `aRemovalThatLeavesTheDeclarationFailsClosed` is re-pinned `:425` to `:451`
  (`UpgradeRefreshManifestKeyOrderTests.swift`).
- Same version, review correction: § 10's upgrade manifest refresh row scopes the failed-repair
  guarantee to the run of the estate steps and the invocation that ran it, and names the existing
  re-exec fallback that runs the steps and the repair once more after a failed `--converge-only`
  child (SPEC § 5.16); the fallback itself is unchanged. The 3.11.0 entry above that said a failed
  removal "makes `upgrade` exit 1", and the comment-fidelity entry above, are corrected in place to
  the same scope. Anchor re-pin in the
  row: Swift `runEstatePrefix` `:3038-3047` to `:3040-3049`, `EstatePrefixOutcome` `:3012-3023` to
  `:3014-3025`, `runConvergence` `:2738` to `:2740` and its prefix call `:2751` to `:2753`, the
  private wrapper `:2503-2522` to `:2505-2524`, `homeDirectoryOverride` `:3053` to `:3055`,
  `releaseDownloaderOverride` `:3059` to `:3061`, `installStepsFactory` `:3067` to `:3069`,
  `installSteps` `:3071-3076` to `:3073-3078`, `codexPluginRunnerOverride` `:3082` to `:3084`,
  `codexPluginRunner()` `:3086-3088` to `:3088-3090`; Rust `refresh_manifest_with` `:3223-3303`
  to `:3225-3305`, repair `:3229-3246` to `:3231-3248`, provision `:3271-3290` to `:3273-3292`,
  `declaration_removed` `:3305-3317` to `:3307-3319`, and `refresh_manifest` `:3196-3206` to
  `:3198-3208`.
- Anchor re-pin record: the `UpgradeCommand.swift` and `upgrade.rs` anchors in § 2.4 and § 10 were
  re-pinned to the current code. This version is booked above 3.10.0, which had already shipped; the
  3.10.0 entry and the header are as 3.10.0 shipped them.

### 3.10.0 -- 2026-10-28

- Same version, later in the day (amk-mount-stamp-check-swift; MINOR): a new § 10 row,
  the mount format-stamp check before the served estate opens (`ServeMounts.requireCurrentFormats`), with
  its Rust difference (SPEC § 10.1 D-19). The `ServeCommand.swift` anchors in the § 2.2 `db delete`
  row, the § 2.4 `MOOTX01_HTTP_PORT` and `MOOTX01_RESIDENCY` rows and the § 10 live-resident probe
  row were re-pinned, as were the `ServeMounts.swift` and `ServeCommand.swift` anchors in the new
  § 10 row. The public command surface is unchanged.
- Companion to MOOTX01_CLI_SPEC 3.10.0. MINOR (VERSIONING § 3.3): the public CLI surface (commands,
  options, exit codes) is unchanged. The change is in what the Swift `serve` and each Swift `serve --mount`
  do with an existing SQLite estate: its format stamp is checked before any DDL, ledger, stamp, manifest,
  conversion, normalization, key-mint, `estate.pid` or other estate write (the guarantee starts after
  catalog selection; the catalog open's legacy flat-layout adoption, GeniusLocusKit-owned and open under
  R-287 item 1, and the raw SQLite connection setup before the check are outside it, SPEC §§ 5.3, 5.5),
  and a stamp that is not current is refused with the
  `mootx01 serve fatal:` text in SPEC § 5.5 and § 5.17. A new estate keeps its create, prepare and
  manifest write. This entry is Swift only; the Rust serve is not changed by it.
- Anchors re-pinned to the current code (the `ServeCommand.swift` rows listed in the header and the
  § 2.2, § 2.4 and § 10 rows above). The `serve` registry anchor `ServeCommand.swift:37` and the
  `MOOTX01_FROZEN` anchor `:87` are unchanged. The `:92-95` in-memory refusal is unchanged.
- The pair shares one version (VERSIONING § 5, rule 6).

### 3.9.4 -- 2026-10-28

- Companion to MOOTX01_CLI_SPEC 3.9.4. PATCH (VERSIONING § 3.3): the public CLI surface
  (commands, options, exit codes, output) is unchanged. § 10's upgrade manifest refresh row now
  names a fourth module-internal test seam, `UpgradeCommand.codexPluginRunnerOverride`
  (`UpgradeCommand.swift:2994`, nil in production) read by `codexPluginRunner()` (`:2998-3000`),
  which supplies the Codex CLI runner of the plugin-manifest refresh; the re-exec fallback gate
  binds a recording stub through it, so no `codex` process starts, and asserts the stub recorded
  the `plugin list --json` listing. The three gate anchors in `UpgradeForwardingRouteTests.swift`
  are re-pinned to `:221`, `:238` and `:273`. The pair shares one version (VERSIONING § 5,
  rule 6).
- Parity: a Swift-only module-internal test seam; production behaviour is unchanged. The Rust
  port already takes the runner as a parameter (`apply_codex_plugin(cli)`), and its
  `codex_cli_home_matches` (`rust/src/core/depth.rs:211-214`) refuses a non-`$HOME` home, so no
  Rust test starts `codex`. `convergePluginPackages` and `InstallCommand` keep the production
  runner; no test reaches them.

### 3.9.3 -- 2026-10-28

- Companion to MOOTX01_CLI_SPEC 3.9.3. PATCH (VERSIONING § 3.3): the public CLI surface
  (commands, options, exit codes, output) is unchanged. § 10's upgrade manifest refresh row now
  names the one estate prefix that carries the registered-estate key custody to all three
  refresh routes, `runEstatePrefix(estate:home:provideKey:)`; the three module-internal test
  seams (`homeDirectoryOverride`, `releaseDownloaderOverride`, `installStepsFactory` read by
  `installSteps`); and one behavioural gate per route. The pair shares one version (VERSIONING
  § 5, rule 6).
- § 10 (the upgrade manifest refresh row, PATCH, same version): the residue that called the
  forwarding ungated is retired. The `UpgradeCommand.swift:247`, `:427` and `:550` sites, the
  `runConvergence` source-only check at `:2672`, and the source pins at
  `UpgradeCommandSourceTests.swift:126` and `:185` are withdrawn. A code change deleted
  those pins and added the route gates, so every site is now pinned by behaviour. The 3.9.2
  clause that the two Swift gates pin the forwarding in general is removed, since the forwarding
  is now pinned route by route. This entry changes no code and no behaviour.
- Anchor re-pin, same version, on 2026-10-28: in § 10's upgrade row, `keyProvider` `:171-185` to
  `:171-188`; `UpgradeCommand.run()` `:187-190` to `:190-193`; `run(provideKey:)` `:197` to `:200`;
  the converge-only call into `runConvergence` `:247` to `:246`; the up-to-date prefix call
  `:427` to `:424`; the re-exec fallback call `:550` to `:548`; the `runConvergence` prefix call
  `:2672` to `:2671`. Unchanged: `UpgradeCommand.swift:281`, the private wrapper `:2428-2442`,
  `refreshManifest` `:2397-2425`, `ManifestRefreshOutcome` `:2382-2391`, and the Rust `upgrade.rs`
  anchors in the same row.

### 3.9.2 -- 2026-10-27

- Companion to MOOTX01_CLI_SPEC 3.9.2. PATCH (VERSIONING § 3.3): the public CLI surface
  (commands, options, exit codes, output) is unchanged. § 10 (the upgrade manifest refresh
  key-order row) now names the internal task-local `UpgradeCommand.keyProvider`, which the
  parameterless `run()` passes to `run(provideKey:)`. The pair shares one version (VERSIONING
  § 5, rule 6).
- Anchor re-pin, same version: the Swift cites in that row move to the current lines
  (`UpgradeCommand.refreshManifest` `:2397-2425`, outcome `:2382-2391`, `run()` `:187-190`,
  `run(provideKey:)` `:197`, the private wrapper `:2428-2442`).
- Anchor re-pin, same version, on 2026-10-27: the Rust `upgrade.rs` anchors in § 10 (the upgrade manifest refresh row) were re-pinned by +34 lines after a change inserted a test at `upgrade.rs:2857-2890`; `refresh_manifest_with` is now `:2903` (provision `:2929-2947`) and `refresh_manifest` is `:2895-2899`.
### 3.9.1 -- 2026-10-26

- Companion to MOOTX01_CLI_SPEC 3.9.1. PATCH (VERSIONING § 3.3): a correction. The public
  CLI surface (commands, options, exit codes, output) is unchanged; two internal signatures
  were added or changed, as listed in the next bullet. The pair shares one version (VERSIONING
  § 5, rule 6).
- § 10 (the upgrade manifest refresh key-order row) is updated to the current signatures:
  `UpgradeCommand.run()` calls the single execution body `run(provideKey:)`, whose production
  value is the owner provider (`EstateOpenPosture.provideKeyWithOrigin(for:)` on macOS, nil
  elsewhere). The private Swift wrapper takes the provider as a parameter. The Rust row names
  the platform-default backup location that `refresh_manifest` passes to `refresh_manifest_with`.
  The key-provision rule covers an empty or absent registered SQLite estate.
- Anchor re-pin, same version: the Swift and Rust cites in that row move to the current lines
  (`UpgradeCommand.refreshManifest` `:2387-2415`, outcome `:2372-2381`, `run()` `:172-180`,
  `run(provideKey:)` `:187`, the private wrapper `:2418-2432`; `refresh_manifest_with`
  `upgrade.rs:2869`, its provision `upgrade.rs:2895-2913`, and `refresh_manifest`
  `upgrade.rs:2861-2865`).
- Anchor re-pin, same version, on 2026-10-26: `UpgradeCommand.matrixRecordsUpgrade` `:677-698`
  -> `:690-712`; `UpgradeCommand.grantReissueLines` `:706-714` -> `:720-728` (the § 10
  matrix-records row); the `MOOTX01_VERSION` cite in § 2.4, `UpgradeCommand.swift:336` -> `:335`;
  the `MOOTX01_REPO` cite in § 2.4, `UpgradeCommand.swift:179` -> `:168`.

### 3.9.0 -- 2026-10-25

- Companion to MOOTX01_CLI_SPEC 3.9.0, from request sqlite-open-routing-mootx01
  (R-261 step 2). MINOR (VERSIONING § 3.3): documented behaviour added. No signature,
  flag, command or exit code changes. The pair shares one version (VERSIONING § 5,
  rule 6).
- § 7 (the `CommunitySourceEstateAccess` keyed-open paragraph) records the
  initialisation refusal. `openExclusive()` and `verifyReadOnlyOpen(destination:)`
  open through `SQLiteOpen.sqliteOpenV2`. When SQLite's recorded first initialisation
  failed, they throw `StorageError.sqliteInitializeFailed(rc:)` unchanged, not
  wrapped in `CommunityDaemonError`, before any key or write, keeping no handle.
- Production changes: Swift `CommunitySourceEstateAccess.openExclusive()` and
  `verifyReadOnlyOpen(destination:)` (`apps/mootx01/Sources/MootCommunityDaemon/CommunitySourceEstateAccess.swift`);
  Rust `repair_reused_audit_dialect` and `format_reuse_open_error`
  (`apps/mootx01/rust/src/commands/install.rs`). The Rust reuse open passes the refusal
  Display through unchanged; any other storage error keeps `cannot inspect reused estate <path>: <error>`.
- Tests: Swift `openExclusiveRefusalPropagatesUnchanged` (T1) and
  `verifyReadOnlyOpenRefusalPropagatesUnchanged` (T2), which assert
  `StorageError.sqliteInitializeFailed(rc: 21)`
  (`apps/mootx01/Tests/MootCommunityDaemonTests/CommunitySourceEstateAccessOpenRoutingTests.swift`).
  Rust has mapping tests only: `reuse_open_initialization_refusal_preserves_display_text`
  and `reuse_open_backend_error_includes_estate_path` (`install.rs:1269`, `install.rs:1279`).
  No end-to-end Rust refusal test exists: the initialisation override seam is
  `#[cfg(test)] pub(crate)` inside estate-encryption, unreachable from this zone.
- Anchor re-pin, same version: the Rust cites in the § 5.16 table were stale against HEAD.
  `install.rs:1189-1195` moved to `install.rs:1173-1174` (key-provision guidance);
  `install.rs:1174-1195` moved to `install.rs:200-204` (command prefix) and
  `install.rs:1160-1163` (manifest-failure text).
- Swift anchor re-pin, same version: in the § 5.16 contract references,
  `InstallCommand.swift:953-999` -> `:942-966` (key-before-manifest helper),
  `:991-992` -> `:980-981` (provision guidance), and `:981-999` -> `:982-985`
  (manifest-failure clauses). The Rust helper cite is narrowed from `install.rs:1207-1254`
  to `install.rs:1209-1236`. § 7 and the Swift throws comments distinguish errors
  thrown by the entry point from non-OK open return codes handled as `CommunityDaemonError`.

### 3.8.1 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.8.1, from db-delete-refusal-exit-3 (Kong K-567 and
  K-578): PATCH (VERSIONING § 3.3). Swift `db create`, `db register`, `db unregister`
  and `db open` operational refusals now throw `DbRefusal`, and a fail-closed creation
  error throws `DbFailure`, where they threw `ValidationError`. They print the unchanged
  text after `Error: ` with no usage text and exit 1, as Rust does. They were exit 64.
- K-578: Swift `db delete` off macOS runs the unknown-name, `default`, active and
  mounted checks of SPEC § 5.14 before its owner-authentication refusal, as Rust does.
  The off-macOS refusal is `DbRefusal`, exit 1, same text.
- Rename, current-state text only: `DbDeleteRefusal` and `DbDeleteFailure` are now
  `DbRefusal` and `DbFailure`. Current-state anchors re-pinned to the current source.
  The changelog entries below keep the names and anchors they were written with.
- Limit: the off-macOS branch is compiled out on macOS, so no test executes it there.
  It is pinned by the source test `DbDeleteOffMacOSRefusalSourceTests`.
- Exit codes change for the Swift `db create`, `db register`, `db unregister` and
  `db open` refusals above (64 to 1); off-macOS `db delete` changes its check order
  (K-578, above). No command, flag, text or public signature changes. The pair shares
  one version (VERSIONING § 5, rule 6).

### 3.8.0 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.8.0, from serve-frozen-in-memory: ruling S-61.
  MINOR (VERSIONING § 3.3): a new user-visible refusal. `serve --in-memory` with the
  frozen posture is refused with exit 1, before any catalog open, after the frozen
  `--mount` refusal and before the frozen and HTTP refusal. No signature, flag or
  exit code is added or removed; the serve command's flags are unchanged.
- Production change in both ports: Swift `ServeCommand.run`
  (`Sources/mootx01/Commands/ServeCommand.swift:92-95`) and Rust `serve::run`
  (`rust/src/commands/serve.rs:288-290`). Tests: Swift
  `frozenInMemoryIsRefusedBeforeAnythingOpens` (`Tests/Mootx01CLITests/MultiEstateMountTests.swift:623`);
  Rust `frozen_in_memory_is_refused_before_anything_opens` (`rust/tests/multi_estate_mount.rs:799`).
- § 2.4: the `MOOTX01_FROZEN` cite is re-pinned to `ServeCommand.swift:87` and
  `serve.rs:261-271`, the lines that resolve the posture and write the flag into the
  environment.
- Additional cites re-pinned: § 2.2 (`db delete` live-resident helper), § 2.4
  (`MOOTX01_HTTP_PORT` and `MOOTX01_RESIDENCY`), and § 10 (live-resident probes,
  port-hunt constants, residency posture, mount set, estate deletion and mount open).
- Companion to MOOTX01_CLI_SPEC 3.8.0, which carries the § 5.4 refusal line and its
  order. The pair shares one version (VERSIONING § 5, rule 6).

### 3.7.2 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.7.2, from db-delete-refusal-exit-2: PATCH
  (VERSIONING § 3.3). The estate-deletion row's off-macOS refusal is `DbDeleteRefusal`
  (`DbCommand.swift:795-802`), exit 1, with no usage text; it was `ValidationError`,
  exit 64 with the usage text. The text is unchanged. This documents SPEC § 5.14.
- Limit: the off-macOS branch is compiled out on macOS, so no test executes it on
  the macOS host. It is pinned by the source test `DbDeleteOffMacOSRefusalSourceTests`.
- The Rust port has no equivalent path. Its `db delete` has no platform gate.
- The only exit-code change is that refusal's, 64 to 1, off macOS. No command, flag
  or public signature changes. The pair shares one version (VERSIONING § 5, rule 6).

### 3.7.1 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.7.1, from db-delete-refusal-exit: R-242 parity.
  PATCH (VERSIONING § 3.3): the estate-deletion row now lists all five `db delete`
  refusals (unknown name, `default`, active estate, mounted, live resident) as
  `DbDeleteRefusal` (`DbCommand.swift:795-802`), exit 1. Swift's unknown-name,
  `default` and active refusals were `ValidationError` (exit 64 with usage text);
  they move to `DbDeleteRefusal`, matching Rust's bare line and exit 1. The texts
  are unchanged. This documents the contract SPEC § 5.14 already states; no command,
  flag, exit code or public signature changes. The parse and `ValidationError`
  exit-64 rule at `:462-464` is unchanged.

### 3.7.0 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.7.0, from onnx-runtime-load: R-140 G-1(a).
  MINOR (VERSIONING § 3.3): no signature, flag, exit code or output is removed.
- § 2.1 documents that Rust `commands::dispatch` (`rust/src/commands/mod.rs:62-121`)
  calls `aria_mcp::runtime::configure_onnx_runtime_from_settings` with
  `EstateCatalog::configuration_directory()` before it routes, recording
  `recall_compression.ort_library` as the process ONNX Runtime path. A later host
  call replaces that path only when its settings name `ort_library`, and it has no
  effect once a runtime has loaded. Version, help and `<subcommand> --help` record
  nothing (`main.rs:31-49`, `cli.rs:468`). The dispatch cite moves from `:48-104` to
  `:62-121`. Rust only; the Swift port uses Core AI.
- § 11: the Rust integration-test program `rust/tests/main.rs` has 19 file modules.
  `onnx_runtime_load_dispatch` (`rust/tests/onnx_runtime_load_dispatch.rs`) is the
  gate module for this change, run with `CARGO_TEST_ARGS="--test main onnx_runtime_load_dispatch::"`.
- Companion to MOOTX01_CLI_SPEC 3.7.0, which carries the § 5.1 requirement and the
  § 10.3 removal. The pair shares one version (VERSIONING § 5, rule 6).

### 3.6.0 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.6.0. MINOR (VERSIONING § 3.3): `mootx01 upgrade` prints one new transcript line in both ports, the access-field repair's `accepted outside the trust floor` report (Swift `UpgradeCommand.accessFieldRepairLines`, Rust `access_field_repair_lines`). It prints whenever the rows the repair counts as accepted with trust outside 3-5 (LOCUSKIT_SPEC 6.2.0, S-41) sum above zero, independent of the repaired total, and it repeats on every run because the counts are read from the post-repair bitmap each run. The repair is report-only: it does not move those rows into trust 3-5. No command, flag, exit code or argument changes, and no public signature changes. The line's exact text is INSTALLER_INTERFACE 2.44.0. Pinned by the Swift `UpgradeAccessFieldRepairStepTests.accessFieldRepairLinesReportAcceptedOutsideFloor` and the Rust `access_field_repair_lines_report_accepted_outside_floor`.

### 3.5.1 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.5.1. PATCH: the Rust twin of the Swift `DbDeleteAuthenticationTests.symlinkedEstateDirectoryRefusedBeforeLiveResident` is renamed from `directory_refusal_precedes_live_resident_probe` to `symlinked_estate_directory_refused_before_live_resident`, the snake_case of the Swift name, so the twin pair matches by name (K-542). Test name only; no production change and no change to the CLI contract.

### 3.5.0 -- 2026-10-24

- Companion to MOOTX01_CLI_SPEC 3.5.0, from db-delete-path-followups: R-242
  (Perkins B), items 2, 3, 6 and K-222. MINOR (VERSIONING § 3.3): `db delete` gains
  two refusals, a mounted estate (before owner authentication) and a live resident
  (the last check), and no signature or flag is removed. Swift's `performDelete`
  gains the defaulted `liveResident: (URL) -> ResidentMarker?` parameter; Rust's
  `delete` gains the test seam `create_cleanup_hooks::Guard::with_live_resident`.
  Every `file:line` cite in this document that points into `DbCommand.swift`, `cli.rs`,
  `commands/db.rs`, `DbDeleteAuthenticationTests.swift` or EstateEncryption's `lib.rs` is
  checked against its current symbol span, and the stale ones are re-pinned (§ 2.2,
  § 3.2, § 10). The pair shares one version (VERSIONING § 5, rule 6).
- § 5.14 ordering: the directory refusal precedes the live-resident probe, and both
  ports pin it: Swift `symlinkedEstateDirectoryRefusedBeforeLiveResident`
  (`DbDeleteAuthenticationTests.swift`) and Rust `symlinked_estate_directory_refused_before_live_resident`
  (`commands/db.rs`).
- § 2.2, `provide_install_key` prose: the wrong-length `db.key` repair is attributed to
  PersistenceKit's re-export of EstateEncryption's `repair_install_key` (was named as
  PersistenceKit's own).
- Estate-deletion row: Swift's `performDelete` throws `DbDeleteRefusal` (`:795-802`)
  for the mounted refusal, as for the directory and live-resident refusals, so
  ArgumentParser prints the line after `Error: ` with no usage text and exits 1,
  matching Rust's bare line and exit 1 (R-242 item 1). A `ValidationError` there
  exited 64 with the usage text. The mounted text's code span is double-backticked
  so its inner backticks and `<name>` render.

### 3.4.2 -- 2026-10-24

- § 11 describes the single Rust integration-test program, `rust/tests/main.rs`,
  its 18 file modules, and module-name filtering. Tests that use the first-wins
  mootai child slot re-run themselves in isolated child processes. Two behaviour-preserving production
  changes ride with it: `dream` (Rust) stops its lease heartbeat at once, and
  `release.rs` gives the minisign probe and verification separate bounds
  (production passes `MINISIGN_TIMEOUT` for both). PATCH: test layout, those
  two production changes and documentation; the CLI contract is unchanged.
  Companion to MOOTX01_CLI_SPEC 3.4.2.

### 3.4.1 -- 2026-10-23

- Companion to MOOTX01_CLI_SPEC 3.4.1. K-441: the § 10 concordance row for `upgrade`'s
  manifest refresh key order re-pins the Rust anchors to `refresh_manifest_with`
  (`commands/upgrade.rs:2824`, provision `:2842-2859`). PATCH (VERSIONING § 3.3):
  documentation correction only. The pair shares one version number.

### 3.4.0 -- 2026-10-23

- Companion to MOOTX01_CLI_SPEC 3.4.0. K-418: the § 10 concordance gains a row for
  `upgrade`'s manifest refresh key order. Swift `UpgradeCommand.refreshManifest(estate:now:provideKey:)`
  (`UpgradeCommand.swift:2364-2387`) and its outcome enum `ManifestRefreshOutcome`
  (`:2349-2358`) are module-internal seams, not public surface; Rust is
  `refresh_manifest_with` (`commands/upgrade.rs:2793`). The Swift refresh now provides an
  empty registered estate's Keychain key before an encrypted manifest write, matching Rust.
  MINOR (VERSIONING § 3.3): a Swift behaviour change. The pair shares one version
  (VERSIONING § 5, rule 6).

### 3.3.2 -- 2026-10-23

- Companion to MOOTX01_CLI_SPEC 3.3.2, with the install-key-repair feature
  (R-207). K-387: off-exchange commit SHAs in the preface and the changelog are
  replaced with the feature names cli-option-syntax and db-create-cleanup-parity-2.
  Editorial; no interface change. PATCH; the pair shares one version
  (VERSIONING § 5, rule 6).

### 3.3.1 -- 2026-10-23

- § 1.1 records that `SignalLogBuilder.target(settingsDirectory:)` reads the
  recall signal log keys through MootProductIdentity `Settings.load` under B-8a
  (R-236 items 2 and 4; R-65): a refused `config.json` configures no log, as in Rust.
- Names `MootFactExtractorActivationTests` among the targets whose `Developer`
  trait defines `MOOTX01_DEVELOPER`.
- Companion to MOOTX01_CLI_SPEC 3.3.1. PATCH for corrected reader wiring and
  trait documentation; the pair shares one version (VERSIONING § 5, rule 6).
  No signature, CLI command or flag changes.

### 3.3.0 -- 2026-10-23

- § 2.2 and § 10 follow MOOTX01_CLI_SPEC § 5.14 (R-217 items 4-6; R-219
  item 7): after the six checks, a non-federating UUID read makes no identity-store
  contact; identity-key disposal precedes entries, db key, empty directory and
  catalog record. Swift deletes the Keychain item; Rust deletes the per-user
  identity key file. A missing item or file succeeds, a disposal error keeps the
  estate intact, and an unreadable UUID warns and skips identity-key disposal.
- Records Swift's `readEstateID`, `disposeIdentityKey` and stderr-defaulted `warn`
  seams, Rust's `identity_folder`, `now_millis` and `warn` parameters and
  `read_estate_id_for_delete`, and the shared warning-write refusal before any
  entry, db key, directory or catalog record is removed. Swift's `warn` is throwing;
  its default checks `fputs` for `EOF` and displays the captured `errno` through
  `strerror`. Both ports use the same refusal line, apart from their cause display.
- Re-pins every `DbCommand.swift` and `db.rs` body anchor for identity-key-first
  deletion, including the Swift anchors shifted by warning-write parity rework;
  historical changelog entries are unchanged.
- Companion to MOOTX01_CLI_SPEC 3.3.0 § 5.14. MINOR for an added requirement
  (VERSIONING § 3.3); the pair shares one version (VERSIONING § 5, rule 6).
  No CLI command or flag is added.

### 3.2.0 -- 2026-10-22

- keyed-open-cipher-check (K-333, R-245): § 7 records the keyed-open refusal for
  `CommunitySourceEstateAccess`. `openExclusive()` and `verifyReadOnlyOpen(destination:)`
  call `EstateEncryptionMigrator.requireCipherActive(_:schema:)` after keying and
  refuse with `cipherInactive(schema:)` unless `PRAGMA <schema>.cipher_status`
  returns `1`. A failed `cipher_status` read passes through unchanged as
  `MigrationError.sqlite(step: "cipher status", detail:)`. The refused open closes
  its handle and changes no estate or sibling file.
- Companion to MOOTX01_CLI_SPEC 3.2.0. The pair adds a keyed-open requirement to an
  existing surface (MINOR, VERSIONING § 3.3) and keeps one shared version
  (VERSIONING § 5, rule 6). No command, flag or public signature of this surface is
  added or changed.

### 3.1.0 -- 2026-10-22

- cli-option-syntax (R-218, including its empty-`=` correction; K-273): § 2.3
  points to MOOTX01_CLI_SPEC § 5.22 for declared long-option syntax in both
  binaries and both ports, including tail exceptions and unchanged diagnostics.
- § 2.3 states preference get/set's option placement before `--`, matching
  ArgumentParser; the preference twins verify the unchanged Swift behaviour.
- Re-pins active `cli.rs` anchors in the registries, command and option tables,
  mount note and argv dispatch to the working tree as of 2026-10-22 after the
  preference fix and `take_value` removal. § 5.4 re-pins `mootai.rs` anchors to
  that same working tree, including the stress rewrite from cli-option-syntax, and
  distinguishes D-16's Rust-only `--threads` surface from the shared option
  grammar. Earlier changelog anchors are historical.
- Companion to MOOTX01_CLI_SPEC 3.1.0. The pair adds an option-syntax requirement
  (MINOR, VERSIONING § 3.3) and keeps one shared version (VERSIONING § 5, rule 6).
  No command or flag is added by this documentation change.

### 3.0.1 -- 2026-10-22

§ 2.2 (install-key-repair, R-79, R-200, K-229): replaces the unusable-key notice with
its in-place-repair text, records the shared provision path and its repair-failure
template, and states why create cannot reach the outcome while install and upgrade
can. Upgrade repairs wrong-length keys silently and refuses on failure; Swift has
no product file-key repair counterpart or custody re-export (R-211). Records install's
key-before-manifest order and the identical retained-key/no-key manifest-failure texts; retry reuses the
key, nothing is discarded, and R-33's create-cleanup exception is not widened. § 2.4's
service-environment citation now points to `InstallCommand.swift:603-613` rather than
the old launchctl-result lines. Companion to MOOTX01_CLI_SPEC 3.0.1 §§ 5.16 and 5.19.
PATCH under VERSIONING § 1.3: existing behavior corrected, no new public interface
or schema. Historical changelog entries are unchanged.
The `db.rs` body anchors shifted by this change were re-pinned to the current code.

- § 2.2 rework (R-237): corrects the unreadable-key repair premise. EstateEncryption's
  repair refuses an unreadable `db.key`; mootx01 reports it before any manifest write,
  with the key file and backup record left as found and no mootx01 pre-read. Quotes
  the new repair-failure template, names the two EE-dependent unreadable-key gates
  and their readable-differing control, and states why Swift has no counterpart test.
- § 2.2 rework (F-3): Rust provision-failure guidance names `estate.json`, avoids a
  doubled period, and differs from Swift's existing wording without manual removal.
- § 2.2 rework (F-5): stale-declaration failures exit 1 in both ports; MOOTX01_CLI_SPEC
  § 5.16 gives the code evidence, including Swift's plain-error path rather than
  its separate `--no-encrypt` `ValidationError`.
- Rework anchors: re-pins the shifted `db.rs` and `install.rs` citations in § 2.2,
  § 10 and this 3.0.1 entry; `DbCommand.swift` anchors and historical changelog
  entries are unchanged. Both documents take 3.0.1 because 3.0.0 was taken on exchange by db-create-cleanup-parity-2.

### 3.0.0 -- 2026-10-22

§ 2.2 and § 10 (R-216; MAJOR, a requirement redefined and a contract line removed): the `db delete` anchors are
re-pinned to HEAD (`DbCommand.swift:435` and `:495`, `cli.rs:774`, `commands/db.rs:860`), and so are the other `db`
rows and the § 10 mount row. The surface rows now state
the one refusal text that every estate-directory inspection error produces in both ports, the removal order both
ports use, in which the emptied directory is the rerun marker, and the one success line both ports print. The
Swift acceptance of a genuine `ENOENT` and the absent-directory success line are removed, and the 2.59.6
port-difference sentences are withdrawn and removed from the 2.59.6 entry. The re-list before the key is disposed of (R-33) is specified in MOOTX01_CLI_SPEC § 5.14, with its one refusal text. The path-name precondition for `db delete` (R-233) is stated there too, and one sentence in the `db delete` paragraph above points to it; no code changes. Swift's `performDelete` gains a defaulted `removeEntry` parameter, and Rust's `delete` writes `Aborted.` and the success line to a `report: &mut dyn Write` sink. The `db` command rows, the estate-deletion row and the mount row are re-pinned to db-create-cleanup-parity-2; the anchors quoted earlier in this entry are the historical record. Companion to MOOTX01_CLI_SPEC 3.0.0 § 5.14. No new CLI command or flag.

- Re-pins the § 2.2 Swift `db delete` anchor to the `commandName` line, keeping
  the `performDelete` note. The § 10 deletion row states the post-helper
  `catalog.remove` failure edge in both ports. Companion SPEC § 5.14 now states
  the re-list's not-found and listing-failure branches, lossy entry-name display,
  and Rust-only success- and abort-report write failures; its Swift Keychain-help
  and notice-print anchors are corrected too.
- Re-pins the § 10 matrix-records row's Rust anchors (`matrix_records_upgrade_in`,
  `grant_reissue_lines`, `commands/upgrade.rs`) to the current code. No interface change.

### 2.59.6 -- 2026-10-22

§ 2.2 and § 10 (K-233): re-pins the database-command anchors to the current Swift command registrations and Rust
implementations. Records `performDelete`'s error-returning `disposeKey: (URL) -> [any Error]` seam, the
files/Keychain-key/record order, and failure retaining the record; Swift's `DbDeleteFailure` prints after `Error: `
with no usage text and exits 1,
matching Rust. The Rust concordance preserves helper-failure retry and names the separate
post-helper catalog failure whose rerun refuses at `could not inspect`. Records `performDelete`'s
`report: (String) -> Void` stdout seam. Companion to MOOTX01_CLI_SPEC 2.59.6 § 5.14 (R-33); no new CLI command or flag.

### 2.59.5 -- 2026-10-21

§ 2.2 and § 10 (K-202): the `db create`, `db register`, `db unregister`, `db list`, `db open`, `db mount`, `db unmount`,
`db delete` and `db set-password` anchors are re-pinned to the current `DbCommand.swift` and `commands/db.rs` lines
after the K-202 `db create` cleanup change. Companion to MOOTX01_CLI_SPEC 2.59.5, whose § 5.14 carries the `db create`
cleanup parity rule; this document states no cleanup rule and adds no cleanup section. No interface change.

### 2.59.4 -- 2026-10-20

§ 2.5 (R-93, R-123): both ports run the pre-encryption orphan guard. The trigger is a canonical file that is
absent, a dangling link, or zero-length beside the aside, and the zero-length case shares the missing-file
refusal text. The Swift commands reach the guard through `EstateOpenPosture` and the PersistenceKit SQLite open;
Swift `install` does not call it. Swift `db create` refuses an orphaned name with "already registered" or
"already exists" before reaching the guard and does not show the recovery text; Rust `db create` runs the guard
first. The "no Swift command" and "wiring lands later" sentences are removed; D-18 names the Swift `db create`
divergence and the Swift `--replace-db` gap. Companion to MOOTX01_CLI_SPEC 2.59.4 (K-33 `db create` cleanup rule,
§ 5.21 maintainer-tooling launchd note, R-137 path check, R-136 ruling form). No interface change.

### 2.59.3 -- 2026-10-20

Version aligned with the app specification (2.59.3: `db delete` refuses a symbolic-link or non-directory estate
directory with one message in both ports). The `db delete` row's Rust anchor re-pinned to `commands/db.rs:786`, and the
anchors the new helper shifted re-pinned with it: `db mount` to `commands/db.rs:718`, `db unmount` to `:746`,
`db set-password` to `:856` (the § 2.2 command table and the § 10 mount and unmount row). No interface change.

### 2.59.2 -- 2026-10-20

§ 10: the matrix-records upgrade seam anchors re-pinned against the code: `UpgradeCommand.swift:677-698` and
`:706-714`, `commands/upgrade.rs:404-410` and `:418-425`. No interface change.

### 2.59.1 -- 2026-10-20

Version aligned with the app specification (one number); no interface change.

### 2.59.0 -- 2026-10-20

- § 1.1: target `MootCoreAIWorker` is retired; `MootAICommand` lives in target `MootAIProgram`, linked by `mootai`
  and `MootFactExtractorActivationTests`. Products and trait anchors re-pointed (`Package.swift:33-69`, `:81`).
- § 1.2: the `moot-nuextract-worker` `[[bin]]` and its file are removed; `mootai` is the crate's only model child.
  MootProductIdentity's `fact_extraction_worker_executable` setting has no reader in `apps/mootx01`.
- § 2.2, § 2.3: the hidden `coreai-nuextract-worker` and `coreai-classifier-worker` subcommands are removed from
  the registry and the flag table. Registry anchors re-pointed (`MootMain.swift:104-136`, `:143-167`).
- § 5.1: `mootx01-daemon` no longer branches to a model worker; `CommunityResidentMain.runModelWorker` is removed.
  § 5.4 names `mootai` the only model child: every product process runs its hosted Core AI packages and the
  NuExtract Tiny in one `mootai serve` child. The Rust `mootai` usage names no worker options.
- § 7: `modelRuntimeConfiguration(host:settingsDirectory:executableURL:)` (parameter renamed from
  `workerExecutableURL`); `runModelWorker(arguments:)` removed.
- § 11: the inline extractor lane row is removed: no `apps/mootx01` source reads its define.
- Dropping the worker-executable asset from the Swift Tiny descriptor changes the Tiny's package id once
  (SPEC § 1); estates re-extract with the Tiny once.

### 2.58.1 -- 2026-10-19

- § 7 `CommunityResidentMain` anchors move two lines down: the public enum is at `CommunityResidentMain.swift:82`,
  `makeResidentServer` at `:559`, `residentServe` at `:592`. The 2.58.0 anchors were each two lines short (Kong
  K-57). No surface changes.

### 2.58.0 -- 2026-10-19

- § 7 adds the resident's HTTP server factories. `CommunityResidentMain.makeResidentServer` is public, because the
  contract host is a separate module. `CommunityResidentMain.residentServe` is module-internal: it returns the serve
  closure that `runProduction` passes to `AriaResident.runResidentDaemon`, and it builds the server over the roster
  the runner passes. The public enum anchor moves to `CommunityResidentMain.swift:82`.
- § 5.3 records that the contract host builds its HTTP server through `makeResidentServer` over an empty roster.
  The command surface is unchanged: no flag, environment variable, output line or exit code moves.

### 2.57.0 -- 2026-10-19

- The `fact-extractor-inline` Cargo feature is removed from `apps/mootx01/rust`, and its feature-table row
  is deleted. The fact-extraction Tiny loads only through the mootai child the process installs, so no
  build-time choice of extraction host remains in this binary. The command surface is unchanged: no flag,
  argument, output line or exit code moves.

### 2.56.0 -- 2026-10-19

- The Swift route note (MOOTX01_CLI_SPEC § 5.20) now names `EstateOpenPosture.provideKeyWithOrigin(for:)`,
  which replaces `provideKey(for:)` under R-81 step 2. Every apps/mootx01 Swift opener reads its posture with
  `resolveWithKeyOrigin(for:)`. The command surface is unchanged: no flag, argument, output line or
  exit code moves. The `db create` disposal rule change is recorded in MOOTX01_CLI_SPEC 2.56.0.
  Line anchors re-pointed: `ServeCommand.swift` (HTTP port, live-resident probe) and the Rust
  `commands/db.rs` mount, unmount, delete and set-password entries.

### 2.55.0 -- 2026-10-19

- § 2.4: `HOME` is also read by the launchctl guard (SPEC § 5.21). A substituted `HOME`
  makes the Swift CLI refuse launchctl. The launchctl test seam is a task-local, not an
  environment variable.

### 2.54.1 -- 2026-10-18

- § 2.5: the Rust guard is called as `persistence_kit::check_pre_encryption_orphan`, PersistenceKit's re-export; the mootx01 crate drops its direct estate-encryption dependency (K-6, R-34). Behaviour and refusal text are unchanged.
- DbCommand.swift line anchors re-pointed after db create's sequence moved into performCreate (R-102 point 1).
- DbCommand.swift line anchors re-pointed again after the create key probe (`keyExists`) added lines to `run` and `performCreate`.
- Swift `db create` disposes its Keychain key on a failed create only when a probe found no key stored under the estate path before `provideKey` ran. A refused Keychain probe reads as "no key", so the key is disposed. R-102 point 3 (an origin-returning `provideKey`) makes this exact.

### 2.54.0 -- 2026-10-18

- Interface note (R-93, MOOTX01_CLI_SPEC § 5.20): new § 2.5 names the pre-encryption orphan
  guard and its refusal in both ports, lists the eight guarded entry points, and gives the
  stderr form of each Rust refusal, including the orphaned-mount line. The Rust commands
  call the guard; no Swift command does
  (MOOTX01_CLI_SPEC § 10.1 D-18). ESTATEENCRYPTION_INTERFACE.md is unchanged.
- No command, flag, environment variable or exit code is added or changed.

### 2.53.0 -- 2026-10-18

- Interface note (R-79, MOOTX01_CLI_SPEC § 5.19): the Rust `install` and `db create` write one
  stderr line, chosen by outcome, when they restore the estate key from an existing key backup.
  `RecreatedFromBackup` writes `Restored the estate key from an existing key backup.`.
  `RestoredFromBackup` writes `db.key is unusable. The estate key was taken from the key backup,
  and db.key was left in place. Move or repair db.key.`. Each is followed by a newline. The text
  is defined in `commands/db.rs`. Stdout is unchanged. The Swift CLI commands keep the install
  key in the Keychain and have no file backup record and no restore outcome, so the R-79 notice
  has no Swift CLI trigger.
- No command, flag, environment variable or exit code is added or changed.

### 2.52.0 -- 2026-10-18

- Docs only (R-98): MOOTX01_CLI_SPEC § 5.18 states that the community daemon's `lan_start`
  listener (`CommunityLANCoordinator`) serves plain HTTP with a bearer token, behind its
  authority grant, on a trusted LAN only. No surface change.

### 2.51.0 -- 2026-10-18

- Flags (§ 2.3): a paragraph states that `upgrade` adds no flag for PostgreSQL estates and
  names the two steps it runs there, the R-35 audit-layout ladder and the R-10 estate-ID
  schema archive into `moot_archive`. No command, flag or exit code is added.
- The behaviour, the exact printed lines and the archive location (`moot_archive`, manifest
  `_moot_archive_manifest`) are MOOTX01_CLI_SPEC § 5.5 and its 2.51.0 changelog entry.

### 2.50.1 -- 2026-10-18

- Docs-only: re-pointed stale db.rs / DbCommand.swift / serve.rs / cli.rs line anchors after the merge of lane/mootx01; Rust serve notice no longer claims estate data is encrypted at rest (dropped the parenthetical).

### 2.50.0 -- 2026-10-18

- Command table (§ 2.2): new rows for `db mount` and `db unmount`. Swift is
  `DbMountCommand` and `DbUnmountCommand` in `mootx01/Commands/DbCommand.swift`, cited
  by symbol. The Rust `cli.rs` anchors of the `db` rows, `serve` and `status` moved
  with this change and were updated.
- Flags (§ 2.3): `serve` takes `--mount <name>`, repeatable, in both ports. `db mount`
  and `db unmount` take one `<name>`. The `db create --no-sensitive-tiers` and
  `db set-password` anchors moved to the current `cli.rs` lines. No flag is removed.
- Port 0 is a resident transport in both ports: `--http 0` and `MOOTX01_HTTP_PORT=0`
  start the resident, and the invalid-value range text reads 0-65535.
- Exit codes (§ 4.1): the mount commands exit 0, 1 or 64 only.
- Concordance (§ 10): rows for the mount set (`serve_mount_names` and
  `ServeMounts.names`), the mount commands, the mount open (`run_mounted` with
  `EstateMountSpec` and `EstatePidMarker`, and Swift `runResidentDaemon(mounts:)`), and
  the status section.
- § 11: `rust/tests/multi_estate_mount.rs` joins the Rust crate lane. § 12: examples for
  `db mount` and `serve --mount`.
- Behaviour, refusals and exact texts are MOOTX01_CLI_SPEC § 5.17. No command, flag or
  exit code is added beyond the mount commands and `serve --mount`.
- Line anchors in §§ 2.4, 10 and the mount rows re-derived against the current code
  (`serve.rs` and `ServeCommand.swift`). No behaviour changed.

### 2.49.0 -- 2026-10-17

The § 10 matrix-records seam row gains the Rust report. Rust
`matrix_records_upgrade_in` returns `Result<Vec<String>, String>`, the grant ids
the 1.16 -> 1.17 grant hop could not convert, and the new `grant_reissue_lines`
renders the lines `mootx01 upgrade` prints, the same text as Swift
`grantReissueLines`. The Rust anchors move to `commands/upgrade.rs:382-388` and
`:396-403`. No command, flag or exit code changes.

### 2.48.0 -- 2026-10-17

- The `db delete` and `db set-password` rows of § 2.1 cite the `fn` lines of the
  current `commands/db.rs`: `fn delete(` at 625 and `fn set_password(` at 688.
  The removal order (files, then the install key and its backup record, then the
  catalog record) is in MOOTX01_CLI_SPEC § 5.14 step 6. The install-key backup
  location is resolved only where a key is provided or removed: `db create` only
  for an encrypted estate, and `db delete` up front as before. No command, flag,
  or exit code changes.
- R-32: `db list` and `db open` print the encryption-pending notice on stdout, and
  `serve`, `drain` and `dream` print it on stderr (MOOTX01_CLI_SPEC § 5.9). The
  command table and the flags table are unchanged: no command, flag, environment
  variable or exit code is added. The `db open`, `db delete` and `db set-password`
  rows cite the lines of their current code.

### 2.47.0 -- 2026-10-17

Version bump with `MOOTX01_CLI_SPEC.md` 2.47.0 (the shared number). No command,
flag, exit code or concordance row changes: the `reindex` rows (§ 2 registry,
§ 10 concordance) describe the command's surface, which is unchanged. The
refusal of a historical estate is behaviour, recorded in SPEC § 5.5.

### 2.46.0 -- 2026-10-17

The matrix-records seam row (§ 10 concordance) gains the report. Swift
`UpgradeCommand.matrixRecordsUpgrade(configuration:identityKeyStore:now:)`
returns `[String]`, the grant ids the 1.16 -> 1.17 grant hop could not convert,
and is `@discardableResult`. The new `UpgradeCommand.grantReissueLines(_:)`
renders the report lines `mootx01 upgrade` prints. Rust
`matrix_records_upgrade_in` returns nothing and prints no report yet. The seam
anchors move to `UpgradeCommand.swift:588-609`. No command, flag or exit code
changes.

### 2.45.0 -- 2026-10-17

The § 10 concordance gains a row for the upgrade's matrix-records step seam:
Swift `UpgradeCommand.matrixRecordsUpgrade(configuration:identityKeyStore:now:)`
and Rust `matrix_records_upgrade_in`. Both are module-internal (Swift
`static`, Rust `pub(crate)`), run the GeniusLocusKit offline migration chain
to estate format 1.17 without the daemon quiesce, and exist so the grant
wire-form upgrade tests (R-42) can drive the step on fixture estates. No
command, flag or exit code changes.

### 2.44.0 -- 2026-10-17

- § 2.4: the `MOOTX01_RESIDENCY` row names both ports and their anchors. The
  variable configures the process-wide `ResidentMemoryLedger` ceiling once at
  serve start. The Swift serve no longer passes the budget to
  `EstateConfiguration`.
- § 2.4: new paragraph documenting `ServeResidency` in both ports (fields,
  parse, apply).
- § 1.1: the `MootEstateOpen` row names `ServeResidency`.
- § 10: concordance row for the residency posture.

### 2.43.0 -- 2026-10-16

The Rust port reads a tier password only from the controlling terminal, never
from stdin, and refuses before any prompt when there is none (ruling R-30).
The `db delete`, `db set-password` and `unlock` prose (§ 2.2) and the `unlock`
argument row say so. No command, flag or exit code changes.

Every `rust/src/cli.rs` anchor in the registry table is corrected to the
current arm. Each cited line was eight too high, except the `botlink` sub-arms,
which were ten too high. The `db.rs` anchors on the `db delete` and `db
set-password` rows follow. The anchors in § 2.1, the § 2.2 flag table and
§ 3.2 that cite `cli.rs` are corrected the same way. The `unlock` and `lock`
platform cells stay "macOS": that column is the Swift registry, and the legend
defines "macOS" there as absent from the non-macOS registry.

### 2.42.0 -- 2026-10-16

No surface change. Moves to 2.42.0 with MOOTX01_CLI_SPEC, which adds § 5.16 on
the empty estate file (R-38), so the pair carries one version (R-2).

### 2.41.0 -- 2026-10-14

The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
MOOTX01_CLI_INTERFACE move to 2.41.0 together. This document changes in § 2.2
and § 2.3: new rows for `db set-password` and the `db create
--no-sensitive-tiers` flag (Rust only), a note that `db delete` requires owner
authentication and that `--yes` skips only its confirmation, and every
`rust/src/cli.rs` anchor in § 2.1, § 2.2, § 2.3 and § 3.2 corrected to the
current source (the new `db` arms moved the parser by six to twenty-eight
lines). The paired SPEC adds § 5.14 (estate
deletion) and § 5.15 (tier passwords).

### 2.40.2 -- 2026-10-14

The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
MOOTX01_CLI_INTERFACE move to 2.40.2 together. This document changes in § 3.2:
the Rust `resolve_argv0_dispatch` takes `stdin_is_pipe` and applies the same
three routes as Swift on every OS, and a bare `mootx01` on a terminal prints
the root usage and exits 0. The paired SPEC closes the bare-invocation defect
and records the Rust installer's missing Claude Code marketplace registration
as D-17.

### 2.40.1 -- 2026-10-14

The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
MOOTX01_CLI_INTERFACE move to 2.40.1 together. This document changes in § 3
(Rust bare `mootx01` usage error now points to SPEC § 10.1 D-15) and § 5.4
(Rust-only `mootai --threads` now points to D-16). The paired SPEC records
D-15 and D-16 and states the single-writer and frozen-serve rules once for
both ports.

### 2.40.0 -- 2026-10-14

- First version, written from the code of both ports: products, binaries,
  features and trait; the full command registry with per-command flags,
  environment and exit codes, enumerated from both registries; implicit argv
  routing; version output; the daemon shell modes and exit codes; the contract
  host; the public surface of MootDaemonProvider, MootCommunityDaemon,
  MootDaemonFederation and MootProductDock; the Swift and Rust concordance and
  the test lanes.

## Earlier entries, moved from MOOTX01_CLI_SPEC.md on 2026-11-11

### 5.0.0 -- 2026-11-09

- serve-mount-skip-and-report re-landed (K-832). MAJOR under VERSIONING.md § 3.3 and S-216 R10: refusals 4 and 5 and the deeper-open exit are redefined as skips, and refusal 3 accepts `x/`. K-755 and K-756 close (S-215).
- Companion to MOOTX01_CLI_INTERFACE 5.0.0.

### 4.2.0 -- 2026-11-08

- § 5.3 and § 5.5: specify the pre-schema audit chronology repair, its refusal,
  the command instant and the read-only flat-layout candidate proof (S-276, S-274).

### 4.0.3 -- 2026-11-02

k788-upgrade-line-repin (K-788). PATCH (VERSIONING § 3.3): citation corrections only.
No requirement, behavior, public signature or schema changes.

- Re-pins remaining `UpgradeCommand.swift` citations and their siblings in §§ 5.3, 5.5,
  5.16, 5.19 and § 10.1 D-5 against current definitions, calls and diagnostic lines.
  Already-correct failure/cause, route, PostgreSQL and interface manifest-refresh
  anchors are retained; the closed K-685 route gap is not restored.
- Corrects the 4.0.0 anchor-update wording without revising historical route policy
  or test-evidence records. No new test evidence is claimed.
- Companion to MOOTX01_CLI_INTERFACE 4.0.3 and INSTALLER_INTERFACE 3.0.2.

### 4.0.2 -- 2026-11-02

upgrade-converge-pg-parity (K-685, S-128). PATCH (VERSIONING § 3.3): corrects a Swift
convergence-route membership gap. No command, flag, environment variable, exit code,
printed line or public signature changes.

- § 5.3, PostgreSQL step membership: the Swift convergence route, the convergence in the
  placed binary and its in-image fallback, now runs the R-35 audit-layout ladder and the
  R-10 estate-ID archive, as the estate-only route and the up-to-date path already did.
  Both ports run the two steps on every route, after `refresh-manifest` and before
  `preference-table-migration`, in the order ladder then archive. Rust is unchanged. The
  known-gap prose for K-685 is removed from § 5.3 and § 5.5; the 4.0.0 and 2.51.0 entries
  keep their original text.
- § 5.3, hold evidence: the statement that no test drives a failed sequence through a hold
  is corrected. Swift `UpgradeEstateStepResultTests.eachStepIsFailFast` already fails each
  step of each route and asserts one restart. Rust's convergence-route failures of the
  PostgreSQL ladder and the archive assert one restart in the two paired tests named in
  § 5.3. Rust's other failed-step tests stub the hold and do not pin the restart.
- Comment-integrity clarification: § 5.3 bounds full-command non-entry to these new
  tests, identifies fake-daemon start calls and the injected post-estate hook, and
  distinguishes daemon cleanup from estate rollback or earlier install work. The
  directly affected Swift failure/cause anchors are `:181-204` and `:175-178`.
- Evidence boundary, stated in § 5.3 and § 5.5: the new tests use the production route
  phases with injected steps and recorders. They prove the call order and the failure gates.
  They connect to no PostgreSQL service, run no migration and do not enter the full
  `mootx01 upgrade` command.
- § 5.5: the Swift `runAuditLayoutLadder` and `runEstateIDSchemaArchive` anchors are
  re-pinned to `UpgradeCommand.swift:860-879` and `:896-921`. The sentence that the two steps
  run before any step that opens the estate is removed: the schema, matrix-records, opt-out
  and refresh steps run before them on every route, so the sentence was not accurate.
- § 5.3 Swift route anchors re-pinned in the same passages: the route lists
  (`:230-251`), `runEstateSteps` (`:253-261`), `runEstatePhase` (`:280-294`), `quiesceEstate`
  (`:265-277`) and the install-hook anchor `runInstallEstatePhase` (`:298-318`). Other Swift
  `UpgradeCommand.swift` anchors below line 242 moved by one line with the inserted route
  entry; they are not re-pinned here.
- Companion to MOOTX01_CLI_INTERFACE 4.0.2 and INSTALLER_INTERFACE 3.0.1 (the preference
  table step's order sentence).

### 4.0.1 -- 2026-11-01

- Companion to MOOTX01_CLI_INTERFACE 4.0.1. PATCH (VERSIONING § 3.3): corrects only
  § 10.1 D-5's Swift `upgrade --version` and `MOOTX01_VERSION` source anchors against
  the reviewed implementation. No requirement, behavior, signature or schema changes;
  the feature's 4.0.0 MAJOR classification is unchanged. INSTALLER_INTERFACE remains 3.0.0.

### 4.0.0 -- 2026-10-29

upgrade-floor-mark-and-results (S-134). MAJOR (VERSIONING § 3.3, row 1: removes or
redefines an existing requirement). Up to 3.11.0 this SPEC said that the step is skipped
when the resident daemon will not stop (and INSTALLER_INTERFACE that the next upgrade
retries it). That requirement is redefined: a quiesce failure, like every estate conversion
step failure, fails the upgrade on that run.

- § 5.3, estate step results (S-134): every `upgrade` route checks every estate conversion
  step. A failure stops the sequence (no later step runs), fails the upgrade with one typed
  failure naming the step (Swift `UpgradeFailure.estateStep`, Rust `UpgradeFailure::EstateStep`)
  and exits 1. It skips the agents restart, Swift's daemon-bundle convergence and the
  encryption offer; it rolls nothing back; running services stay on the current image. No
  exit-code value is added, but a run that ended with a failed step and exited 0 under
  3.11.0 exits 1. The model-package step stays fatal on the estate-only route only.
- § 5.3, quiesce: a daemon that will not stop fails the upgrade on that run. A route hold's
  failure is `estate-quiesce` (no step ran); the Swift flat-layout adoption quiesces before
  the hold and fails as `flat-layout-adoption`; the Rust corpus-counts migration quiesces
  after the hold and fails as `corpus-counts-migration`. Swift's quiesce lines now match
  Rust's bytes (`✗ estate migration failed — … so no step ran`, `✗ <step> failed — … so
  the step did not run`), pinned by `ResidentDaemonQuiesceTests`. The hold's restart after a failed sequence has no test in either port; that
  evidence gap is stated.
- § 5.3, causes and rendering: Swift keeps `.thrown(any Error)` or `.refused(StepRefusal)`.
  Rust keeps the owner's value in `StepCause::Owner` with a rendered text that is the value's
  Display or Debug, with CLI context prefixes where a call site adds them; an opaque owner
  `String` is `OwnerText`, labelled with the crate and function that returned it
  (`AriaMcpKit estate_registry::EstateRegistry::new_sqlite_for_maintenance`, its
  `_with_report` form, `AriaMcpKit runtime::read_fact_config`,
  `AriaMcpKit runtime::fact_selector_package`,
  `FactExtractionKit selector_package::installed_template_library`,
  `GeniusLocusKit EstateCoordinator::rewind_derivation_acceptance` and
  `GeniusLocusKit manifest_preference_fold::run`); CLI refusals, a poisoned lock among them,
  are `Refused`. `OwnerCause::as_any` is test-only. Rust prints one stderr line,
  `upgrade estate step <step> failed: <cause>` plus the retry advice, except for an
  unsupported schema, whose refusal text carries its own advice; Swift's argument parser
  prints `Error: ` and the same frame, exit 1. Every refusal both ports have renders Rust's
  Display byte for byte in Swift (`StepRefusal.rendered`): the quiesce, the three schema
  refusals, the dense-pooling and model-package texts, the declaration-repair reason, and a
  launched child's `exit status: <code>` or `signal: <n> (<NAME>)` (Swift `ChildExit`). Only
  the Swift-only flat-layout refusals keep their case rendering.
- § 5.3, stdout lines: a schema-step refusal prints Rust's one line (`  ✗ schema upgrade
  <refusal>`, with the rerun advice for missing columns and a version mismatch) and, in
  Swift, no longer the generic `✗ schema upgrade failed` and `Completed changes remain
  applied` lines; a dense-pooling still-stale refusal prints only its own two lines in both
  ports. An owner error at the schema step still differs (Swift `  ✗ schema upgrade failed:
  <error>` and the retry line, Rust `  ✗ schema upgrade <error>`). Swift's estate-key lines
  read `  ✗ <step> failed — estate key unavailable: <error>` (they said `skipped`, though the
  step fails); Rust has no such line.
- § 5.3, re-executed convergence: a `--converge-only` child that ran and exited non-zero,
  or was ended by a signal, is a `child-convergence` failure and is not retried in the
  current image. This reverses 3.11.0, which documented one retry in the upgrading image;
  only a child that could not be launched falls back to in-image convergence, after one
  note both ports print: `Note: converging with the previous binary — the installed one could
  not run (<cause>).` A child that ran prints no note in either port.
- § 5.3 and § 5.5, PostgreSQL: the audit-layout ladder and estate-ID schema archive fail
  with the owner's error, kept typed, and both ports print the step's failure line
  (`  ✗ PostgreSQL audit layout ladder failed: <error>`,
  `  ✗ PostgreSQL estate-ID schema archive failed: <error>`) before the typed diagnostic.
  Route membership is stated per port: Rust runs them on the estate-only and convergence
  routes; Swift on the estate-only route and the up-to-date path, not on its convergence
  route. The Swift convergence membership is unchanged, pending K-685, a separate queued
  feature: a known gap, not intended parity, and not closed here.
- § 5.3, Swift flat-layout adoption: a refusal (two default estates, or no default record)
  prints its own "nothing was changed" line and no resume advice; only an owner error after
  moves may have begun prints the resume advice. `mootx01 install` ends a failed adoption
  with exit 1 and no `Error:` line.
- § 5.19, manifest refresh: the refresh is an estate step that fails or succeeds; Swift's
  wrapper throws and Rust's returns a `StepResult`. A declaration removal that throws fails
  the step with the owner's error, one still present or unconfirmable fails as a refusal
  (S-212, fail closed), and a failed manifest write fails the step. A refused key
  provision is not a step failure (S-193 item 3, S-138): it prints its line, writes no
  manifest and leaves the exit status unchanged. The route prefix and its outcome type are
  gone: every route runs the refresh through the one step dispatcher, pinned by the source
  test `everyRouteBeginsWithSchemaMatrixRetireRefresh`.
- The preference table migration's sibling-estate failures, the fact source re-grade's
  sourceless stored whole floors (AD-03, AD-04) and the per-step transcript lines other than
  the failure lines § 5.3 names are INSTALLER_INTERFACE 3.0.0; this SPEC states no rule of
  its own for them.
- Source anchors updated after the Rust owner-text labels
  and the Swift rendering and stdout changes moved them: §§ 5.3, 5.5
  (matrix-records, grant re-issue and PostgreSQL steps), 5.16, 5.19 and 5.20 (the `upgrade`
  orphan guard rows, `upgrade.rs:195` to `:239`, unmoved). The flat-layout refusal anchor in
  § 5.3 now names `FlatLayoutStep.swift`. Remaining inaccurate Swift anchors in these
  sections are corrected in 4.0.3. The final documentation pass of this version does
  not edit § 10; the § 10 upgrade text that has gone stale is left to the § 10 owner.
- Companion: MOOTX01_CLI_INTERFACE 4.0.0 (VERSIONING § 5, rule 6) and INSTALLER_INTERFACE
  3.0.0.

### 3.11.0 -- 2026-10-29

- § 5.16 and § 5.19 (MINOR, VERSIONING § 3.3): `upgrade`'s manifest refresh gains the plaintext
  declaration repair, in both ports. For a registered SQLite estate whose database file is absent
  (a zero-length file is excluded and keeps its declared posture), with no legacy `no-encrypt`
  marker, whose manifest declares plaintext with a format stamp below 1.19, the refresh first
  removes `estate.json` through the catalog's owner call, needing no key, then runs as for any
  absent file: it provides the key and writes an encrypted 1.19 manifest (the `created` date is
  the date of that write). A failed provision after a repair leaves no manifest, so the first open
  creates ciphertext or refuses and never creates plaintext. A failed removal fails closed: a line
  names the estate and its directory, no key is provided, nothing later in that run is written for
  that estate and the invocation exits non-zero (a normal upgrade retries once in its own image
  after a failed `--converge-only` child, § 5.16). A plaintext declaration stamped 1.19
  or later (`install --no-encrypt`) is untouched.
- § 5.19 seams: Swift `UpgradeCommand.refreshManifest(estate:now:provideKey:removeManifest:)`
  takes a required remover; `needsPlaintextDeclarationRepair(estate:fileState:)` is the
  predicate; `ManifestRefreshOutcome` gains `.declarationRepairFailed(String)`;
  `EstatePrefixOutcome` gains `.manifestRepairFailed`, which every prefix caller maps to failure;
  the private `refreshManifest(estate:provideKey:)` returns `Bool`. Rust `refresh_manifest_with`
  takes a required `remove_manifest` and returns `bool`; `plaintext_declaration_needs_repair` is
  the predicate; `refresh_manifest` returns `bool`, and both of its callers stop the estate's hold
  on false. The repair gates of both ports are named in § 5.19.
- Anchor re-pin: `UpgradeCommand.swift` `manifestPosture` `:2371-2379` to `:2373-2381`;
  `ManifestRefreshOutcome` `:2382-2391` to `:2405-2417`; `refreshManifest` `:2397-2425` to
  `:2428-2465`; the private wrapper `:2428-2442` to `:2473-2492`; `runConvergence` `:2658` to
  `:2708` and its prefix call `:2671` to `:2721`; `EstatePrefixOutcome` `:2932-2939` to
  `:2982-2992`; `runEstatePrefix` `:2950-2959` to `:3006-3015`; `codexPluginRunnerOverride`
  `:2994` to `:3050`; `codexPluginRunner()` `:2998-3000` to `:3054-3056`. `upgrade.rs` quiesce
  sites `:353`, `:430` to `:355`, `:434`; `run_matrix_records_upgrade` `:427-443` to `:431-447`;
  `matrix_records_upgrade_in` `:401-407` to `:405-411`; `grant_reissue_lines` `:415-422` to
  `:419-426`; `manifest_posture` `:2606-2617` to `:2654-2665`; `refresh_manifest_with`
  `:2903-2959` to `:3136-3215` (provision `:2929-2947` to `:3183-3202`); the encryption offer
  `:2970` to `:3226` and its `provide_install_key` call `:3022` to `:3278`; the
  `manifest_posture_tests` gates `:2637`, `:2643`, `:2659`, `:2673`, `:2696`, `:2741`, `:2765`,
  `:2791`, `:2833` to `:2851`, `:2857`, `:2873`, `:2887`, `:2910`, `:2955`, `:2979`, `:3005`,
  `:3047`. `encryption_pending_notice.rs` `upgrade_absent_*` `:244`, `:253`, `:259` to `:263`,
  `:272`, `:281`, and the install refusal gates `:799-855`, `:862-888` to `:1096-1152`,
  `:1159-1185`. `UpgradeRefreshManifestKeyOrderTests.swift` `:142`, `:164`, `:188`, `:213`,
  `:230`, `:243`, `:261`, `:272` to `:188`, `:210`, `:234`, `:259`, `:276`, `:289`, `:307`,
  `:318`; `UpgradeAbsentEstateTests.swift` `:103`, `:141`, `:155`, `:160`, `:174` to `:184`,
  `:207`, `:221`, `:274`, `:403`.
- Port parity of the repair's printed lines: Rust now prints Swift's failure line,
  `  ✗ stale plaintext declaration not repaired for estate '<name>' at <dir>: <error>`, and
  neither port prints a line of its own on a successful removal. Anchor re-pin, same version:
  `upgrade.rs` `refresh_manifest_with` `:3136-3215` to `:3136-3213` (repair `:3142-3158` to
  `:3142-3156`, provision `:3183-3202` to `:3181-3200`), the encryption offer `:3226` to `:3224`
  and its `provide_install_key` call `:3278` to `:3276`; `encryption_pending_notice.rs`
  `upgrade_v118_*` `:393`, `:458`, `:479`, `:497`, `:527` to `:400`, `:465`, `:486`, `:504`,
  `:534`, and the install refusal gates `:1096-1152`, `:1159-1185` to `:1109-1165`,
  `:1172-1198`.
- Anchor correction (the code had moved before this version): `runMatrixRecordsUpgrade`
  `UpgradeCommand.swift:646-675` to `:657-685`, `matrixRecordsUpgrade` `:690-712` to `:701-722`,
  its offline prepare `:702-703` to `:712-713`, `grantReissueLines` `:720-728` to `:730-738`, and
  the `MOOTX01_VERSION` read in § 10.1 D-5 `:335` to `:345`.
- § 5.16 and § 5.19: after the owner call reports a successful removal, both ports lstat this
  estate's own `estate.json` path, and only "no such file" counts as removed. A file or link left
  there fails the repair with `the plaintext declaration is still present after its removal`; an
  lstat that fails any other way fails it with
  `the plaintext declaration's removal could not be confirmed: <error>` (`<error>` in the form
  `Permission denied (os error 13)`). Either way the upgrade fails closed with the shared failure
  line; both ports print the same bytes. New gates: Swift
  `aRemovalThatLeavesTheDeclarationFailsClosed` (`UpgradeRefreshManifestKeyOrderTests.swift`),
  `convergeOnlyFailedDeclarationRemovalFailsClosed` and
  `alreadyUpToDateFailedDeclarationRemovalFailsClosed` (`UpgradeForwardingRouteTests.swift`);
  Rust `declaration_repair_that_leaves_the_declaration_in_place_writes_nothing_and_returns_false`,
  `declaration_repair_fails_closed_on_a_link_or_an_unconfirmed_removal`, the check
  `declaration_removed`, and `upgrade_converge_only_with_unremovable_manifest_fails_closed`
  (`encryption_pending_notice.rs`).
- Anchor re-pin, same version: `UpgradeCommand.swift` `ManifestRefreshOutcome` `:2405-2417` to
  `:2405-2418`; `refreshManifest` `:2428-2465` to `:2430-2487` (repair `:2437-2444` to
  `:2439-2466`); the private wrapper `:2473-2492` to `:2495-2514`; `runConvergence` `:2708` to
  `:2730` and its prefix call `:2721` to `:2743`; `EstatePrefixOutcome` `:2982-2992` to
  `:3004-3014`; `runEstatePrefix` `:3006-3015` to `:3028-3037`; `codexPluginRunnerOverride`
  `:3050` to `:3072`; `codexPluginRunner()` `:3054-3056` to `:3076-3078`. `upgrade.rs`
  `refresh_manifest` `:3112-3122` to `:3194-3204`; `refresh_manifest_with` `:3136-3213` to
  `:3220-3300` (repair `:3142-3156` to `:3226-3243`, provision `:3181-3200` to `:3268-3287`);
  the encryption offer `:3224` to `:3325` and its `provide_install_key` call `:3276` to `:3377`;
  the `manifest_posture_tests` gates `:2795`, `:2814`, `:2851`, `:2857`, `:2873`, `:2887`,
  `:2910`, `:2955`, `:2979`, `:3005`, `:3047` to `:2876`, `:2895`, `:2932`, `:2938`, `:2954`,
  `:2968`, `:2991`, `:3036`, `:3060`, `:3086`, `:3128`. `encryption_pending_notice.rs` install
  refusal gates `:1109-1165`, `:1172-1198` to `:1167-1223`, `:1230-1256`.
  `UpgradeRefreshManifestKeyOrderTests.swift` `:188`, `:210`, `:234`, `:259`, `:276`, `:289`,
  `:307`, `:318`, `:355`, `:380`, `:407`, `:443` to `:203`, `:225`, `:249`, `:274`, `:291`,
  `:304`, `:322`, `:333`, `:370`, `:395`, `:452`, `:488`. `UpgradeForwardingRouteTests.swift`
  `:221`, `:238`, `:273` to `:310`, `:327`, `:405`.
- Same version, comment fidelity (§ 5.16, § 5.19): a failed declaration repair no longer claims
  that `estate.json` is unchanged or as found. What holds: after a failed repair nothing later in
  that run of the estate steps is written for that estate (no manifest refresh, no key or backup
  write, no later estate step) and the invocation exits non-zero; a normal upgrade whose
  `--converge-only` child exits non-zero falls back to converging in its own image, which runs
  the steps, the repair included, once more, and exits non-zero only if that run fails too (the
  existing re-exec fallback, unchanged); a removal that ran but cannot be confirmed (a leftover link, an
  lstat error) may already have changed the file. The code comments of both ports say the same,
  and the Swift `--backfill-only` help now names a failed plaintext declaration repair, beside a
  refused schema version, as stopping the sequence. Anchor re-pin: `UpgradeCommand.swift`
  `ManifestRefreshOutcome` `:2405-2418` to `:2405-2422`; `refreshManifest` `:2430-2487` to
  `:2437-2494` (repair `:2439-2466` to `:2446-2473`, post-removal lstat `:2446-2465` to
  `:2453-2472`); the private wrapper `:2495-2514` to `:2503-2522`; `runConvergence` `:2730` to
  `:2738` and its prefix call `:2743` to `:2751`; `EstatePrefixOutcome` `:3004-3014` to
  `:3012-3023`; `runEstatePrefix` `:3028-3037` to `:3038-3047`; `codexPluginRunnerOverride`
  `:3072` to `:3082`; `codexPluginRunner()` `:3076-3078` to `:3086-3088`. `upgrade.rs`
  `refresh_manifest` `:3194-3204` to `:3196-3206`; `refresh_manifest_with` `:3220-3300` to
  `:3223-3303` (repair `:3226-3243` to `:3229-3246`, its post-removal check call `:3235` to
  `:3238`, provision `:3268-3287` to `:3271-3290`); `declaration_removed` `:3302-3314` to
  `:3305-3317`; the encryption offer `:3325` to `:3328` and its `provide_install_key` call
  `:3377` to `:3380`.
- Same version, § 5.19: two new Swift seam gates, the twins of Rust
  `declaration_repair_fails_closed_on_a_link_or_an_unconfirmed_removal`:
  `aDanglingLinkLeftAtTheManifestPathFailsClosed` and `anUnconfirmableRemovalFailsClosed`
  (`UpgradeRefreshManifestKeyOrderTests.swift`). Anchor re-pin in that file: `:203`, `:225`,
  `:249`, `:274`, `:291`, `:304`, `:322`, `:333`, `:370`, `:395`, `:425`, `:452`, `:488` to
  `:229`, `:251`, `:275`, `:300`, `:317`, `:330`, `:348`, `:359`, `:396`, `:421`, `:451`,
  `:544`, `:580`; the new gates are at `:478` and `:510`.
- Same version, review correction (§ 5.16, § 5.19): the failed-repair guarantee is scoped to the
  run of the estate steps that failed and to the invocation that ran it. A normal upgrade
  converges in the installed binary (`--converge-only`); when that child exits non-zero the
  existing re-exec fallback converges in the upgrading image, which runs the estate steps and the
  repair once more, and the upgrade exits non-zero only if that run fails too. The fallback is
  unchanged; only its description is added (Swift `UpgradeCommand.swift:541-550`, Rust
  `converge_after_install`, `upgrade.rs:288-296`). The code comments of both ports say the same,
  and the two earlier 3.11.0 entries above that said "the upgrade exits non-zero" are corrected
  in place to the same scope. Anchor re-pin: `UpgradeCommand.swift` private wrapper `:2503-2522` to `:2505-2524`,
  `runConvergence` `:2738` to `:2740` and its prefix call `:2751` to `:2753`,
  `EstatePrefixOutcome` `:3012-3023` to `:3014-3025`, `runEstatePrefix` `:3038-3047` to
  `:3040-3049`, `codexPluginRunnerOverride` `:3082` to `:3084`, `codexPluginRunner()`
  `:3086-3088` to `:3088-3090`; `upgrade.rs` `refresh_manifest` `:3196-3206` to `:3198-3208`,
  `refresh_manifest_with` `:3223-3303` to `:3225-3305` (repair `:3229-3246` to `:3231-3248`,
  its post-removal check call `:3238` to `:3240`, provision `:3271-3290` to `:3273-3292`),
  `declaration_removed` `:3305-3317` to `:3307-3319`, the encryption offer `:3328` to `:3330`
  and its `provide_install_key` call `:3380` to `:3382`. § 10.1 D-10's Swift residency anchor
  `ServeCommand.swift:304-310` to `:309-315` (parse and apply; the INTERFACE already cited it).
- Anchor re-pin record: the `UpgradeCommand.swift`, `upgrade.rs` and upgrade test-file anchors in
  §§ 5.3, 5.5, 5.16, 5.19 and 10.1 (D-5) were re-pinned to the current code. This version is booked
  above 3.10.0, which had already shipped; the 3.10.0 entry and the header are as 3.10.0 shipped them.
- Companion: MOOTX01_CLI_INTERFACE carries the same version (VERSIONING § 5, rule 6).

### 3.10.0 -- 2026-10-28

- Same version, later in the day: the mount stamp check, the residual and the qualifiers
  (amk-mount-stamp-check-swift; MINOR).
  § 5.17 and § 5.3 (refusal 6): a Swift serve checks the format stamp of every existing mount before the served
  estate or any mount opens for write (`ServeMounts.requireCurrentFormats`), after the `--http auto`
  port hunt and the residency ceiling, so a stale mount refuses the whole serve and leaves the
  served estate untouched. Before this, the stale mount was refused after the served estate and the
  earlier mounts had opened for write. A mount is classified at each use, before each of its own
  raw opens. The served estate is classified once and carried to its raw open and `openAndWire`;
  for `serve --http --mount` that window also spans the mount pre-check. The refusal line
  of the stale mount now wins over the served estate's own stale-stamp or single-writer refusal (§ 10.1 D-19).
  § 5.4: the new-estate classification and the open are two steps, so a concurrent first-run writer
  between them can slip an existing estate into the unchecked branch. This is a documented
  residual (for an HTTP serve with `--mount`, the served estate's window spans the mount
  pre-check; a stdio or frozen serve has no mounts); closing it needs a PersistenceKit or
  GeniusLocusKit API (request open). § 5.5: "absent or zero-length" is the product classifier's
  `.absent` and `.empty`, with the classifier's results for a directory, a dangling link and a
  zero-length file beside a non-empty `-wal`. § 4 I-2 and I-3, § 5.3: a frozen serve is not free of
  every side effect: the catalog open creates a missing catalog, and a frozen stdio serve of a
  current estate creates `queue.sqlite` (`mountDreamingQueue`), a separate open defect not fixed here.
  § 10.1: new D-19, the Rust and Swift differences in mount stamp order, refusal precedence
  (Rust's earlier `serve.rs` refusals: port in use for an explicit port the resident holds, the
  `daemon.port` single-writer line for another or hunted port; otherwise the served estate's open
  before any mount), the Rust same-directory refusal, and (report only) the `daemon.port` and
  `estate.pid` markers a Rust served or mount open refusal can leave, because the runtime exits the
  process before the caller's cleanup. `ServeCommand.swift` anchors re-pinned in §§ 4, 5.3, 5.4, 5.5,
  5.9, 5.14, 5.17 and § 10.1 (D-7, D-9, D-10, D-19); the `ServeMounts.swift` anchors in § 5.17
  re-pinned to the new-estate test `:425` and the format check `:428-435`. The three AriaMcpKit
  `estate_registry.rs` anchors in § 5.4 had moved with that kit's later commits and are re-pinned to
  `:678-679`, `:1310-1311` and `:1257-1272`; in § 5.5 `new_sqlite_for_maintenance_with_report` is
  re-pinned to `:459-464` and `run_offline_migration_chain` to `:1644` (in
  `wire_sqlite_semantic_recall`). Anchors quoted in earlier changelog entries remain historical.
- § 5.3, § 5.4, § 5.5, § 5.9, § 5.14, § 5.17 and § 10.1 (MINOR, VERSIONING § 3.3; R-287 item 3):
  the Swift `serve` and each Swift `--mount` check the format stamp of an existing SQLite estate
  before any DDL, ledger, stamp, manifest, conversion, normalization, key-mint, `estate.pid` or other
  estate write. An existing estate is check-only at the Swift serve on every posture:
  `requireCurrentEstateFormat` runs right after the raw SQLite open, before the PID marker,
  `Estate.create`, `kit.open`, any prepare, conversion or manifest write. That guarantee starts after
  catalog selection: the catalog open before it (`EstateCatalog.open`) creates a missing catalog and
  runs legacy flat-layout adoption under `GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG`, which can create
  directories, relocate keys and move a legacy flat estate's database, manifest and `estate.pid`; that
  adoption is GeniusLocusKit-owned and open (R-287 item 1). The raw connection setup that precedes the
  check (the PersistenceKit open: parent directories, file creation attributes, the WAL pragma) is
  outside that guarantee (GENIUSLOCUSKIT_SPEC § B-17). A missing or older stamp is
  refused with `mootx01 serve fatal: cannot open SQLite estate at "<path>": matrix storage upgrade
  required; run mootx01 upgrade with the estate stopped`, exit 1. A newer stamp is refused with
  `... : estate format <found> is newer than this GLK <current> runtime`. A mount wraps the same text
  in `mootx01 serve fatal: mounted estate '<name>' cannot be opened: <text>; run \`mootx01 db unmount <name>\`.`
- Before this change, the Swift serve called `GLKMigrationCatalog.prepare` and refreshed the manifest
  of every existing estate it opened, so it could stamp an unstamped estate and rewrite its manifest.
  The Swift serve now refuses such an estate. `mootx01 upgrade` is the only migration vehicle, so an
  operator whose estate is not stamped current runs `mootx01 upgrade` before serve opens it. This
  entry is Swift only: the Rust serve and mounts still run their open-time prepare, and R-287 item 3
  sequences their removal separately.
- In Swift, a new estate (absent or zero-length file), served or mounted, keeps the create, the default encoder,
  `GLKMigrationCatalog.prepare` and the manifest write. The new-estate test reads the file state before
  the storage opens, so a new mount is a first run as well; before, a mount's test ran after the open,
  which had created the file. No `estate.json` is rewritten for an existing estate at serve.
- In Swift, the frozen posture's late generic check is gone. A frozen serve of an absent or zero-length
  file is refused before the storage opens, with `frozen serve requires an existing estate`, and an existing estate
  whose stamp is not current gets the same typed refusal as a live serve.
- In Swift, the resident's live-resident refusal and stale-PID clearing run after the posture, the
  storage open and the format check (§ 5.3).
- Anchor re-pin, same version, on 2026-10-28: `ServeCommand.swift` marker write `:281-283` to `:403-405`;
  forward block `:226-240` to `:225-245`; `liveResident` `:901-904` to `:1005-1008`; `residentReachable`
  `:910-917` to `:1014-1022`; stale-marker check `:262-271` to `:384-393`; HTTP frozen refusal `:196-200`
  to `:195-199`; frozen forward refusal `:233-235` to `:232-234`; frozen-estate refusal `:295-297` to
  `:262-265`; format-check refusal `:793-796` to `:830-845` (`requireCurrentEstateFormat`), with its call
  at `:359-367`; serve's prepare `:798-799` to the first-run block `:899-912`; encryption-pending notice
  `:690-691` to `:713`; invalid-port fallbacks `:977-980` to `:1081-1084` and `:984-987` to `:1088-1091`;
  the mount port refusal `:180-184` to `:179-183`; `invalidEnvironmentPortRefusal` `:950-954` to
  `:1054-1058`; the residency parse `:319-331` to `:292-298`. Unchanged: `:8-12`, `:44`, `:79-82`, `:87`,
  `:92-95`. New `ServeMounts.swift` anchors in § 5.17: the new-estate test `:369` and the format check
  `:372-379`.
  Anchors quoted in earlier changelog entries remain historical.
- Rust anchor re-pin in § 5.4, same version: the frozen-estate refusal `estate_registry.rs:618-619` to
  `:666-667` and `:1058-1059` to `:1185-1186`; `:1374-1376` (`require_current`) to
  `require_current_estate_format` `:1132-1147`. No Rust behaviour statement changes.
- Companion: MOOTX01_CLI_INTERFACE carries the same version (VERSIONING § 5, rule 6).

### 3.9.4 -- 2026-10-28

- § 5.19 (PATCH, VERSIONING § 3.3): the re-exec fallback gate no longer reaches the production
  Codex runner. `updatePluginManifestIfNeeded` takes its runner from `codexPluginRunner()`
  (`UpgradeCommand.swift:2998-3000`), which returns the bound `codexPluginRunnerOverride`
  (`:2994`, nil in production) or `ProcessCodexPluginCLIRunner()`. It is the fourth
  module-internal test seam, beside `homeDirectoryOverride`, `releaseDownloaderOverride` and
  `installStepsFactory`. `reExecFallbackForwardsKeyCustody` binds a recording stub through it,
  so no `codex` process starts, and asserts the stub recorded exactly one `plugin list --json`
  call on the scratch home. The three gate anchors in `UpgradeForwardingRouteTests.swift` move to
  `:221`, `:238` and `:273`. That the default is nil in production is a source-read-only fact
  (as for `keyProvider`).
- Parity: a Swift-only module-internal test seam; production behaviour is unchanged. The Rust
  port already takes the runner as a parameter (`apply_codex_plugin(cli)`), and its
  `codex_cli_home_matches` (`rust/src/core/depth.rs:211-214`) refuses a non-`$HOME` home, so no
  Rust test starts `codex`. `convergePluginPackages` and `InstallCommand` keep the production
  runner; no test reaches them.
- Companion: MOOTX01_CLI_INTERFACE carries the same version (VERSIONING § 5, rule 6).

### 3.9.3 -- 2026-10-28

- § 5.19 (PATCH, VERSIONING § 3.3): the estate prefix that carries the registered-estate key
  custody to the manifest refresh is named and described. `runEstatePrefix(estate:home:provideKey:)`
  (`UpgradeCommand.swift:2950-2959`, outcome `EstatePrefixOutcome`, `:2932-2939`) runs the schema
  step, the matrix records upgrade, the legacy opt-out fold and the manifest refresh, in that
  order. Its three callers are the `--backfill-only` hold (`:281`), the already-up-to-date hold
  (`:424`) and `runConvergence` (`:2671`). `runConvergence` (`:2658`) is entered from
  `--converge-only` (`:246`) and from the re-exec fallback (`:548`). A code change
  introduced the prefix; no behaviour is changed by this entry. The prefix stops when the schema
  step `runSchemaUpgrade` returns false (a refused schema version, an unavailable estate key, a
  failed migration or repair, a caught error or a failed quiesce) or when the matrix records
  upgrade fails; the entry makes no promise that a stopped prefix wrote nothing.
- § 5.19 (PATCH, VERSIONING § 3.3, same version): the residue that said the behavioural gates
  pin less than the whole entry is retired. It named the source `contains` pins at
  `UpgradeCommandSourceTests.swift:126` and `:185` (since deleted), said the
  `runConvergence` refresh had a source check only, and said three forwarding sites (`:247`,
  `:427`, `:550`) had no gate. Each route now has a behavioural gate, named in § 5.19:
  `convergeOnlyForwardsKeyCustody`, `alreadyUpToDateForwardsKeyCustody` and
  `reExecFallbackForwardsKeyCustody` in `UpgradeForwardingRouteTests.swift`, and
  `parameterlessRunForwardsKeyCustodyToTheExecutionBody` for `--backfill-only`. The source test
  `estatePrefixRunsSchemaMatrixRetireRefreshInOrder` pins the prefix's order and its three call
  sites. The macOS default's identity stays a source-read-only fact.
- Changelog (same version): the 3.9.2 correction bullet that described the forwarding sites as
  ungated is removed from the 3.9.2 entry, because the sites are now gated and the
  bullet no longer describes the code. The rest of the 3.9.2 entry is unchanged.
- Anchor re-pin, same version, on 2026-10-28: `keyProvider` `:171-185` to `:171-188`; `run()`
  `:187-190` to `:190-193`; `run(provideKey:)` `:197` to `:200`; the `--converge-only` call into
  `runConvergence` `:247` to `:246`; the up-to-date prefix call `:427` to `:424`; the re-exec
  fallback call `:550` to `:548`; the `runConvergence` prefix call `:2672` to `:2671`.
  Unchanged: `UpgradeCommand.swift:281`, `manifestPosture` `:2371-2379`, `ManifestRefreshOutcome`
  `:2382-2391`, `refreshManifest` `:2397-2425`, the private wrapper `:2428-2442`, and the Swift
  gate lines in `UpgradeAbsentEstateTests.swift` and `UpgradeRefreshManifestKeyOrderTests.swift`.
- Companion: MOOTX01_CLI_INTERFACE carries the same version (VERSIONING § 5, rule 6).

### 3.9.2 -- 2026-10-27

- § 5.19 (PATCH, VERSIONING § 3.3): the Swift `upgrade` entry's key custody is now a
  task-local seam, `UpgradeCommand.keyProvider`, and the parameterless `run()` passes it to
  `run(provideKey:)`. The behaviour is unchanged: the default is
  `EstateOpenPosture.provideKeyWithOrigin(for:)` on macOS and nil elsewhere. The Swift gate
  that the production entry forwards custody is behavioural:
  `parameterlessRunForwardsKeyCustodyToTheExecutionBody` calls the parameterless `run()` with
  the seam bound to a counting stub, and `macOSProductionKeyProviderDefaultIsNotNil` asserts
  the production default is non-nil without calling it. The source-text gates on `run()` are
  removed from `UpgradeRefreshManifestKeyOrderTests.swift` and `UpgradeCommandSourceTests.swift`.
  The Rust gate `upgrade_absent_transient_provides_no_key` is named in the gate list.
- Anchor re-pin, same version: `UpgradeCommand.swift` cites in § 5.16 and § 5.19 move to the
  current lines (`manifestPosture` `:2371-2379`, `refreshManifest` `:2397-2425`, outcome
  `:2382-2391`, the private wrapper `:2428-2442`, `run(provideKey:)` `:197`), and the
  `UpgradeAbsentEstateTests.swift` cites to `:103`, `:160`, `:174`. The companion
  MOOTX01_CLI_INTERFACE carries the same version (VERSIONING § 5, rule 6).
- Anchor re-pin, same version, on 2026-10-27: the Rust `upgrade.rs` anchors in §§ 5.16 and 5.19 were re-pinned by +34 lines after a change inserted a test at `upgrade.rs:2857-2890`; `refresh_manifest_with` is now `:2903-2959` (provision `:2929-2947`), the encryption offer's `offer_estate_encryption_if_needed` is `:2970` and its `provide_install_key` call is `:3022`.
### 3.9.1 -- 2026-10-26

- § 5.16 (PATCH, VERSIONING § 3.3): the `upgrade` manifest refresh's posture for an
  absent SQLite estate file is corrected. An absent file opens as a new estate, like an
  empty one, so the manifest keeps its declared posture: plaintext only when it already
  declares plaintext, encrypted otherwise. The text previously recorded plaintext for an
  absent file. A plaintext file records plaintext and a ciphertext file records encrypted.
  Existing plaintext files are not converted by this step. The heading now reads
  "Empty or absent estate file".
- § 5.16: the key provision and the absent-as-empty posture apply to the SQLite backend
  only. A PostgreSQL or other non-file registered estate has its local `estate.sqlite` file
  classified the same way, except that an absent file records plaintext. For it the step
  neither calls the key provider, resolves a key backup, provides a key, nor opens a
  connection.
- § 5.19: the key-before-encrypted-manifest rule for `upgrade` covers an empty or absent
  registered SQLite estate. It previously named an empty estate only. The `run()` to
  `run(provideKey:)` wiring is stated, and the private Swift wrapper is described as taking
  the provider as a parameter. The non-file gates are Swift
  `nonFileManifestPostureSkipsKeyProvider` and Rust `upgrade_absent_non_sqlite_never_resolves_a_key`.
  The inverted-posture gates for an absent file are Swift `upgradeAbsentKeepsDeclaredPosture` and
  Rust `upgrade_absent_posture_defaults_to_encrypted_unless_declared_plaintext`. The Rust gate
  `upgrade_absent_failed_provision_preserves_existing_encrypted_manifest_bytes` (`upgrade.rs:2673`)
  holds an existing encrypted manifest's bytes unchanged when an absent-file provision is refused.
- § 5.19: the Swift gate `nonFileManifestPostureSkipsKeyProvider` (`:272`) runs over the four
  file states, each with and without a plaintext declaration, as the Rust gate does.
- § 4: invariant I-11 added. It states the plaintext-posture rule in three parts: a new
  SQLite at-rest posture, an existing SQLite file's posture, and a non-file backend, which
  is outside the invariant. It also states the directory-selector rule. It does not state
  that any selector change has landed.
- Anchor re-pin, same version, on 2026-10-26: `UpgradeCommand.manifestPosture`
  `UpgradeCommand.swift:2338-2346` -> `:2361-2369`; `manifest_posture` `upgrade.rs:2662`
  -> `:2606-2617`; `UpgradeCommand.refreshManifest(estate:now:provideKey:)` `:2364-2387`
  -> `:2387-2415`; `refresh_manifest_with` `upgrade.rs:2824-2880` -> `:2869-2925`, its
  provision `upgrade.rs:2842-2868` -> `:2895-2913`; the Rust encryption-offer provision
  `upgrade.rs:2932-2944` -> `:2988`, and `offer_estate_encryption_if_needed` `:2891` -> `:2936`;
  the install gates in `encryption_pending_notice.rs` `:716-772` -> `:799-855` and `:779-805`
  -> `:862-888`; the non-file Swift gate `upgradeAbsentNonFileKeepsPlaintext` `:270` ->
  `nonFileManifestPostureSkipsKeyProvider` `:272`; the Rust manifest-posture twins `:2696`,
  `:2720`, `:2746`, `:2788` -> `:2741`, `:2765`, `:2791`, `:2833`.
- Anchor re-pin, same version, on 2026-10-26, in § 5.5 and § 10.1 (D-5):
  `runMatrixRecordsUpgrade` `UpgradeCommand.swift:633-661` -> `:646-675`; its
  `matrixRecordsUpgrade` `:677-698` -> `:690-712` and offline prepare `:688-689` -> `:702-703`;
  `grantReissueLines` `:706-714` -> `:720-728`; D-5's `upgrade --version` option
  `UpgradeCommand.swift:87-90` -> `:85-88` and its `MOOTX01_VERSION` read `:336` -> `:335`.
- Companion to MOOTX01_CLI_INTERFACE 3.9.1. The pair shares one version (VERSIONING § 5,
  rule 6).

### 3.9.0 -- 2026-10-25

- sqlite-open-routing-mootx01 (R-261 step 2): documented behaviour added. MINOR
  (VERSIONING § 3.3). No flag, command or exit code changes.
- § 5.20: the reuse path's open is routed through `persistence_kit::sqlite_open_v2`
  (`install.rs:970`), the R-261 recorded-initialisation gate, in
  `repair_reused_audit_dialect` (`install.rs:966`). When SQLite's recorded first
  initialisation failed, the refusal text (the PersistenceKit `StorageError::SqliteInitializeFailed`
  Display, `packages/kits/PersistenceKit/rust/src/error.rs:166-170`) returns unchanged and
  the reuse aborts with `  ✗ Could not adopt the existing estate: <refusal text>`
  (`install.rs:1120`), before the active-estate pointer or manager history changes. An
  ordinary open failure keeps `cannot inspect reused estate <path>: <error>`. The row's
  `handle_existing_database` and `repair_reused_audit_dialect` anchors are re-pinned to
  `install.rs:1070` and `install.rs:966`.
- § 10.2: a keyed open of `CommunitySourceEstateAccess` (`openExclusive()` and
  `verifyReadOnlyOpen(destination:)`) opens through `SQLiteOpen.sqliteOpenV2` and throws
  `StorageError.sqliteInitializeFailed(rc:)` unchanged when the recorded initialisation
  failed, before any key or write. `SQLiteOpen.sqliteOpenV2` maps the EstateEncryption
  refusal to that StorageError; any other error thrown by the entry point arrives as
  `StorageError.backendError(underlying:)`. A non-OK return code from the open is handled
  locally as `CommunityDaemonError`. The non-refusal open failure in `openExclusive()`
  keeps its `sqlite3_open_v2 failed` fallback text (`CommunitySourceEstateAccess.swift:124`).
- Production changes: Swift `CommunitySourceEstateAccess.openExclusive()` and
  `verifyReadOnlyOpen(destination:)` (`apps/mootx01/Sources/MootCommunityDaemon/CommunitySourceEstateAccess.swift`);
  Rust `repair_reused_audit_dialect` and `format_reuse_open_error`
  (`apps/mootx01/rust/src/commands/install.rs:951-972`).
- Tests: Swift `openExclusiveRefusalPropagatesUnchanged` (T1) and
  `verifyReadOnlyOpenRefusalPropagatesUnchanged` (T2), which assert
  `StorageError.sqliteInitializeFailed(rc: 21)` (`apps/mootx01/Tests/MootCommunityDaemonTests/CommunitySourceEstateAccessOpenRoutingTests.swift`).
  Rust has mapping tests only: `reuse_open_initialization_refusal_preserves_display_text`
  and `reuse_open_backend_error_includes_estate_path` (`install.rs:1269`, `install.rs:1279`).
  No end-to-end Rust refusal test exists: the initialisation override seam is
  `#[cfg(test)] pub(crate)` inside estate-encryption, unreachable from this zone.
- Anchor re-pin, same version: the Rust cites in § 5.16 were stale against HEAD. The key-provision
  guidance moved from `install.rs:1189-1195` to `install.rs:1173-1174` (the `recovery_guidance`
  arms); the manifest-failure text moved from `install.rs:1174-1195` to `install.rs:1160-1163`
  (the `StalePlaintextDeclarationError` Display arms).
- Swift anchor re-pin, same version: in § 5.16, `InstallCommand.swift:953-977` ->
  `:942-966` (key-before-manifest helper), `:981-987` -> `:970-976` (plain `Error`
  enum), `:991-992` -> `:980-981` (provision guidance), and `:981-999` -> `:982-985`
  (manifest-failure clauses). The Rust helper cite is narrowed from `install.rs:1207-1254`
  to `install.rs:1209-1236`. § 10.2 and the Swift throws comments distinguish errors
  thrown by the entry point from non-OK open return codes handled as `CommunityDaemonError`.
- Companion to MOOTX01_CLI_INTERFACE 3.9.0. The pair shares one version (VERSIONING § 5,
  rule 6).

### 3.8.1 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.8.1, from db-delete-refusal-exit-3 (Kong
  K-567 and K-578): PATCH (VERSIONING § 3.3). Swift `db create`, `db register`,
  `db unregister` and `db open` operational refusals now throw `DbRefusal`, and a
  fail-closed creation error throws `DbFailure`, where they threw `ValidationError`.
  ArgumentParser prints the unchanged text after `Error: ` with no usage text and
  exits 1. They were exit 64 with the usage text. § 5.2 already stated that contract;
  Swift did not conform. Rust already printed these lines bare and exited 1.
- K-578: Swift `db delete` off macOS now runs the unknown-name, `default`, active and
  mounted checks of § 5.14 before its owner-authentication refusal, as Rust does. It
  refused before those checks. Both ports run the same checks in the same order, as
  § 5.14 already stated. The off-macOS refusal keeps its text and exit 1. The catalog
  is read, and created on first use as Rust does; no estate file or key is touched.
- Rename, current-state text only: `DbDeleteRefusal` and `DbDeleteFailure` are now
  `DbRefusal` and `DbFailure`, the general refusal and failure types of every `db`
  subcommand. No text, command, flag or signature changes.
- Cite re-pinned: § 5.19 refusal gates (R-237), `provide_refuses_unreadable_key_file`
  to `db.rs:2531-2570`, where the Rust test now is.
- Limit: the off-macOS branch is compiled out on macOS, so no test executes it there.
  It is pinned by the source test `DbDeleteOffMacOSRefusalSourceTests`, which reads the
  source text and does not run the branch. The exit-code tests are `DbRefusalExitCodeTests`
  on macOS, and the Rust twins `*_exits_one` run through the dispatcher.
- Exit codes change for the Swift `db create`, `db register`, `db unregister` and
  `db open` refusals above (64 to 1); off-macOS `db delete` changes its check order
  (K-578, above). No command, flag, text or public signature changes. The pair shares
  one version (VERSIONING § 5, rule 6).

### 3.8.0 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.8.0, from serve-frozen-in-memory: ruling S-61.
  MINOR (VERSIONING § 3.3): a new user-visible refusal. `serve --in-memory` with the
  frozen posture (`--frozen` or `MOOTX01_FROZEN=1`) is refused with exit 1, empty
  stdout and nothing written, before any catalog open. The refusal comes after the
  frozen `--mount` refusal and before the frozen and HTTP refusal, and it holds when
  `--db` names no estate. The stderr line is in § 5.4. Swift previously reached the
  same case only through its late `frozen serve requires an existing estate` throw;
  that throw now covers only the on-disk missing-file case.
- § 5.17: the frozen mount refusal precedes the frozen `--in-memory` refusal, so
  `serve --frozen --in-memory --mount x` prints the mount line.
- Production change: Swift `ServeCommand.run` (`Sources/mootx01/Commands/ServeCommand.swift:92-95`,
  constant `frozenInMemoryRefusal` at `:44`) and Rust `serve::run`
  (`rust/src/commands/serve.rs:288-290`, constant `REFUSE_IN_MEMORY_FROZEN` at `:704`).
- Tests: Swift `frozenInMemoryIsRefusedBeforeAnythingOpens`
  (`Tests/Mootx01CLITests/MultiEstateMountTests.swift:623`); Rust
  `frozen_in_memory_is_refused_before_anything_opens` (`rust/tests/multi_estate_mount.rs:799`).
- Cites re-pinned to the lines they name: § 5.3 (the marker write, the forward path,
  the liveness helpers, the single-writer guard), § 5.4 (every frozen cite), § 5.5
  (migration prepare), § 5.9 (encryption-pending notices and memory lock), § 5.14
  (live-resident helpers), § 5.17 (the refusal list), § 5.20 (orphan guard and refusal
  paths), and § 10.1 D-7, D-8, D-9 and D-10. The historical changelog entries keep
  the anchors they recorded.
- Companion to MOOTX01_CLI_INTERFACE 3.8.0, which re-pins cites in § 2.2, § 2.4
  and § 10. The pair shares one version (VERSIONING § 5, rule 6).

### 3.7.2 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.7.2, from db-delete-refusal-exit-2: PATCH
  (VERSIONING § 3.3). Swift `db delete` off macOS (§ 5.14, "other platforms") now
  throws `DbDeleteRefusal` instead of `ValidationError`, so ArgumentParser prints
  the unchanged text after `Error: ` with no usage text and exits 1. It was exit 64
  with the usage text. § 5.14 now states the exit and the form of the refusal.
- Limit: the off-macOS branch is compiled out on macOS, so no test executes it on
  the macOS host. It is pinned by the source test `DbDeleteOffMacOSRefusalSourceTests`,
  which reads the source text and does not run the branch.
- The Rust port has no equivalent path. Its `db delete` has no platform gate, and
  its refusals already exit 1. No refusal-order parity with Rust is claimed for the
  off-macOS branch, which refuses before the unknown, default, active and mounted
  checks.
- No signature, flag or text is added or removed; the only exit-code change is
  that refusal's, 64 to 1, off macOS. The pair shares one version (VERSIONING § 5,
  rule 6).

### 3.7.1 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.7.1, from db-delete-refusal-exit: R-242 parity.
  PATCH (VERSIONING § 3.3): the Swift `db delete` refusals for an unknown name, for
  `default` and for the active estate move from `ValidationError` to `DbDeleteRefusal`,
  so ArgumentParser prints the line after `Error: ` with no usage text and exits 1,
  as Rust already does (`db.rs:974-982`; `DbCommand.swift:544-552`). The three texts
  are unchanged. The contract in § 5.14 already required this; the Swift port is
  aligned to it. No signature, flag, exit code or output is added or removed.
- § 5.14 now states that steps 1 to 3 print their line bare, as step 4 already did,
  and gives the three texts. The active-estate cite in step 4 is re-pinned to step 3
  (it had named the mounted check's lines, `db.rs:983-985`; `DbCommand.swift:553-555`).
- Tests: Swift `DbDeleteAuthenticationTests` gains `unknownEstateRefusedBeforeAuthentication`.
  `defaultRefusedBeforeAuthentication`, `activeRefusedBeforeAuthentication` and
  `activeEstateKeepsActiveRefusalText` are tightened to assert exit 1 and the exact `Error: `
  line with no usage text. Rust
  `commands::db::tests` gains the twins `unknown_estate_refused_before_authentication`,
  `default_refused_before_authentication` and `active_refused_before_authentication`.
- Companion to MOOTX01_CLI_INTERFACE 3.7.1, which carries the matching estate-deletion
  row. The pair shares one version (VERSIONING § 5, rule 6).

### 3.7.0 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.7.0, from onnx-runtime-load: R-140 G-1(a).
  MINOR (VERSIONING § 3.3): a new behavioural requirement, and no signature, flag,
  exit code or output is removed.
- § 5.1 adds the requirement that Rust `commands::dispatch` (`rust/src/commands/mod.rs:62-121`)
  calls `configure_onnx_runtime_from_settings` with the configuration directory before
  it routes, and records `recall_compression.ort_library` as the process ONNX Runtime
  path. Commands that open an estate without the serve host, and the span-encode
  backfill's direct encoder build, now load from that path. With `ORT_DYLIB_PATH`
  unset, the backfill reports the configured library (`LibraryNotFound` when the file
  is absent) rather than `NoLibraryPath`. Version and help are answered in
  `main.rs:31-49` and record nothing. The requirement is Rust only.
- § 10.3: the finding that `rust/src/commands/mod.rs:3-5` says unported subcommands
  fail with exit 1 is removed. That comment no longer exists; `mod.rs:1-5` holds only
  the module header and imports. The dispatch cite that § 10.3 carried (`:48-104`) is
  now `:62-121`, which § 5.1 of this SPEC and § 2.1 of the INTERFACE use.
- The gate tests are the integration-program module `onnx_runtime_load_dispatch`
  (`rust/tests/onnx_runtime_load_dispatch.rs`), run with
  `CARGO_TEST_ARGS="--test main onnx_runtime_load_dispatch::"`.
- Companion to MOOTX01_CLI_INTERFACE 3.7.0, which carries the matching § 2.1 and § 11
  text. The pair shares one version (VERSIONING § 5, rule 6).

### 3.6.0 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.6.0. MINOR (VERSIONING § 3.3): `mootx01 upgrade` prints one new transcript line in both ports, the access-field repair's `accepted outside the trust floor` report (Swift `UpgradeCommand.accessFieldRepairLines`, Rust `access_field_repair_lines`). It prints whenever the rows the repair counts as accepted with trust outside 3-5 (LOCUSKIT_SPEC 6.2.0, S-41) sum above zero, independent of the repaired total, and it repeats on every run because the counts are read from the post-repair bitmap each run. The repair is report-only: it does not move those rows into trust 3-5. No command, flag, exit code or argument changes, and no behaviour is removed or redefined. The line's exact text is INSTALLER_INTERFACE 2.44.0. Pinned by the Swift `UpgradeAccessFieldRepairStepTests.accessFieldRepairLinesReportAcceptedOutsideFloor` and the Rust `access_field_repair_lines_report_accepted_outside_floor`.

### 3.5.1 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.5.1. PATCH: the Rust twin of the Swift `DbDeleteAuthenticationTests.symlinkedEstateDirectoryRefusedBeforeLiveResident` is renamed from `directory_refusal_precedes_live_resident_probe` to `symlinked_estate_directory_refused_before_live_resident`, the snake_case of the Swift name, so the twin pair matches by name (K-542). Test name only; no production change and no change to the CLI contract.

### 3.5.0 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.5.0, from db-delete-path-followups: R-242
  (Perkins B), items 2, 3, 6 and K-222. MINOR (VERSIONING § 3.3): `db delete` gains
  two refusals, and no behaviour is removed or redefined. The pair shares one version
  (VERSIONING § 5, rule 6).
- § 5.14 step 4: a mounted estate is refused before owner authentication and
  confirmation, with ``'<name>' is mounted; run `mootx01 db unmount <name>` first.``
  and exit 1.
- § 5.14 step 8: the last check refuses a resident whose `estate.pid` names a live
  process, with the "is serving it" text and exit 1. A stale marker is not a refusal.
- § 5.14 (item 2): the listing, the re-list, the removals and the marker read use the
  standardized directory the guard checked.
- § 5.14, "Writers without a marker (R-242)": the residual for a writer that leaves no
  marker, and the precondition that stops every process using the estate first.
- § 5.14: PersistenceKit's `remove_install_key` is named as a re-export of
  EstateEncryption's, whose definition is cited at
  `packages/libs/EstateEncryption/rust/src/lib.rs:4211`. Every `file:line` cite in
  this document that points into `DbCommand.swift`, `cli.rs`, `commands/db.rs`,
  `DbDeleteAuthenticationTests.swift` or EstateEncryption's `lib.rs` is checked against
  its current symbol span, and the stale ones are re-pinned: the § 5.14 directory-guard
  and create-cleanup anchors, the § 5.15 and § 5.19 anchors, the § 5.20 guard anchors
  and the § 10.1 D-18 anchor. The `check_pre_encryption_orphan` cite
  names its span (`lib.rs:798-822`), and its `fs::metadata` probe is at `lib.rs:808`.
  The older changelog entries keep the anchors they recorded.
- § 5.14 ordering: the directory refusal precedes the live-resident probe, and both
  ports pin it: Swift `symlinkedEstateDirectoryRefusedBeforeLiveResident`
  (`DbDeleteAuthenticationTests.swift`) and Rust `symlinked_estate_directory_refused_before_live_resident`
  (`commands/db.rs`).
- § 5.17 `db unmount`: `db delete` refuses a mounted estate, and a resident still
  serving the estate blocks the delete until it stops.
- § 5.14, Rust delete prose: the `remove_install_key` cite is corrected to
  EstateEncryption's definition at `packages/libs/EstateEncryption/rust/src/lib.rs:4211`
  (was `:4091`).
- § 5.14 step 4: the mounted refusal's output is stated per port, as for the
  directory refusals in step 7. Swift's ArgumentParser prints the line after
  `Error: ` with no usage text, Rust prints it bare, and both exit 1 (R-242 item 1).
  Swift throws `DbDeleteRefusal` for it (`DbCommand.swift:553-555`); a
  `ValidationError` there exited 64 with the usage text.
- § 5.19: the `provide_refuses_unreadable_key_file` cite is re-pinned to
  `db.rs:2293-2332`; the `db delete` tests above it in `commands/db.rs` grew by a
  direct guard assertion on the trailing-separator spelling and by their twin notes.

### 3.4.2 -- 2026-10-24

- Companion to MOOTX01_CLI_INTERFACE 3.4.2, whose § 11 records the single Rust
  integration-test program and its module-name filter. The CLI behaviour and
  `encryption_pending_notice.rs` source anchors are unchanged. Two
  behaviour-preserving production changes ride with the test migration:
  `dream` (Rust) stops its lease heartbeat at once instead of after the
  next heartbeat interval, and `release.rs` gives the minisign `--version`
  probe and the `-V` verification separate bounds (production passes the
  same `MINISIGN_TIMEOUT` for both). PATCH: test layout, those two
  production changes with no change to the CLI contract, and documentation.

### 3.4.1 -- 2026-10-23

- § 5.19 (K-441): the refresh gates now name all four Rust twins, with the K-430
  twin `a_transient_empty_estate_refresh_provides_no_key` at `upgrade.rs:2788`. The
  `upgrade` anchors are re-pinned: the refresh is `refresh_manifest_with`
  (`upgrade.rs:2824`, provision `:2842-2859`) and the encryption offer's provision is
  `upgrade.rs:2932-2944` (in `offer_estate_encryption_if_needed`, `:2882`). PATCH
  (VERSIONING § 3.3): documentation corrections only. The pair shares one version
  number with `MOOTX01_CLI_INTERFACE.md`, which carries the same re-pin.

### 3.4.0 -- 2026-10-23

- § 5.19 (K-418): the `upgrade` anchors are re-pinned to the current code. The
  encryption offer's key provision is `upgrade.rs:2901-2913` (in
  `offer_estate_encryption_if_needed`, `:2851`), and the manifest refresh's key
  provision is `upgrade.rs:2817-2827` (in `refresh_manifest_with`, `:2793`). The
  former `:2816-2825` and `:2900-2911` were stale.
- § 5.19, R-211 paragraph (K-418): the key-before-Encrypted-manifest rule for an
  empty registered estate's `upgrade` manifest refresh now applies to Swift on macOS,
  in Keychain form, with the Swift and Rust anchors and gates named there. Behaviour
  changed in Swift: `UpgradeCommand.refreshManifest` provides the key before the
  write and refuses it on a failed provision; off macOS no key is provided.
- Companion to MOOTX01_CLI_INTERFACE 3.4.0. MINOR (VERSIONING § 3.3): a Swift
  behaviour change. The pair shares one version (VERSIONING § 5, rule 6).

### 3.3.2 -- 2026-10-23

- Companion to MOOTX01_CLI_INTERFACE 3.3.2, with the install-key-repair
  feature (R-207). Editorial; no CLI behaviour change. PATCH (VERSIONING § 3.3).
- § 5.9, § 5.20 and § 10.3 (install-key-repair): the Swift and Rust
  `EstateOpenPosture` anchors are re-pinned to the current code. Moved:
  `ENCRYPTION_PENDING_NOTICE` `estate_open_posture.rs:92` to `:150`,
  `EstateOpenPosture.encryptionPendingNotice` `EstateOpenPosture.swift:354` to
  `:501`, `encryption_pending` `:213` to `:374`, the Rust guard call `:372` to
  `:453` and its R-55 order `:365-367` to `:446-448`, the Swift guard
  `EstateOpenPosture.swift:469-475` to `:488-494`, `fileState` `:291` to `:308`,
  and the `lstat` comment `:461-463` to `:480-481`.
- § 5.20: the orphan-guard paragraph names the path forms by their current
  signatures, `resolveWithKeyOrigin(databaseURL:registered:manifest:)` and
  `provideKeyWithOrigin(databaseURL:manifest:)`, in place of the
  `declaresPlaintext:` label the resolve form carried. The record form reaches the guard through the private
  `provideKeyWithOrigin(databaseURL:readManifest:)` overload.
- K-387: off-exchange commit SHAs in the preface and in changelog entries are
  replaced with the feature names cli-option-syntax and db-create-cleanup-parity-2.
  The pair shares one version (VERSIONING § 5, rule 6).

### 3.3.1 -- 2026-10-23

- Companion to MOOTX01_CLI_INTERFACE 3.3.1's signal-log settings-reader
  correction (R-236; R-65) and trait documentation. PATCH; no specification
  requirement changes. The pair shares one version (VERSIONING § 5, rule 6).

### 3.3.0 -- 2026-10-23

- § 5.14 (R-217 items 4-6; R-219 item 7): after the six checks, both ports read
  the estate UUID through a non-federating GeniusLocusKit open without identity-key
  store contact, then dispose of the identity key before the estate's entries,
  db key, empty directory and catalog record. An absent or empty database is refused
  by the read before any open, so nothing is provisioned. Identity-first disposal
  leaves the database intact for a rerun after a failed disposal; the identity key
  protects no data (R-33).
- States the port differences: Swift's Keychain service and UUID account, Rust's
  per-user identity folder and UUID key file, and missing-item or missing-file
  success. Quotes both disposal refusals and both unreadable-UUID stderr warnings;
  records failure retaining the estate, warning-and-continue on an unreadable UUID,
  and both ports' warning-write refusal before any entry, db key, directory or
  catalog record is removed, with the same exact refusal line and each port's own
  cause display. Swift's throwing warning sink checks `fputs` for `EOF` and
  displays the captured `errno` through `strerror`. Distinguishes the db key in
  the existing R-216 removal and retry contract.
- Re-pins every `DbCommand.swift` and `db.rs` body anchor for identity-key-first
  deletion, including the Swift anchors shifted by warning-write parity rework;
  historical changelog entries are unchanged.
- Companion to MOOTX01_CLI_INTERFACE 3.3.0. MINOR for an added requirement
  (VERSIONING § 3.3); the pair shares one version (VERSIONING § 5, rule 6).
  No CLI command or flag is added.

### 3.2.0 -- 2026-10-22

- keyed-open-cipher-check (K-333, R-245): § 10.2 states that a keyed open of
  `CommunitySourceEstateAccess` refuses with `cipherInactive` when the cipher is not
  active on the schema it checks, before any write. The refusal is the contract that
  `openExclusive()` and `verifyReadOnlyOpen(destination:)` must meet; the check is
  `EstateEncryptionMigrator.requireCipherActive(_:schema:)`, which passes only when
  `PRAGMA <schema>.cipher_status` returns `1`.
- Companion to MOOTX01_CLI_INTERFACE 3.2.0. The pair adds a keyed-open requirement to
  an existing surface (MINOR, VERSIONING § 3.3) and keeps one shared version
  (VERSIONING § 5, rule 6). No command, flag or public signature of this surface is
  added or changed.

### 3.1.0 -- 2026-10-22

- cli-option-syntax (R-218, including its empty-`=` correction; K-273): adds
  § 5.22 for both binaries, `mootx01` and `mootai`, in both ports. Declared long
  options accept separate and first-`=` forms; empty `=` means the bare option;
  separate dash-leading values are refused except `-` and the empty token;
  valueless flags refuse non-empty attached values. ArgumentParser's own help
  and version options and short options with `=` are outside the requirement.
- Tails keep their grammar: query drops its first separator; botlink call keeps
  `--` and later tokens; facts floor refuses a second value (Swift at run,
  Rust at parse, both exit 64). The mootai stress rewrite reads tokens as the
  parser does: a nonempty attached value consumes no following token; an empty
  or absent attached value on a value option consumes the next token. Both
  `--stress` forms become `--hold`, both hold forms stay, and `--gpu-first`
  drops its value in either form. Diagnostics and exit codes are unchanged.
  § 5.22 names the twin tests and shared query fixture; no D-item records K-273.
- Preference get/set read `--db` and help in any position before `--`,
  filling positionals in order; the terminator supplies no key or value.
  The preference twins pin this against unchanged ArgumentParser behaviour.
- Re-pins every active `cli.rs` anchor shifted by the preference fix and
  `take_value` removal, and the `mootai.rs` bench and stress anchors, to the
  working tree as of 2026-10-22 (including the stress rewrite from cli-option-syntax).
  D-16 remains solely the Rust-only `mootai --threads` surface gap and now
  distinguishes it from the common option grammar. Earlier changelog anchors
  remain historical.
- Companion to MOOTX01_CLI_INTERFACE 3.1.0. MINOR for an added requirement
  (VERSIONING § 3.3); the shared pair version follows VERSIONING § 5, rule 6.

### 3.0.1 -- 2026-10-22

- § 5.16 (install-key-repair, K-229, R-200): both ports provide a registered estate's
  key before replacing a stale plaintext declaration. A failed provision leaves the
  declaration; a failed manifest write keeps the key and backup (Swift: the Keychain
  item), with identical retry text and a separate no-key form for Swift off macOS or
  transient estates. Retry loads the retained key and mints none. R-33 and `db create`'s
  create-cleanup exception are unchanged. Names the Rust binary restore gate, the
  function-level order/R-200 gates, and the Swift stub-provider seam's limits: order
  and no disposal, not Keychain persistence.
- § 5.19 (R-79, R-211): Rust `provide_install_key` repairs a wrong-length `db.key` in place
  through PersistenceKit's `repair_install_key` re-export; quotes the replacement notice
  and repair-failure template. Create cannot reach that outcome; install and upgrade
  can. Upgrade repairs wrong-length keys silently and refuses on repair failure. Swift
  has no product file-key repair counterpart and re-exports none of the harness-only family.
- § 5.20: Swift install's macOS stale-declaration provider now reaches the orphan guard
  before the manifest write. § 5.16 and § 5.19 source anchors re-pinned; § 10.1 D-18's
  `InstallCommand.swift:738` and `:760` remain current. The matching anchor in the
  historical 2.59.4 entry is not rewritten.
  The `db.rs` body anchors shifted by this change were re-pinned to the current code.
- § 5.19 rework (R-237): unreadable `db.key` is refused by EstateEncryption's repair
  and reported before any manifest write, with the key file and backup record left
  as found; mootx01 does no pre-read. Corrects the repair premise and failure template,
  names both unreadable-key gates and their EE dependency plus the readable-differing
  control, and states why Swift has no file-key counterpart test.
- § 5.16 rework (F-3): Rust's provision-failure guidance names `estate.json` and adds
  no second period. Records Swift's existing wording without that manual-removal clause.
- § 5.16 rework (F-5): stale-declaration provision and manifest-write failures exit 1
  in both ports, with code citations distinguishing Swift's plain error from the
  separate `--no-encrypt` `ValidationError`. The F-2 source pin covers the macOS
  provider wiring that the stub-provider tests cannot observe.
- Rework anchors: re-pins the shifted `db.rs` and `install.rs` citations in §§ 5.9,
  5.14, 5.15, 5.16, 5.19, 5.20 and § 10.1 D-18; `DbCommand.swift` anchors outside
  § 5.19 and historical changelog entries are unchanged.
- PATCH under VERSIONING § 1.3 (corrections to incorrect behavior); no new public
  interface or schema. Companion to MOOTX01_CLI_INTERFACE 3.0.1. Both documents take
  3.0.1 because 3.0.0 was taken on exchange by db-create-cleanup-parity-2.

### 3.0.0 -- 2026-10-22

- § 5.14 (R-216; MAJOR, a requirement redefined and a contract line removed): every inspection error of the estate
  directory refuses in both ports, a missing directory included, with one text: `cannot delete estate '<name>':
  could not inspect '<dir>': <cause>; nothing was removed`. `<dir>` is the path each port inspects, in its lexical
  form, and `<cause>` is that port's own OS-error display. Swift's acceptance of a genuine `ENOENT` and its success
  line for an absent directory are removed. A directory that is really gone is refused on a first delete and on the
  rerun after a `catalog.remove` failure; the owner creates an empty directory at `<dir>` and reruns, and that rerun
  disposes of the key and removes the record. That rerun is a deliberate act: its key disposal leaves any of the
  estate's encrypted files left elsewhere undecryptable.
- § 5.14 (R-216): both ports use one removal order: entries, then the key (the Keychain key in Swift, `db.key` and its
  backup record in Rust), then the emptied directory, then the catalog record. The emptied directory is the rerun
  marker in both ports. Both ports print `Estate '<name>' deleted.` on success.
- § 5.14 (R-216): the `db create` minted-key cleanup runs the same guard and order in both ports. Its refusal is the
  `db delete` guard text without the `cannot delete estate` framing, reported after `Cleanup did not finish: `.
- § 5.14 (R-216): the 2.59.6 port-difference sentences are withdrawn and removed from the 2.59.6 entry, and the
  inspection-error sentence that replaced them there is removed too, since 2.59.6 accepted a genuine ENOENT. Neither
  port accepts an absent estate directory. The post-helper `catalog.remove` edge stays as written (R-216) and holds
  in both ports.
- § 5.14: anchors re-pinned to HEAD for the guard, the removal helpers, `performDelete`, the `db create` cleanup and
  the authentication block.
- § 5.14 (R-33): both ports re-list the estate directory after its entries are removed and before the key is disposed
  of. The re-list refuses, and keeps the key, any backup record and the entry, while the directory holds any entry
  other than the key: any entry in Swift, whose key is a Keychain item, and any entry other than `db.key` in Rust.
  The refusal text is the same in both ports, framed by `db delete` or by the `db create` minted-key cleanup.
  Both paragraphs now state that a directory not found at the re-list is treated as empty, any other listing
  failure keeps the key with the shared `install key at <dir> is unavailable: list the key directory: <cause>`
  text, and a non-UTF-8 entry name is converted lossily for display.
- § 5.14 (R-233; documentation only, no code change in either port): the path-name precondition for `db delete` and for the minted-key cleanup is stated after the removal paragraphs: no user other than the owner may write the estate directory's parent or any directory above it. Neither port checks it.
- § 5.14: the post-directory `catalog.remove` edge stays as written (R-216) in both ports; the following
  empty-directory-and-rerun paragraph states how the owner removes the retained record.
- § 5.9, § 5.14, § 5.20 and § 10.1: the `DbCommand.swift` and `db.rs` anchors are re-pinned to db-create-cleanup-parity-2. Anchors quoted in this changelog and in the 2.59.6 entry are the historical record.
- § 5.9 and § 5.19: Swift's notice-print anchors now point at the print statements, and the Keychain-help anchor
  points at the `--no-encrypt` flag help; the § 2.2 INTERFACE `db delete` anchor points at `commandName`.
- § 5.14 and § 10.4: Rust-only report-write failures are specified with their exact success- and abort-report
  error lines and exit 1. A failed success report leaves the estate deleted; a failed abort report leaves it
  untouched. Swift's `print` has no error-return path.
- § 5.3, § 5.5, § 5.16 and § 5.20: the `upgrade.rs` anchors (the quiesce call sites, `run_matrix_records_upgrade`,
  `matrix_records_upgrade_in`, `grant_reissue_lines`, `manifest_posture`, and the orphan guard with its refusal and
  catalog open) and the `UpgradeCommand.manifestPosture` anchor are re-pinned to the current code. No behaviour change.
- Companion to MOOTX01_CLI_INTERFACE 3.0.0. No new CLI command or flag.

### 2.59.6 -- 2026-10-22

- § 5.14 (K-233, R-33): restores the `db delete` retry contract for helper failures, excluding directory refusals
  that remove nothing. Both ports keep the catalog record until the files, key and any backup record are gone;
  once the failure's cause is resolved, a second delete authenticates again and finishes removal. Rust's
  phase-specific late failures remain explicit: backup unlink can follow `db.key` removal, and root removal can
  follow key and backup removal. The separate Rust edge is a `catalog.remove` failure after helper success:
  the directory is gone, so a rerun fails at `could not inspect`.
- Swift deletion now fails on Keychain disposal errors with the exact retained-record/rerun diagnostic, rather
  than succeeding with a warning; ArgumentParser prints it after `Error: ` with no usage text and exits 1,
  matching Rust. Links, including dangling links, and non-directories
  stay refused.
  The shared minted-create guard comparison and the current deletion/cleanup citations are corrected. Removes
  the erroneous 2.59.5 changelog sentence that withdrew retry and described disposal warnings as the contract.
- § 5.14: Swift anchors re-pinned.
- Companion to MOOTX01_CLI_INTERFACE 2.59.6 (§ 2.2 and § 10). No new CLI command or flag.

### 2.59.5 -- 2026-10-21

- § 5.14 (K-202): the `db create` cleanup paragraph is rewritten as parity with the Rust port, not an all-origin,
  all-phase guarantee. Swift's minted path runs the shared directory guard `refuseUnlessEstateDirectory`, then
  removes the directory, then disposes of the Keychain key; a refusal or removal failure leaves the key undisposed, since disposal follows removal, and a
  disposer error is reported as incomplete cleanup. Rust's minted path runs `remove_estate_files_then_key`: the
  directory check, the non-`db.key` entries, `db.key` through `remove_install_key`, then the empty directory. A
  backup-unlink failure can follow `db.key` removal, and a root-removal failure can follow key and backup removal.
  Non-minted cleanup runs no directory guard in either port and explicitly disposes of neither the Swift Keychain key nor the Rust backup record; Rust's recursive removal can take a restored local key file with the directory. `Nothing was created` appears
  only on completed cleanup and refers to the estate directory. Step 6 points at the create paragraph for the
  minted-key guard and names the unframed refusal.
- § 5.9, § 5.14, § 5.15, § 5.19, § 5.20 and § 10.1 D-18: citations re-anchored to the current `commands/db.rs` and
  `DbCommand.swift` lines after the K-202 change. The directory check is cited at `DbCommand.swift:544-554` and
  `db.rs:337-351`. Several cites were already stale at 2.59.4 (the § 5.9 list and open cites, the § 5.15
  `set_password` cite, the § 5.19 Keychain comment, and the § 5.20 Current state lines). No older entry is rewritten.
- Companion to MOOTX01_CLI_INTERFACE 2.59.5 (§ 2.2 and § 10 citations). No interface change.

### 2.59.4 -- 2026-10-20

- § 5.20 (R-93, R-123): the guard's trigger is a canonical file that is absent, a dangling link, or zero-length
  beside its `.pre-encryption` aside; the two probes (`stat` on the canonical path, `lstat` on the aside) are
  stated. The zero-length case has no wording of its own: it gets the missing-file refusal text. Current state
  rewritten: Swift runs the guard through GeniusLocusKit's `EstateOpenPosture` (`resolveWithKeyOrigin`,
  `provideKeyWithOrigin`) and every PersistenceKit SQLite open; Swift `install` does not open the estate and does
  not call it. The Rust trace cites the refusal text at `lib.rs:212-218` and the `install` reuse refusal in
  `repair_reused_audit_dialect`. § 5.16 points at the guard for an empty file beside an aside.
- § 10.1 D-18 records two Swift gaps: `--replace-db` (the aside is not in the replace list, anchor
  `InstallCommand.swift:738`), and `db create`, which refuses an orphaned name with "already registered" or
  "already exists" (`DbCommand.swift:124`, `:133`) before it reaches the guard, so it never shows the recovery
  text; Rust runs the guard first (`db.rs:425`). § 5.20 Current state no longer lists Swift `db create` as a
  route to the refusal, and the guard's order is stated: before any key call, after the R-55 other-links check,
  both ports. § 10.3: the stale `lstat` comments in `EstateOpenPosture.swift:461-463` and PersistenceKit
  `encryption.rs:479` are listed. Header re-pin note names § 5.16 and § 10.3.
- § 5.14 (K-33): the `db create` cleanup rule for both ports: a failed create removes the new estate directory
  and disposes of the key only when the provider returned origin `minted`; a provider that throws, or a key with
  any other origin, disposes of nothing of the key's backup record or Keychain key. Rust `db delete` anchors
  re-pinned to the current code (`db.rs:786`, helper `:366`). The stale `EstateOpenPosture.swift:483` anchor for
  `provideKeyWithOrigin(for:)` is replaced by `:542`.
- § 5.21: the maintainer-tooling note states the estate-surgery tool's own launchctl guard (test-host refusal in
  its process runner; real-home check on every daemon-control call) instead of saying it is not covered.
- Published text names no Enterprise-only path (R-137): checked, none found. § 5.18 cites "ruling R-98" (R-136).

### 2.59.3 -- 2026-10-20

§ 5.14 step 6: `db delete` of an estate whose directory is a symbolic link now fails with one message in both
ports, `cannot delete estate '<name>': '<dir>' is a symbolic link, not an estate directory; nothing was removed
and the link is left in place`, from a CLI check that runs before GeniusLocusKit's `verify_files_stay_inside`
(which stays as the backstop). Before, both ports surfaced the catalog's "estate manifest ... is unreadable"
detail. A regular file at the estate directory is refused with `cannot delete estate '<name>': '<dir>' is not a
directory; nothing was removed`; Swift used to remove it. `<dir>` drops any trailing separator. Anchors re-pinned:
`db.rs:832-848`, `:337`, `:366`; `DbCommand.swift:490-505`, `:507-521`, `:537`.

### 2.59.2 -- 2026-10-20

§ 5.5: the matrix-records step carries the GeniusLocusKit chain to the current estate format (now 1.18), not
to 1.17; the 1.16 -> 1.17 grant wire-form rewrite is one hop of that chain, and a rerun on an estate already at
the current format prints no re-issue line. Anchors re-pinned against the code: `MigrationCatalog.swift:169-225`
(refusal at `:213`), `rust-migrations/src/lib.rs:288-299`, `UpgradeCommand.swift:633-661`, `:677-698`,
`:688-689` and `:706-714`, `upgrade.rs:430-446`, `:404-410` and `:418-425`, `ServeCommand.swift:778`. No
contract change.

### 2.59.1 -- 2026-10-20

Published text names no Enterprise-only path: the estate-surgery maintenance tool is named by role, not by
its repository path, in § 5.20, § 5.21 and § 10.1 (R-137, R-154). No contract change.

### 2.59.0 -- 2026-10-20

- § 1: `mootai` is the only model child either port starts. Every hosted Core AI package and the NuExtract Tiny
  load in the process's one `mootai serve` child (Swift `ProcessModelRuntime.installMootAIChild`, Rust
  `configure_mootai_child_from_settings`). The Swift Core AI worker target, its hidden `coreai-nuextract-worker` and
  `coreai-classifier-worker` subcommands, the daemon's `runModelWorker` re-exec, the inline extractor host and the
  Rust `moot-nuextract-worker` binary are removed. `MootAICommand` lives in target `MootAIProgram`. The LLMLingua
  w8a16 export still loads in-process, under `CoreAILoadGuard`. MootProductIdentity's
  `fact_extraction_worker_executable` setting has no reader in `apps/mootx01`.
- § 1: the Swift Tiny's descriptor no longer lists the worker executable, so its package id changes once and
  every estate re-extracts with the Tiny once.
- § 5.13: the daemon has no model mode. § 7.1: the inline extractor lane row is removed. § 10.4: the Core AI
  worker port difference is closed.
- Upgrade: a daemon left running by `--no-restart` starts the new on-disk `mootai`; a protocol mismatch ends the
  child (`malformedResponse`) and fact extraction fails until the daemon restarts (INSTALLER_INTERFACE).
- Anchors re-pointed: `CommunityModelRuntime.swift`, the daemon `main.swift`, `MootMain.swift`'s non-macOS registry,
  and D-16's `mootai` anchors in both ports.

### 2.58.2 -- 2026-10-20

- The `serve`, `drain`, `dream` encryption-pending notice anchors in § 5.9 move to the lines the files have now: Rust
  `dream.rs:90` (was `:78`) and Swift `DreamCommand.swift:125` (was `:119`), both shifted by the dream command's
  session id code, and Rust `serve.rs:810` (was `:773`, already stale at 2.58.1). No behaviour changes.

### 2.58.1 -- 2026-10-19

- Every `CommunityResidentMain.swift` line anchor in § 5.8, § 5.10, D-11, D-12 and the discrepancy list moves two
  lines down, to the lines the file has now (`runProduction` `:129-364`, `makeResidentServer` `:559`, `residentServe`
  `:592`). The 2.58.0 anchors were each two lines short (Kong K-57). The contract host's `main.swift` anchors were
  already correct. No behaviour changes.

### 2.58.0 -- 2026-10-19

- § 5.8 steps 6 and 8: the production resident no longer builds its HTTP server before
  `AriaResident.runResidentDaemon` starts. `CommunityResidentMain.residentServe` builds it inside the serve
  closure, over the host roster the runner passes, through `CommunityResidentMain.makeResidentServer`. The
  first-party `mootx01/host/hosted-estates` method therefore answers the estate hosts the runner started. The
  step 1 pre-bind is unchanged.
- § 5.10: the contract host builds its HTTP server through `makeResidentServer`
  over an empty roster, so its hosted-estates method answers the sealed "Hosted estates unavailable" error.
  The contract host's environment and exit codes are unchanged.
- Line anchors re-pointed to the current `CommunityResidentMain.swift` and contract-host `main.swift`. Several
  were already one to seven lines off at 2.57.0 (`CommunityResidentMain.swift` `:180`, `:534`, `:581-583`; the
  contract host's `:120`). The kit hoist in this change moved the contract host's `ServerInfo` anchor from `:198`
  to `:200`, and its transient-record anchor is now `:162`.
- The discrepancy entry that cites `CommunityResidentMain.swift:534` (now `:618`) describes `estateOpenFailed`
  as a key provider failure. The comment there names the estate host, and that mismatch was already present at
  2.56.0. The entry is re-anchored only; it is not resolved here.

### 2.57.0 -- 2026-10-19

- The `fact-extractor-inline` Cargo feature is no longer forwarded by `apps/mootx01/rust` (its
  `Cargo.toml` entry is removed). The fact-extraction Tiny loads through the mootai child that the
  process installs (`aria_mcp::process_model_runtime::set_mootai_child`), and the `models` installer
  validates an installed package without a worker path. `drain` names the skip when no mootai child is
  installed. `fact_extraction.worker_executable` and the `moot-nuextract-worker` binary are unchanged; the setting
  is now read by no Rust code outside MootProductIdentity.
  No command, flag, output line or exit code moves.

### 2.56.0 -- 2026-10-19

- R-81 step 2: every apps/mootx01 Swift call site moves off the retired names. The posture is read with
  `EstateOpenPosture.resolveWithKeyOrigin(for:)` (serve, drain, dream, preference, reindex,
  the community host, upgrade) and the install key with `EstateOpenPosture.provideKeyWithOrigin(for:)`
  (`db create` and the encryption migration). The `EstateOpenPosture.swift` anchor for the Swift key route
  moves from line 407 to line 483, where `provideKeyWithOrigin(for:)` is declared. The
  Rust references in § 5.20 move to `resolve_with_key_origin`. The kit's `resolve(for:)`
  and `provideKey(for:)` wrappers stay in GeniusLocusKit (its own comment says R-81 step 3
  removes them); no apps/mootx01 call site uses them. Line anchors this change moved are re-pointed
  (`DbCommand.swift:128`, `preference.rs:182-207` and `:214-225`, `ServeCommand.swift:960` and `:967`).
- Behaviour change, `db create` on the encrypted path (Swift): a failed create disposes the
  Keychain key only when the key provider reports origin `.minted`, that is, this create
  minted it. The `keyExists` probe is removed. Every other origin (`.existing`,
  `.recreatedFromBackup`, `.restoredFromBackup`) is kept, because it may belong to an estate
  whose data is still on disk. A provider that throws reports no origin, so nothing is
  disposed. Before this change, a refused Keychain probe read as "no key" and the key was
  disposed. The `DbCommand.swift:490-504` anchor for `db delete` is unchanged.

### 2.55.0 -- 2026-10-19

- New § 5.21: launchd isolation. It states the permission rule (the operated-on home and the
  process `HOME` must both resolve to the password-database home), the refusal code `-2` and
  its marker, the per-entry-point result when refused, and the test seam
  `LaunchAgent.$launchctlExecutor`. The permission check takes the process environment as a
  parameter, `launchctlPermitted(homeDirectory:environment:)`, so its `HOME` leg is tested
  through the production function. It records the two deliberate production changes:
  `enable` and `disable` restart through `startDaemon`, and a non-real `HOME` is refused in
  production. It records that the estate-surgery maintenance tool's `DaemonControl` is not behind the
  guard.

### 2.54.1 -- 2026-10-18

- DbCommand.swift line anchors re-pointed after db create's sequence moved into performCreate (R-102 point 1).
- DbCommand.swift line anchors re-pointed again after the create key probe (`keyExists`) added lines to `run` and `performCreate`.
- Swift `db create` disposes its Keychain key on a failed create only when a probe found no key stored under the estate path before `provideKey` ran. A refused Keychain probe reads as "no key", so the key is disposed. R-102 point 3 (an origin-returning `provideKey`) makes this exact.

### 2.54.0 -- 2026-10-18

- New § 5.20 (R-93): the pre-encryption orphan refusal. It quotes the refusal text of
  `EstateEncryptionMigrator.checkPreEncryptionOrphan(at:)` and `check_pre_encryption_orphan`,
  lists the guarded entry points (`db create`, `install`, `upgrade`, `serve`, `preference`,
  `facts`, `jev-judge`, `recall-effort`), and states the required behaviour: a refusal
  creates no estate file or manifest, exits with the operational-failure code `1`, and the
  user renames the `.pre-encryption` aside back to the canonical name. The check is
  read-only. Neither ESTATEENCRYPTION_SPEC § 4.1 nor § 12 records the check-to-create window.
- Current state recorded per command and per port. The Rust commands call the guard; no
  Swift command does (the only caller is the estate-surgery maintenance tool). Before the guard, a
  command can create the catalog file. The `preference` family runs the guard before the
  posture resolve, so an orphan leaves the install key and its backup record unwritten.
  § 10.1 D-18 records the Swift gap and names the two Swift points.
- § 5.9 and § 5.20: an orphaned mount prints the guard's text, with no posture wording and
  no unmount hint. The served estate keeps the posture wording, because its refusal is the
  one § 5.20 pins for `serve`.
- Citations in § 5.20 name the current lines: `db create` guard `db.rs:425`, `install`
  guards `install.rs:57` and `install.rs:125`, the serve guard `serve.rs:804`.
  `provision_database` does not check; its callers do.
- `install` has a second guard site, in the posture block after the catalog re-read
  (`install.rs:125`). `install --replace-db` now trashes the pre-encryption aside and its
  `-wal` and `-shm` siblings with the estate (`replaceable_estate_files`), so a replace no
  longer leaves the orphan the second site would refuse. The Swift replace has the same gap
  and is recorded in § 10.1 D-18.
- No command, flag, environment variable or exit code is added or changed.

### 2.53.0 -- 2026-10-18

- New § 5.19 (R-79): when `db create` (encrypted estate) or `install` (the stale-plaintext
  declaration path, § 5.16) restores the estate key from an existing key backup record, it
  writes one stderr line, chosen by outcome, each followed by a newline. `RecreatedFromBackup`
  (`db.key` missing, written from the backup) writes `Restored the estate key from an existing
  key backup.` `RestoredFromBackup` (`db.key` unreadable or the wrong length, left in place)
  writes `db.key is unusable. The estate key was taken from the key backup, and db.key was left
  in place. Move or repair db.key.` A key loaded from `db.key` and a minted key print nothing.
  `upgrade` prints nothing. This entry specifies the Rust CLI. The Swift CLI commands keep the
  install key in the Keychain and have no file backup record and no restore outcome, so the R-79
  notice has no Swift CLI trigger.
- § 5.16: the `install` bullet points to § 5.19.
- No command, flag, environment variable or exit code is added or changed.

### 2.52.0 -- 2026-10-18

- New § 5.18 (R-98): the community daemon's `lan_start` listener (`CommunityLANCoordinator`)
  serves plain HTTP with a bearer token, behind its authority grant, on a trusted LAN only;
  TLS is not shipped and is queued. Docs only: no code or command changes.

### 2.51.0 -- 2026-10-18

- PostgreSQL estates in `mootx01 upgrade` (§ 5.5, new paragraph). On the estate-only path
  and the convergence path, two steps run on a PostgreSQL estate before any step that
  opens it. First the R-35 audit-layout ladder (Swift `PostgreSQLStorage.auditLayoutLadder()`,
  Rust `persistence_kit::postgres::audit_layout_ladder()`) converts a Swift-layout
  `_storagekit_audit`; it prints nothing on success. Then the R-10 step 3 archive (Swift
  `PostgreSQLStorage.archiveEstateIDSchemas()`, Rust `PostgresStorage::archive_estate_id_schemas()`)
  moves old `pk_<random>` estate-ID schema relations into the `moot_archive` schema, with a
  row per move in `_moot_archive_manifest`. It deletes nothing.
- The archive prints the header line `  ✓ PostgreSQL estate-ID schemas: moved N relation(s) into
  moot_archive (manifest _moot_archive_manifest); nothing deleted` and one line per moved
  entry when N >= 1; an index is its own entry. It prints nothing when nothing moved. A
  second run prints nothing from either step and changes nothing.
- Failure lines: `  ✗ PostgreSQL audit layout ladder failed: <error>` and
  `  ✗ PostgreSQL estate-ID schema archive failed: <error>`. Each step returns false.
- SQLite estates are untouched. No command or flag is added. MOOTX01_CLI_INTERFACE § 2.3
  points here for the behaviour and the printed text.

### 2.50.1 -- 2026-10-18

- Docs-only: re-pointed stale db.rs / DbCommand.swift / serve.rs / cli.rs line anchors after the merge of lane/mootx01; Rust serve notice no longer claims estate data is encrypted at rest (dropped the parenthetical).

### 2.50.0 -- 2026-10-18

- Mounted estates (§ 5.17, new). `mootx01 db mount <name>` and `db unmount <name>` add
  and remove a registered estate on the install catalog's mounted list, and change
  nothing else. `db list` marks a mounted estate `(mounted)`, and `status` prints a
  "Recorded mounts:" section.
- `serve --mount <name>` (repeatable) serves each named estate beside the served one,
  with its own host and its own `estate.pid`. Refusals 1 to 3 (§ 5.17) run before the
  port hunt and before any estate opens. The per-mount checks 4 and 5, and each mount's
  posture, run before the port hunt and before any mount opens, in both ports. Recorded
  mounts apply only to
  an HTTP, non-frozen serve of the active estate that is not `--in-memory`.
- Port 0 is a resident transport in both ports: `--http 0` and `MOOTX01_HTTP_PORT=0`
  start the resident, and the invalid-value range text reads 0-65535.
- § 5.3: a mount whose marker names a live resident refuses the serve. § 5.4: a frozen
  serve refuses `--mount` before its HTTP refusal, and a frozen serve without `--mount`
  ignores recorded mounts without a notice.
- § 5.9: the Rust R-32 check for `db list` and `db open` asks
  `EstateOpenPosture::encryption_pending`, which is read-only, in place of
  `detect_estate_file_state` and `resolve`. The Rust serve's memory lock is stated: it
  runs after the refusals and the pre-open checks, and before any key loads.
- § 5.17 records one port difference: a deeper mount open failure prints the kit's error
  in Rust, and the `mootx01 serve fatal:` line in Swift.
- § 9: the wave-1 limit of `status` is recorded (run-only mounts and duty state are not
  shown).
- Line anchors in §§ 5.3, 5.4, 5.9 (the R-32 and memory lock notes), 5.17 and 10.1 (D-7 to
  D-10), including every `serve.rs` and `ServeCommand.swift` anchor, name the line that
  holds the code each sentence describes. No behaviour changed.

### 2.49.0 -- 2026-10-17

- grant-hop-report (Rust): the Rust matrix-records step now prints the same
  re-issue lines as Swift (§ 5.5). `matrix_records_upgrade_in` returns the
  chain report's `grant_unreadable_ids` through
  `EstateRegistry::new_sqlite_for_maintenance_with_report`, and the new
  `grant_reissue_lines` renders them, so the "Swift only" statement is gone. The
  § 5.5 Rust anchors move to `upgrade.rs:382-388`, `:396-403` and `:408-424`.
  No command, flag or exit code changes.

### 2.48.0 -- 2026-10-17

- R-31: `db create` and the first encryption in `upgrade` load the install key
  first and create one only when nothing usable exists. No run deletes a key file
  (R-32). A key left beside a still-plaintext estate is kept: the estate opens as
  plaintext with encryption pending, and the next `mootx01 upgrade` loads the
  same key.
- § 5.14 step 6 states the R-33 order for `db delete`: the estate's files, then
  the install key and its backup record, then the catalog record. The key goes
  through PersistenceKit's `remove_install_key`, which refuses while anything but
  `db.key` remains (R-45). Swift disposes of its Keychain key.
- § 5.14 step 6 states that a symbolic link at the estate directory, or any other
  non-directory, is refused before anything is listed. The refusal removes
  nothing and leaves the link in place. `db create`'s cleanup refuses the same
  way when it minted the key.
- `db create`'s cleanup removes a key and its backup record only when that
  command minted the key (R-33's one exception). A key it restored from a backup
  record keeps the record, which was on file before the command ran.
- The install-key backup location is resolved only where a key is provided or
  removed. `db create` resolves it only for an encrypted estate, after the
  refusal checks and before the estate directory is made, so `db create
  --no-encrypt` needs no HOME. A location that cannot be resolved creates no
  estate directory, key or backup record. The catalog open that runs first still
  creates `estatecatalog.json` when that file is absent. `db delete` still
  resolves it up front, because its record check runs even for a plaintext
  estate. A missing plaintext estate that a preference command provisions needs
  no location either; a missing encrypted estate still does.
- The `db.rs` anchors in § 5.14, in the setter and create-time paragraphs, and in
  the `db delete` and `db set-password` rows of MOOTX01_CLI_INTERFACE § 2.1 point
  at the current `fn` and statement lines of `commands/db.rs`.
- R-32: `db list` and `db open` report a registered plaintext estate that has a
  key beside it. The notice is `encryption pending: run mootx01 upgrade`, on
  stdout: `db list` indents it under the estate's row, and `db open` prints it
  after `Active estate set to`. `serve`, `drain` and `dream` print
  `mootx01 <command>: encryption pending: run mootx01 upgrade` on stderr once the
  posture has resolved and before the estate opens (§ 5.9). The check is
  read-only, and a failed check is a warning that leaves the command successful.
- § 5.9's R-32 lead sentence says a key exists for a plaintext estate, not that it
  sits beside it. A Swift key is a Keychain item; only the Rust port keeps `db.key`
  beside the file. The Swift command comments in `ServeCommand`, `DrainCommand`,
  `DreamCommand` and `DbCommand` say the same.
- The `file:line` anchors that cite `commands/db.rs`, `commands/serve.rs`,
  `commands/drain.rs`, `commands/dream.rs` and the Swift `Commands/` files
  (`DbCommand`, `ServeCommand`, `DrainCommand`, `DreamCommand`) in this document
  and in MOOTX01_CLI_INTERFACE were moved to the lines those statements now occupy.
  No statement changed; only its line number.

### 2.47.0 -- 2026-10-17

- `mootx01 reindex --lane keyword` refuses a stamped historical estate (below
  `EstateFormatVersion::CURRENT`) with the `offlineUpgradeRequired` text and
  exits 1, in both ports. Before this, Rust's reindex opened a historical
  estate through the maintenance path, which runs the migration chain. Rust now
  reads the stamp through a raw handle before any open, so the estate file is
  unchanged and no resident is quiesced for a refused pass.
- § 5.5: the Rust list of offline-chain callers keeps `mootx01 reindex`,
  qualified by the stamp check that runs before its open. The reindex paragraph
  states per port that Swift's reindex is not an offline-chain caller and
  Rust's is, behind that check. The Rust maintenance-open citation is corrected
  to `estate_registry.rs:1186` (the `offline_upgrade` branch of
  `wire_sqlite_semantic_recall`); the cited line was the Postgres lane's
  non-offline call.
- Tests: `apps/mootx01/rust/tests/reindex_historical.rs` pins the refusal on a
  1.16 estate (exit 1, the refusal line, byte-identical main database file, the
  stamp still 1.16) and pins that a current estate still reindexes.

### 2.46.0 -- 2026-10-17

- grant-hop-report (Swift): § 5.5 states that the matrix-records step reports
  the grants the 1.16 -> 1.17 hop left unconverted, and quotes the two lines
  `mootx01 upgrade` prints for them. The seam
  `UpgradeCommand.matrixRecordsUpgrade(configuration:identityKeyStore:now:)`
  now returns those ids as `[String]` (`@discardableResult`), and the new
  `UpgradeCommand.grantReissueLines(_:)` renders the lines. The estate is still
  stamped 1.17; the reported grants stay refused until re-issued. Swift prints
  the report; Rust prints none yet.
- § 5.5 anchors moved by the new code: `runMatrixRecordsUpgrade` is now
  `UpgradeCommand.swift:545-573`, the seam `:588-609` with its prepare call at
  `:599-600`, and `grantReissueLines` at `:617-625`.
- § 5.16 `manifestPosture` anchor corrected to `UpgradeCommand.swift:2247-2255`;
  the former `:2174` pointed at an unrelated line in the shared-content reclaim.

### 2.45.0 -- 2026-10-17

- R-42: § 5.5 states that the upgrade's matrix-records step carries the
  GeniusLocusKit migration chain to estate format 1.17, including the
  1.16 -> 1.17 grant wire-form hop, in both ports. It names the step's
  testable seam per port (Swift
  `UpgradeCommand.matrixRecordsUpgrade(configuration:identityKeyStore:now:)`,
  Rust `matrix_records_upgrade_in`), which
  `UpgradeGrantWireFormStepTests.swift` and `upgrade_grant_wire_form_tests.rs`
  drive over rows in every legacy grant form.
- § 5.5 anchors corrected against the code: `MigrationCatalog.swift:153-198`,
  `rust-migrations/src/lib.rs:269-280`, `UpgradeCommand.swift:545-572` and
  `:580-600`, `upgrade.rs:379-402`, `ServeCommand.swift:372`,
  `DrainCommand.swift:155`; the Rust path through
  `new_sqlite_for_maintenance` to `run_offline_migration_chain` is cited.
- § 5.5 states the offline-chain callers per port: in Swift only the matrix
  storage step passes `offlineUpgrade: true`; in Rust every
  `new_sqlite_for_maintenance` open runs the offline chain, which covers the
  later upgrade steps and `mootx01 reindex`.

### 2.44.0 -- 2026-10-17

- D-10 rewritten (§ 10.1). Both ports read `MOOTX01_RESIDENCY` and configure
  the process-wide `ResidentMemoryLedger` once at serve start, before any estate
  opens. Admission charges that ledger and no longer reads the per-estate
  `residentIndexBudget`, so the Swift serve had been passing a cap nothing read.
  The Swift serve now applies it to `ResidentMemoryLedger.shared` and drops the
  budget from both `EstateConfiguration` inits. The Rust serve never read the
  variable and now does. The residual divergence is the `disk` hint, which does
  not reach the Rust estate open.
- The parse is one type in each port, `ServeResidency` (Swift
  `MootEstateOpen/ServeResidency.swift`, Rust `commands::serve`). Both ports
  accept and refuse the same values and print the same refusal text. A byte
  count above `Int.max` is refused in both, not only in Swift.
- The parse does not print. `serve` prints the refusal line on stderr: Swift
  through `Logging.stderr`, Rust through `eprintln!`.
- Rust `serve` prints one stderr line when the hint is `disk`, stating that the
  Rust runtime serves ram-resident.

### 2.43.0 -- 2026-10-16

- R-30: a Rust tier password is read only from the controlling terminal, never
  from stdin. The read opens `/dev/tty` on Unix and `CONIN$` on Windows, with
  echo off on both. With no terminal it refuses before any prompt, with an error
  saying the password is read only from a terminal. § 5.14 (the Rust
  authentication bullet and the security boundary) and § 5.15 (the create-time
  prompts and the terminal paragraph, which replaces the Windows echo
  limitation) state this. Piped input is never taken as a password.
- § 5.15 records two accepted limitations of the terminal read: echo stays off
  if the process is killed mid-read, and Windows reads in the console input code
  page.
- Line anchors in § 5.14 and § 5.15 corrected to the current code: the `db
  delete` steps, `verify_owner`, the `set-password` setter, `settle_tiers`,
  `run`, and the `unlock` sealed-state message.

### 2.42.0 -- 2026-10-16

- New § 5.16: how `install`, `install --no-encrypt`, `upgrade`'s manifest
  refresh and `codex-memory doctor` treat an empty estate file (R-38), in both
  ports. § 2 scope lists it.

### 2.41.0 -- 2026-10-14

- New § 5.14: estate deletion. `db delete` requires owner authentication in
  both ports: the secret-tier password on Rust, LocalAuthentication at tier
  `secret` on Swift (refused off macOS). The order of checks, the meaning of
  `--yes` (it skips the typed confirmation only) and the security boundary
  (the gate stops someone without the owner's account, not a process running as
  the owner, and on Rust only once a secret-tier password is set) are stated
  (R-13).
- New § 5.15: tier passwords on the Rust port. `db set-password
  <restricted|secret>`, create-time prompting and `db create
  --no-sensitive-tiers`, the sealed state, the per-install scope of the
  password file (only a prompting `db create` writes it; a failed registration
  keeps the passwords), and the exclusive 0600 staging write (ADR-025).
- § 2: scope lists the two new sections. § 10.4: the setter and
  `--no-sensitive-tiers` are recorded as Rust-only by design, not as a defect.
- The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
  MOOTX01_CLI_INTERFACE move to 2.41.0 together.

### 2.40.2 -- 2026-10-14

- § 5.1: the bare-invocation behaviour is one rule for both ports (stdin a pipe
  starts `serve`; a terminal prints the root usage and exits 0), with anchors in
  both. Rust applies the routes on every OS; the Swift routing is macOS-only.
  Defect D-15 is closed: the entry is removed from § 10.1 and its § 9 question
  is gone. Closed defects are not kept, and D-16 keeps its number.
- § 5.1: states that no installed client depends on the bare route, and that
  the Rust configuration writer's stdio entry with no arguments would rely on
  it but is selected by no supported client.
- Rust line anchors throughout (§ 5, § 10.1 D-1 to D-14) are corrected to the
  current source.
- § 10.1: new defect D-17, the Rust installer does not register the Claude Code
  plugin marketplace.
- The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
  MOOTX01_CLI_INTERFACE move to 2.40.2 together.

### 2.40.1 -- 2026-10-14

- § 5.3 states the one-writer-per-estate rule (I-1) as the contract for the
  second-resident check; the Rust install-wide check stays as defect D-9, and
  the § 9 question about which check governs is closed.
- § 5.1 and § 10.1: the bare-invocation difference is recorded as defect D-15
  with the contract left open (§ 9), and the Rust-only `mootai --threads` as
  defect D-16, both moved out of the port differences outside the contract; § 10.4 keeps the Core AI worker split only.
- § 5.4: frozen serve requires an estate at the current format in both ports
  (Rust enforces it through `require_current`), stated as one rule.
- The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
  MOOTX01_CLI_INTERFACE move to 2.40.1 together.

### 2.40.0 -- 2026-10-14

- First version, written from the code of both ports: invocation and implicit
  routing, exit codes and version, the single-writer rule, frozen serving,
  offline migrations, provider activation, descriptor publication and
  generations with their MAC domains, the production composition and estate
  open order, the absence of production test hooks, the edition switch,
  federation sync ordering, the daemon shell modes, the validation commands,
  the parity fixtures, and the known defects.

## 6.0.0 -- 2026-11-11

- 2026-11-11 — agent-a6b18b1b071ac8f53 (mootx01-maintenance-open-now): the maintenance opens in the mootx01 CLI take one command instant (Rust upgrade and reindex, Swift reindex), the upgrade clock helper stays private, and the CLI SPEC and INTERFACE say so.
- 2026-11-11 — doc-level-restate-2 (R-205, R-351, R-352, R-353, S-462): The rulings register restates the dropped document levels and lands R-351 (Doc-Level lines), R-352 (ARIA_LEXICON trust values) and R-353 (first-promote figures, counted over the first promotion's range: 2,336 first-parent commits of which 813 merges in total and 30 on the first-parent line; 1,186 reached only through second parents); R-205 item 3 names which ruling item removes each source scan. No code change.
- 2026-11-11 — agent-abb77f7e767bd53e1 (R-284): the v2 install bundle is re-embedded at catalog identity c11c53ae in both copies (Swift EmbeddedArtifactsV2 and the Rust install-bundle-v2.json); the identity string is the only change.

## 6.1.0 -- 2026-11-12

- 2026-11-12 — agent-aa353ec1459d0cb45 (no K or R id; Doc-Level patch): INSTALLER_INTERFACE 1.6.1 entry names the maintenance open that upgrade calls, new_sqlite_for_maintenance_with_report_at. The public twin matches the source. No code change.
- 2026-11-12 — agent-a4a08f2591b09714d (R-322 item 4): mootx01 upgrade gains the corpus-chunk-hlc estate step. A standalone CorpusKit store at version 3 with a chunks table takes the full-width stamp columns in one transaction and is stamped 5, after manifest refresh on both routes, in both ports. CLI SPEC and INTERFACE carry the step. The version-3 store is filled from packed hlc and created_at, capped at the upgrade instant.

## 6.2.0 -- 2026-11-12

- 2026-11-12 — agent-a6bb76ce054f9badd (no K or R id cited; S-134, S-212): the stale plaintext declaration is removed through the catalog bound to its own record. Rust `remove_declaration_through_catalog` calls `EstateCatalog::remove_manifest(&record)` and Swift `UpgradeCommand.removeDeclarationThroughCatalog` calls `removeManifest(of:)`, so a `RecordMismatch` fails the refresh-manifest step unchanged. Both ports pin it by a twin test; the CLI SPEC and INTERFACE state the record-bound removal and its refusal. Builds only with GeniusLocusKit agent-a78f33156e2a4cd67 (Q-52).
- 2026-11-12 — agent-a3e3a92df211b02c7 (S-496, S-492): the CLI SPEC § 5.8 says the community-1.1 fixtures bind the bookmark calls' wire shape, not the daemon's answer to their placeholder bookmark bytes; the daemon's bookmark decode (S-492) may deny them. Code and fixtures are unchanged; finding agent-a3e3a92df211b02c7#1 is dropped under S-496.

## 6.3.0 -- 2026-11-12

- 2026-11-12 — agent-a59a82ad3870c7251 (S-498): mootx01 upgrade's matrix-records step leaves the GeniusLocusKit composite ledger at the current format in both ports; the CLI spec and interface cite the matrix-records code at its current lines.

## 7.0.0 -- 2026-11-13

- 2026-11-13 — agent-a2096aab1dd39357e (S-515 item 4, S-519): moot_connection_proposals is a read allowed by default, the pinned v2 inventory is 93 tools, and the install bundle identity follows digest 2a1edfaa, in both ports.

## 8.0.0 -- 2026-11-13

- 2026-11-13 — agent-a09e4cce74580897d (S-513, S-518): the upgrade schema step refuses a non-empty SQLite file with no tables as not an estate, and the Swift and Rust integration tests assert the refusal and that the file gains no table, format row or ledger row.

## 8.1.0 -- 2026-11-14

- 2026-11-14 — agent-ace20e18141179d5b (S-522, S-527): the resident daemon hosts the manager lane: a mutual SCRAM-SHA-256 proof on every connect, setup with the derived verifier (never the password), a verifier file, the lane listener with its exchange, token and throttle limits.
- 2026-11-14 — mgr-lane-set-docs (no K or R id named; settled S-527 item 4): MOOT_MGR_SPEC's two Rust port-gap notes (the lane client, and the Rust client following the Rust daemon lane) cite the settled item that names that follow-up; wording only, and no behaviour or INTERFACE section changes.

## 8.1.1 -- 2026-11-14

- 2026-11-14 — mgr-verifier-external-marker (no K or R id named; no settled item): MOOTX01_CLI_SPEC's manager-lane verifier paragraph marks manager-lane-verifier.json as a runtime file in the daemon's state directory, not a repository path; SPEC text only, and the published twin is identical to its source.

## 8.1.2 -- 2026-11-14

- 2026-11-14 — cli-spec-manager-lane-seam-anchor (no K or R id named; no settled item): MOOTX01_CLI_SPEC, the resident-daemon startup order at step 8, names the manager-lane composition seam (`startManagerLane`) by file, `CommunityResidentMain+ManagerLane.swift`, in place of the line range `:651-672`; SPEC text only, and the published twin is identical to its source.

## 8.1.3 -- 2026-11-14

- 2026-11-14 — cli-spec-lan-bind-fact (R-98): MOOTX01_CLI_SPEC § 5.18 states the shipped LAN bind (the daemon builds CommunityLANCoordinator without authority, on 127.0.0.1 port 0, so lan_start is denied with lan-authority-missing) and no longer says production binds 0.0.0.0; upgrade, migration and test citations are named by symbol or re-pinned; no requirement or interface section changes.

## 8.2.0 -- 2026-11-15

- 2026-11-15 — agent-ac6c64db33023aa88 (request mootx01-onnx-runtime; no K or R id named): the Rust port takes onnx and candle model packages and installs one only where its validation accepts it; a refused package fails the upgrade's model step on the estate-only route only, and a default for a runtime the port does not take is skipped; INSTALLER_INTERFACE and the Rust port's help text state this; no SPEC section changes.

## 9.0.0 -- 2026-11-15

- 2026-11-15 — agent-a52f118ada0cc4811 (R-14; S-581): a models manifest may mark at most one default per kind among the runtimes each port takes (Swift coreai; Rust onnx and candle), refused naming the kind and the port; the Rust test rust_installs_an_onnx_package moves to the integration group; INSTALLER_INTERFACE and its public twin state the rule and the refusal (major); no SPEC section changes.

## 9.1.0 -- 2026-11-16

- 2026-11-15 — agent-a464252727a50f75d (no K or R id): mootai serve records the ONNX Runtime path before it builds its host, and the serve tests that start real processes or estates run in the CLI integration target under one serialized suite; the pure suites are unit tests; the CLI interface names the moved test path and carries its Doc-Level.
- 2026-11-15 — mootai-ort-path-spec (no K or R id): MOOTX01_CLI_SPEC, FACTEXTRACTIONKIT_SPEC and INTERFACE, and ONNXRUNTIMELIB_INTERFACE document the Rust mootai child's ONNX Runtime library path step, and the MultiEstateMount test citations follow the tests into the integration target.

## 9.1.1 -- 2026-11-16

- 2026-11-16 — agent-a44cdff783dcf5197 (R-301): the seven pure skip-report cases move from the integration target to the unit target, their shared rendered-path vectors live once in Mootx01TestSupport, and the MOOTX01_CLI_INTERFACE citations name the new files and lines.

## 9.1.2 -- 2026-11-16

- 2026-11-16 — mootx01-skip-report-spec (no K or R id): MOOTX01_CLI_SPEC § 5.17 (Mounted estates): the shared redaction and public-text vectors, and the Swift and Rust skip-report gate tests, cite their current files and lines; no behaviour change.

## 9.2.0 -- 2026-11-16

- 2026-11-16 — agent-a285928320e6d17d1 (R-34, S-559, S-564, S-568, S-570, S-587, S-590): mootx01's Windows owner-only private files: the owner-only pass opens each file once and restricts that handle, refuses a volume without access lists, a redirected file and a file another account owns, creates through PersistenceKit's create_new_owner_only, and the install key backup subkey gets the owner-only list; the file-writing tests move to the integration group, and six refusal-text tests move to their own file.
- 2026-11-16 — windows-owner-only-spec (R-34, R-367, S-559, S-564, S-568, S-570, S-576, S-587, S-590, S-591): the Windows owner-only set's SPEC text in MOOTX01_CLI_SPEC (the owner-only step), ESTATEENCRYPTION_SPEC (§ 8.2, § 8.3, § 8.6c and the owner-only refusal rows) and PERSISTENCEKIT_SPEC (the db.key create), with their public twins and a re-pinned MOOTX01_CLI_INTERFACE anchor.

## 9.2.1 -- 2026-11-16

- 2026-11-16 — agent-a26dc2b730c46c1b8 (no K or R id; S-595): the Swift manager lane's hosted-estates method gives no reply to an id-less call, a notification, as the Rust lane does; a null id with params still gets -32602, and an empty roster -32603. MOOTX01_CLI_INTERFACE states the rule in both ports, and four tests pin it.

## 10.0.0 -- 2026-11-17

- 2026-11-16 — agent-a183e8b8d6689f923 (no K or R id named): the Rust owner password hash (`sensitivity_hashes::derive_hash`) returns a typed `DeriveHashError::NoDerivedKey` where it used to panic when PBKDF2 yields no key; `verify_password`, `TierHash` and `verify_owner` and their callers propagate it, and an owner check reports it as an I/O refusal, never a pass. Rust port only: the Swift grep found no owner tier-hash path, so no twin changes.

## 11.0.0 -- 2026-11-17

- 2026-11-17 — agent-a5e729b0038593866 (R-363): the Community review session outcome reports `skippedCount` beside the session, the count of records hidden above the caller's unlock; community contract 1.2.0 adds the field, its values `partiallyApplied`, `ever-accepted` and `above-unlock`, and a new fixture digest; the contract review-additions suite runs as an integration test, and the shared contract ShapeValidator is in Mootx01TestSupport. Rust owes the Community contract 1.2.0 (MOOTX01_CLI_SPEC D-23). Doc-Level minor.
- 2026-11-17 — community-contract-1.2-spec (R-363): ARIA_MCP_SPEC states that the review session read reports skippedCount beside the session (the number of active records the caller's unlock hides, counted and never named; 0 when none), and MOOTX01_CLI_SPEC §10.1 records D-23: the Swift resident alone serves community contract 1.2.0, and the Rust daemon owes it whole, the owed list being apps/mootx01/AGENTS.md §7. Documentation only; Doc-Level minor.

## 12.0.0 -- 2026-11-21

- 2026-11-20 — agent-ac4548b1bd1aa25db (no K or R id): the resident gate liveness exit writes its fatal line, last-exit report and marker-removal failures through a write that sets SIGPIPE off for its descriptor, so a closed stderr or stdout is dropped or throws instead of killing the process; the exit still removes its markers and exits 75. A subprocess test runs the contract host's gate-liveness probe with stderr closed and checks the report line, the removed marker and exit 75. The contract tests locate the contract host through one shared helper. The interface names the probe's marker variable, says a failed stderr write is logged to stderr only when stderr is open, and states the no-SIGPIPE rule.
- 2026-11-20 — mootx01-gate-liveness-spec: The command-line specification gives the exit for a resident host whose request gate stays full with no request completing. The host writes a reason line and a last-exit report, removes its discovery files and exits 75 so the service manager restarts it. The Rust port does not yet install the reporter; the specification records that as a known divergence.
- 2026-11-20 — mootx01-transfer-interrupted-spec: The command-line specification says a transfer job that was running when the daemon stopped answers after restart as waiting, with the job-interrupted reason. The daemon change that gives this answer is not yet in the tree; its lane lands it.
- 2026-11-20 — cli-spec-orphan-cite: The command-line specification names the pre-encryption orphan guard by its file and function, not by line numbers that no longer match the source.
- 2026-11-20 — agent-a3a31ef0c39a9f464 (no K or R id): the upgrade keeps allow grants. The permission migration moves only entries in ask and never tightens an allow grant or loosens a deny. Before binaries are placed, the upgrade stops the resident daemon, the daemon provider bundle when it is enabled, and the management console, and restarts them after convergence whatever the outcome; a refused stop places nothing. The convergence child is told that the parent holds the agents, and the resident check names why no resident serves the estate. The ssc-facts step records its unfinished work in the estate's upgrade-owed.json, so a killed upgrade resumes the keyword rebuild and the basis retrain on the next run. Swift only: the Rust port has no twin yet, and the two ports differ until it lands.
- 2026-11-20 — upgrade-converge-spec (no K or R id): the CLI and GLK specs describe the upgrade's agent hold and its restart order and refusal lines, the ssc-facts debt record and its resume order, the step table with each step's trigger, and the environment key the convergence child reads. The GLK spec now says a basis retrain runs only when one is owed. The Rust twins are marked pending.

## 13.0.0 -- 2026-11-22

- 2026-11-21 — agent-ac32d2fa1453d08de (mootx01): the contract-test host reads its test root and its gate-liveness marker only in a debug build; a release build of it exits 1 at start, before reading any environment variable, so the host cannot take a first-party root in a release build. The contract tests run the debug build. No change to the production daemon.
- 2026-11-21 — agent-aee76890d81937191 (mootx01, the Rust community daemon in the Rust-half set R-364; S-529, S-531, S-547, S-595, S-563, S-558, R-14): the Rust daemon serves the community half behind the amk-community-hook feature: the estate lifecycle and contract identity, the review family, the LAN tools with the capture-ledger counts, the Obsidian coordinator and its six tools, the transfer tools and their job sidecar, and the manager lane (the SCRAM gate, the setup-control port with its challenge file, the loopback HTTP side and its listener). `serve` starts the manager lane and, off the Mac, the setup-control port. The Rust manager lane's notification and invalid-params answers match Swift's. The manager-lane setup prints the Swift failure line on a start error. Tests that touch real files, sockets or threads move to the integration group.
- 2026-11-18 — rust-half-docs (S-529, S-533, S-538, S-547, S-549, R-364): the Rust half of moot-mgr closes its daemon gap lines in the design documents.
- 2026-11-20 — rust-half-docs (R-364, R-369 item 3, S-529, S-533, S-538, S-539, S-563; Kong rust-half-docs#1): the spec set states the Rust half as built: the Rust community half and manager lane (MOOTX01_CLI_SPEC §5.18 and §5.23, D-23), the Rust resident vault sync (VAULTKIT_SPEC), the stable first-party provider and community hook on the manager lane (ARIA_MCP_SPEC §12.5, §13), the Rust manager-lane client (MOOT_MGR_SPEC §14, §17) and the Rust default host (§5.23: the dispatcher always holds its default estate). Open: the LAN paragraph's ledger-count sentence is a comment finding for orc (rust-half-docs#1).

## 14.0.0 -- 2026-11-28

- 2026-11-22 — mkvyouurzpsmxllmxmovuoktqxqpopkz (mootx01, set contract-moves; v5.4 carries mount-dup, ff4, ff5, dead-stub, slow29): the contract tests are split into unit, integration and validation targets over one shared support target, and the contract root is found from the test products; serve skips a mount that repeats a served estate's directory or database file before its open; the upgrade step-result and real-entry tests are split without losing a test; the empty stub tests are removed; the large-archive pipe test moves to integration; the CLI interface gains its public copy.
- Ruling R-375's register and the PERSISTENCEKIT_SPEC row keys; the mootx01 CLI spec's repeat-mount checks (landed under ruling R-369) and their citations; the root workspace leaves out the generated validation copy; public twins kept in step.
- mkmvkxplmklzoqxxpvlylrwyxwyrwuss: mootx01: the drain prints the basis retrain's real outcome and skips the pay on a refused enqueue (both ports); the manager lane writes every admitted answer under a per-listener deadline (default 15 s); the export job refuses a granted directory that is gone or a symlink; the Rust resident serve exits 75 on gate liveness; real-process and real-SQLite tests move to integration targets, with one shared fixture file per helper; the schema step proves audit chronology on the real step; the CLI interface and its public twin follow, with comment and cite fixes.
- yunqzzztuqxrytxvkzxtzlwstnwxoswn: mootx01: the manager lane refuses malformed request heads; dream exits 1 on a refused duty; GLK errors print their description in Rust drain warnings; the allow-tier comment drops the grant floor
- zszxumqkloyyqyylrlsloyrlopnlpyqt: mootx01: the manager lane closes a request with an invalid or differing Content-Length unanswered; the registry-open comment names LocusKit's Storage error
- nmrouxxznxlxmopuunornurqktmttkvu: mootx01: rename training_id to weights_id (Swift, Rust, INSTALLER_INTERFACE)
- vnuzxkkwkywsoppkrqkonpxqpytpnpms: mootx01: governor-mountskip wave: mount posture and skip reporting in both ports, served-estate identity, honest upgrade convergence in Rust, upgrade debt record, Rust provider digest and dream refusal line, grapheme-safe cuts, Windows owner-only builder, mount duplicate twins, platform-log files split out, contract lines re-anchored; bound LAN connection read and write deadlines (denial of service), Swift only: the Rust port has no LAN listener.
- oyslstmqrnvysrpqwtpxrrkpuyyrvpun: mootx01: community transfer contract 1.3.0 (destination-exists), Windows owner-only OS codes, installer tar listing drain priority and large-archive hang guard, drain owed sweep under the one-hour wait cap, follow-ups to the previous review
- xoqswpuvkrxozxmkxmkvlmpxrxwtsyrq: mootx01: combined-amk-1126 (cli-amk-cites, manager-lane-carry, dream-refusal-typed-adopt, format-refusal-comment, manager-lane-unavailable-line, runtime-cites-set-tree). The per-commit Doc-Level trailers (patch, minor) are superseded by this one.
- rpmnktwrnlpxxyztlkvquopoutsnnsky: orc: R-370 in ARIA_MCP_SPEC (a v2 write reply carries only what the server minted, chose or changed; moot_file_memory answers one line; the scored reclassify apply refuses a duplicate source id); the manager lane takes a capability only the first-party authenticator issues (ARIA_MCP_SPEC, FIRST_PARTY_PROVIDER_INTERFACE, MOOTX01_CLI_SPEC); MOOTX01_CLI_SPEC: interrupted transfer jobs, dream refusals exit 1 in both ports while any other Rust fact-extraction error is logged and the run goes on, the Swift no-stamp serve text and re-anchored ServeCommand cites; MOOT_MGR_SPEC daemon gaps; the embedded installer bundle regenerated for the AriaMcpKit selected release; every public twin regenerated on the set's merge
- xyxvlysvoupkvnkqtyxzowmmoynkqowv: mootx01: Rust manager lane takes AriaMcpKit ManagerLaneCapability (set rust-manager-session). serve hands its one capability to start_served_manager_lane; AriaLaneDispatch builds AuthenticatedLane::manager_session(&capability). INTERFACE doc lines made true. Doc-Level: docs/reference/MOOTX01_CLI_INTERFACE.md patch
- ksyrvxqyvqmswpvnrvkmsunsuunstoru: mootx01: build and test the amk-community-hook code in the zone's Rust runs
- qysunsypnzlrnpklmvqqlslrpqsmnnov: docs(orc): land the lanes' SPEC drafts, cite AriaMcpKit by symbol in the server SPEC
- nmpsuqzkppxursnxrtklymxqmmuvyktn: mootx01: every Rust cfg feature arm in a zone test set; the Swift lattice scorer classifies through the slot it installs into, with its four-check twin
- vpwsrzooyxxwukrrullsysolsurnmzos: docs(orc): D-23 states the product behaviour only
- upwqlunpqxzpotyzvusslylyxvqvsytr: mootx01: the resident daemon refuses a frozen posture before it binds or opens (ARIA_MCP_SPEC 7.3; FIX-FORWARD tznkpqno#1, sev 1); install reuse opens the estate through PersistenceKit in both ports
- xtsvwwyvlsltllztooozztsvonypyoqt: SPEC lines for the resident daemon's frozen refusal and the install reuse open, the VaultKit C-10 parity sentence, and re-pointed daemon cites; public twins regenerated
- xsoossqlyvovkrqrustrnmvlwlpxqprl: mootx01: serve and the resident daemon print AriaMcpKit's shared frozen-with-HTTP refusal line; serve's text is unchanged and the daemon names itself (mootx01-daemon resident)
- qwqrrqlvrytnzvxuvmvqzvrpqwmywrxo: MOOTX01_CLI_SPEC names the shared frozen HTTP refusal line for serve and the resident daemon; serve.rs cites re-pointed; public twins regenerated

## 15.0.0 -- 2026-11-29

- xstymylqkqousvlnunzvkuvrqklznopm: mootx01: set rc-arctic-r2

## 15.0.1 -- 2026-11-29

- okquxyzkouumpnqumzwqywrmzsxqpusl: orc: rc-arctic-r2 docs, second part. MOOTX01_CLI_SPEC § 5.24 client permission tiers with ADR 0001 and the install sentence, the NuExtract-not-shipped line and the § 1 model notices line; INSTALLER_INTERFACE:1577 corrected; ROADMAP NuExtract entry; public twins regenerated.

## 16.1.0 -- 2026-11-30

- yustlwstlptxpuynvlpxvkmwqknrkolr: mootx01: fact extraction off in the shipped build

## 16.2.0 -- 2026-11-30

- qvuovqlqlsouvozrmoqkqqouzxrkwlos: mootx01: install and upgrade find the model notices beside the real binary when launched through a symlink. Both ports resolve symlinks before looking for the payload beside the binary (Swift realpath, Rust canonicalize; the path as given when it does not exist), so a run through the ~/.local/bin/mootx01 link finds bin/share/mootx01/models beside the placed binary. Install accepts PATH links the .pkg postinstall already placed, pinned in both ports. Model-notices headers say where the .pkg carries the notices. INSTALLER_INTERFACE says symlinks are resolved first. CLI interface and Rust drain comments describe the Rust fact-extraction notice paths as implemented.

## 17.0.0 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- vpqopxouqmtwkopnowtqsuuzxqzoxnnu: land vpqopxouqmtwkopnowtqsuuzxqzoxnnu (zone/mootx01)
- skspkoqonmpxnoypsszquxstntolxxql: land skspkoqonmpxnoypsszquxstntolxxql (zone/orc)
- tllmtlqospxsrmwwkpluqqwruoptvuuk: land tllmtlqospxsrmwwkpluqqwruoptvuuk (zone/orc)
- ymoxnrnlmrstztuzsnnoqppruxmvlzls: land ymoxnrnlmrstztuzsnnoqppruxmvlzls (zone/mootx01)
- tynyynswslyzllwpsqokuxmzulkktowk: land tynyynswslyzllwpsqokuxmzulkktowk (zone/orc)
- nmnqlovxkzqxwxwolmmqvuomlouupztk: land nmnqlovxkzqxwxwolmmqvuomlouupztk (zone/orc)
- zosslmlysptqtzmzkosllvypmoqwqqxv: land zosslmlysptqtzmzkosllvypmoqwqqxv (zone/orc)
- qsqtsszvwzzoxuzszounsnrxyulwupkn: land qsqtsszvwzzoxuzszounsnrxyulwupkn (zone/mootx01)

## 18.0.0 -- 2026-12-09

- lxrmnooyvpsokqnktuzoyvopzulwksxm: land lxrmnooyvpsokqnktuzoyvopzulwksxm (mootx01)

## 18.0.1 -- 2026-12-09

- mxylllzlxwqsvnytzzxrrnouyqknsoym: orc: spec text for published code. MODELRUNTIMEKIT_SPEC says MootAIChild refuses a mootai path that is not a regular file with an exec bit, symlinks followed, in both ports, and that no check ties the child to the running image. ARIA_MCP_SPEC 8.3 says a candidate row withholds sscFacts for a drawer whose undeclared provenance sensitivity LocusKit's fail-closed decode reads as secret. MOOTX01_CLI_SPEC cites follow the code on develop. ENGRAMLIB_SPEC states the wire surface EngramLib exposes through the Engram alias, the WireError name in both ports and a new conformance item C-5 for the wire form. jin.toml adds the zone-level idle-watch startup-boundary check. Public copies regenerated.

## 18.0.2 -- 2026-12-09

- nuvwrrwwrywqpoltlkyvrzslxpooxyww: orc: spec text for published NeuronKit and mootx01 code. NEURONKIT_SPEC C-19 names LocusKit's fail-closed provenance decode; 12.6.1 counts a failed claim, estateNotOpen on a closed estate included, as an error; theta retrain duty anchors re-pinned; Ok(false) defined once. MOOTX01_CLI_INTERFACE and MOOTX01_CLI_SPEC state the closed-estate line drain and dream print. Doc-Level: minor

## 18.0.3 -- 2026-12-09

- smvrnvsqntxuuqvuskyqrvskwzmtqsuy: orc: MOOTX01_CLI_INTERFACE and MOOTX01_CLI_SPEC state that Rust drain prints the closed-estate line only where a step receives the typed GeniusLocusKit error, and name the two Rust paths that still print a generic warning (the queue call of queueing unindexed drawers, the fact-extraction cycle). Doc-Level: patch

## 18.0.4 -- 2026-12-09

- wxszwutxsoslyvwvrousptonkrklooku: orc: MOOTX01_CLI_INTERFACE and MOOTX01_CLI_SPEC state that a Swift dream step meeting a closed estate prints the closed-estate line and exits 1 with no later step run, with the lattice score, preferred worker setup and policy restore lines; drain lists its Swift-only subject rider step. Doc-Level: minor

## 18.0.5 -- 2026-12-10

- kuwxywzvnpuowltuoozpxttvyxkomzrv: orc: GENIUSLOCUSKIT_SPEC retrain-close sentence corrected (in Rust only reindex_corpus holds the coordinator for the whole retrain; a host retraining outside the lock can see a close and records nothing); MOOTX01_CLI_SPEC and CLI_INTERFACE: Rust drain prints the closed-estate line at the unindexed-drawer queue call and the fact-extraction settle, as Swift does; public twins regenerated. Doc-Level: minor

## 18.0.6 -- 2026-12-10

- yslmvsplyylqzrpsqwokovltoxuvkoxl: land yslmvsplyylqzrpsqwokovltoxuvkoxl (orc)

## 18.0.7 -- 2026-12-10

- zvqmsqllztvqqurllqvxznypuomkqusq: land zvqmsqllztvqqurllqvxznypuomkqusq (orc)

## 18.0.7 -- 2026-12-10

- ssytosztvsmrkournmzvltvmvttzznus: land ssytosztvsmrkournmzvltvmvttzznus (orc)

## 18.0.8 -- 2026-12-10

- lzvvvszopzlqxwmwqtszynzkwszxwrqx: orc: MOOTX01_CLI_SPEC 5.5 states the drain instants; SYNAPSEKIT_SPEC B-13b names CorpusKit's post-publish rebuild and BETA compaction in place of THETA; MOOTX01_CLI_INTERFACE says a fact-extraction preference read storage error exits 1 in both ports; ARIA_MCP_SPEC says the one-shot dream ends on a failed open, a closed estate or a failed preference read, and a resident worker ends silently on a closed estate; SIGNAL_SCHEDULE_SPEC states one dream order for both ports and drops the order gap; jin.toml lists scripts/build_target_scheme.py wherever narrow_scheme.py is listed. Public twins regenerated.

## 18.0.9 -- 2026-12-10

- rmtryqyzlklnknyysrrylplsumotpout: docs: dream after-open manifest refresh and its fatal AfterOpen line in MOOTX01_CLI_INTERFACE, MOOTX01_CLI_SPEC and ARIA_MCP_SPEC; CLI_SPEC upgrade cites re-anchored

## 18.0.10 -- 2026-12-10

- ssyqkoqzurlmyypuklplokxvxsusssoz: land ssyqkoqzurlmyypuklplokxvxsusssoz (orc)

## 18.0.11 -- 2026-12-10

- ywukozxmwxttkmvywwspvtvknwuzrrty: land ywukozxmwxttkmvywwspvtvknwuzrrty (orc)

## 18.0.12 -- 2026-12-10

- ypnswkxozmmwrzpssnmkvlyrkwpukvqv: docs: MOOTX01_CLI_INTERFACE: the dream REM-BETA skip on a failed policy read holds in both ports, each running every REM cycle on one daemon

## 19.0.0 -- 2026-12-11

- vpnpmmqvyylxnpxsmnxkqpuykpxmytlt: mootx01: callers pass their own instant to GeniusLocusKit and LocusKit (GENIUSLOCUSKIT_SPEC I-8 stage 2; Orc #61546, #61566, #61820). mx-glk-now-stage2: Rust fact_source_regrade_repair_step_tests.rs:33 moves to GLK mutate_at at 1_790_000_000_000. Twelve Swift test calls to LocusKit Estate.mutate pass now: testNow: CommunityReviewTests+DuplicatePartialResolution:35-37, +DuplicateResolution:83-85, +UnlockGrant:92, +UnlockResolution:27,:59, +UnlockRestricted:29, +UnlockSessions:104, and Integration CommunityReviewUnlockVisibilityIntegrationTests:28. mootx01-glk-now-stage2b: the community transfer reads the clock once per call at the dispatch boundary (CommunityContractDispatch+Transfer.swift), as Review and Capture do. It passes now: through importPlan, importExecute, exportScopes, exportPlan and exportExecute into occupiedLineageSet(now:) and every kit.recall(_:_:now:). Transfer integration tests pass a fixed instant (transferDrawerCaptureInstant where they capture at it, else testNow). Rust drain run_with.rs:133 polls drain_statuses_at at the drain's start instant. No mootx01 call reaches a clockless GLK form that has a now or _at twin. Doc-Level: none. FIX-FORWARD: apps/mootx01/rust/src/commands/upgrade/fact_source_regrade_repair_step_tests.rs:33 (sev 2): the mutate is stamped 1_790_000_000_000, before the capture's store-clock audit event (:121-123), so the fixture trail sorts mutate before capture. The test still takes the read-the-source-today branch. Pass an instant after the capture's stamp, or assert source_access_at is None. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+Classification.swift:90 (low): JsonSeedFile.parse(..., now: Date()) reads the clock inside a transfer helper. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+PlanToken.swift:39 (low): fmt.string(from: Date()) reads the clock inside a transfer helper. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+ImportJob.swift:46 (low): the job body passes now: Date() to VaultBridge, a second clock read after importExecute holds the dispatch instant; pass the execute's now into the job start. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+ExportJob.swift:71 (low): the same for exportExecute. FIX-FORWARD: docs/reference/MOOTX01_CLI_SPEC.md:925 (low, designer): the list of drain start-instant users leaves out the encode-status poll (Doc-Level: patch). FIX-FORWARD: packages/kits/GeniusLocusKit/rust/src/coordinator/drain_statuses.rs:6-8 (low, GeniusLocusKit): the comment still names mootx01 as a clockless caller; it is AriaMcpKit only now. FIX-FORWARD: apps/mootx01/Sources/mootx01/Commands/DrainCommand+settle.swift:142 (low, boundary, GeniusLocusKit): Swift kit.drainStatuses(handle) has no instant form, so the Swift and Rust polls take their ages at different instants; GLK adds drainStatuses(_:now:). FIX-FORWARD: apps/mootx01/rust/src/community/glk_transfer_estate.rs:58 (low, parity): the Rust transfer adapter reads (self.clock)() per recall, so one Rust transfer uses several instants where Swift uses one.

## 19.0.1 -- 2026-12-11

- wmtpvltuvoxzotpmpmkqvluzpxkpmuwy: squash zone/orc

## 20.0.0 -- 2026-12-11

- ympkzrwszpyymykmmxlvwzytpsqnuloz: mootx01: mx-now-fixforward (Orc #61958). These are the FIX-FORWARD lines from squash vpnpmmqv (5191ba0a73). - Swift drain settle's encode-queue poll calls kit.drainStatuses(handle, now:) at the drain's start instant, matching Rust run_with.rs:133. The wait's deadline stays on the wall clock. - The Swift community transfer helpers and job bodies take the dispatch instant: classifyImportFile(at:occupied:now:), isoNow(_:), runImportJob(..., now:) and runExportJob(..., now:). - Rust community transfer: each endpoint reads the clock once and threads it through CommunityTransferEstate::occupied_lineage_ids(now_ms)/scope_sensitivities(scope, now_ms), fresh_plan, GlkTransferEstate's recalls and the job bodies. GlkTransferEstate holds no clock (new(served)). - Rust fact_source_regrade_repair_step_tests asserts source_access_at is None before the step, which makes the read-the-source-today branch explicit. No test watches the instant: Swift has no seam, so one instant per transfer rests on review in both ports. MOOTX01_CLI_INTERFACE wording (:2064-2066, :2095, :2209-2210) is with Orc-Moot as old/new. Doc-Level: none here. FIX-FORWARD: packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/GeniusLocusKit+drainStatusesClockless.swift:10-13 (low, GeniusLocusKit): the comment still names the mootx01 drain command as a clockless caller; the remaining callers are AriaMcpKit diagnostics and VaultKit tests.

## 20.0.1 -- 2026-12-11

- okxxyzrposquymkkuuktltroukrvyvtu: squash zone/orc

## 21.0.0 -- 2026-12-14

- uuqmontmtwwyuvmuqsrlkypmzyuuttyt: land uuqmontmtwwyuvmuqsrlkypmzyuuttyt (mootx01)
- tytunxmwyomkzoqopnkqkqrwwllszynz: mootx01: (1) the upgrade's ONNX Runtime placement checks the archive lib/ before writing anything: a lib/ that is a link, and any link whose target is rooted, drive-prefixed, holds a newline, climbs above lib/ or resolves to a directory, refuses the whole placement; dangling in-tree links are kept; ort_library is set only when the placed library resolves inside lib/ (Rust). (2) The Rust integration tests open SQLite only through persistence_kit::sqlite_open_v2 (adopt_reused_estate, serve_mounts_held support). (3) SetNonBlockingTests move unchanged to a new MootDaemonProviderIntegrationTests target in Package.swift and Package.community.swift. Doc-Level: docs/reference/ONNXRUNTIMELIB_SPEC.md minor (wording in the docs pass).
- xnkokvpnyxxwxwyssvqtuxyymkyqzqnz: mootx01 docs pass for serve-through and pvv-type-only (docs only): MOOTX01_CLI_SPEC new 5.25 stdio proxy and manager-lane contract (reply written as its encoded bytes, doubles %.17g, SERVINGLIB_SPEC 4 item 1); MOOTX01_CLI_INTERFACE proxy row, loopback Host grammar now ServingLib's, 6.4 vector types are ServingLib's with mootx01's +Current and +Legacy extensions, manager-lane lines after mx-lane-rpc-encoded; INSTALLER_INTERFACE proxy helpers and verdict are ServingLib's; AGENTS.md proxy row. Public twins regenerated. Doc-Level: MOOTX01_CLI_SPEC minor; MOOTX01_CLI_INTERFACE major; INSTALLER_INTERFACE major
- wkxuxrxtsrzskzzoutmkkwuknvuyqomx: land wkxuxrxtsrzskzzoutmkkwuknvuyqomx (mootx01)
- mwlrkxsuunnktptyrnrzmlpqummwnwtx: squash zone/orc
- wryyorvpwnmpnlrmrouvwmrzumypskym: land wryyorvpwnmpnlrmrouvwmrzumypskym (mootx01)
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)

## 21.1.0 -- 2026-12-15

- mzurmuynnyqtrnlvzprvuszplnoumwwq: land mzurmuynnyqtrnlvzprvuszplnoumwwq (mootx01)
- tqsslunkrmxwvyqoywpklovxyvkvuxpo: land tqsslunkrmxwvyqoywpklovxyvkvuxpo (orc)

## 21.2.0 -- 2026-12-15

- xtylmqkrvmrksuulxqxuukssltpquknt: land xtylmqkrvmrksuulxqxuukssltpquknt (mootx01)

## 21.2.1 -- 2026-12-15

- kupxxvnypqstppmztsowkvlmyovkonzw: orc: spec text for sets walk-norung and onnx-provider-lists follow-ups (ADR 0092-0097), install.sh records and removes what it places in a custom layout, the estate tree home rule, and jin.toml MOOT_NUEXTRACT_ONNX_TINY

## 22.0.0 -- 2026-12-15

- qzptrpqtntosplovquzskvrtmqklqlun: land qzptrpqtntosplovquzskvrtmqklqlun (mootx01)

## 22.0.1 -- 2026-12-15

- suvlnzqlxkmwvvpurrxqoltsnkzyvnzt: orc: spec and root installers for sets tiny-serve-compile and walk-entry-at-use (ADR 0100-0109), install.ps1 Path kind rule, estate-tree spec, docs pass

## 23.0.0 -- 2026-12-16

- yruynntvqovqoqtpwwltttykqqlvvrzq: land yruynntvqovqoqtpwwltttykqqlvvrzq (mootx01)

## 23.0.1 -- 2026-12-16

- tsvvmkotuqyvwqmqwykrxxpypqrvsyur: land tsvvmkotuqyvwqmqwykrxxpypqrvsyur (orc)

## 24.0.0 -- 2026-12-16

- mnvvnsppsmwswnyqyouozvwklulzsmrl: mootx01: Kong's qzptrpqt fix-forwards (agent picker parity, compile tests, uninstall and upgrade tree), candle feature drop, interface docs

## 24.1.0 -- 2026-12-16

- znvnxsswvpxutlmukpusxvnprnluvton: land znvnxsswvpxutlmukpusxvnprnluvton (orc)

## 24.4.0 -- 2026-12-16

- zyytxquqwtyqkslozvmxuvyqouxyksvt: land zyytxquqwtyqkslozvmxuvyqouxyksvt (mootx01)

## 24.4.1 -- 2026-12-16

- vuxzvzoywlnmyvknlqopskorowqyrnpv: land vuxzvzoywlnmyvknlqopskorowqyrnpv (orc)

## 24.5.0 -- 2026-12-16

- mtunlltuqwzuylnvtnxkntxxwwrwqxlp: mootx01: harness-memory parity fix-forwards (no-restore order, sweep text, strict disable settings, reader rows)

## 25.0.0 -- 2026-12-16

- wwpnxmzvkwwlontozyqzqunqqtovqkwr: land wwpnxmzvkwwlontozyqzqunqqtovqkwr (mootx01)

## 26.0.0 -- 2026-12-17

- xwnluruuzrzorvkwyutxuxmkltwkppkn: mootx01: harness-memory fix-forwards from wwpnxmzv, both ports (INSTALLER_INTERFACE ADR 0143, ADR 0146)

## 26.0.1 -- 2026-12-17

- qqyoxlvmoyyuxxnlznuqllukvokptlpp: docs: no product process loads LLMLingua; both Core AI exports load and compile in the mootai child, and Swift mootai hosts w8a16 as Rust does (MODELRUNTIMEKIT_SPEC § The mootai child, INSTALLER_INTERFACE Model packages, MOOTX01_CLI_SPEC § 1, MOOTX01_CLI_INTERFACE; ADR 0155, Status lines for today). mootai compile names what the loader gives its host, so the Rust Tiny line carries ONNX Runtime status while finders and judges keep unavailableBackend (ADR 0154). Core AI cache-folder wording: the engine guard clears the folder cacheFolderName() names, clear(entryNames:) takes cache folder names (ADR 0153). Doc-Level: minor

## 27.0.0 -- 2026-12-20

- wwwwxkkzuxmoytztpprrqsrxywkvwpoo: land wwwwxkkzuxmoytztpprrqsrxywkvwpoo (mootx01)

## 27.0.1 -- 2026-12-21

- olvuxsmltpkrxmyrxmwxnmvynykttkvt: land olvuxsmltpkrxmyrxmwxnmvynykttkvt (orc)

## 27.0.2 -- 2026-12-23

- qqryvuskrlvxwxwmvyvpupkzsrvmwtmt: land qqryvuskrlvxwxwmvyvpupkzsrvmwtmt (orc)

## 27.0.3 -- 2026-12-23

- nxntrknwklklosqqylopuonzzkpnlrrt: docs(orc): reapply the designer's spec work held back for the recovery batch: ADRs 0206-0230 with their spec and interface lines, public twins and jin.toml (the reverse of the recovery back-out; ConvergenceKit spec lines already on develop)

## 28.0.0 -- 2026-12-24

- uuovmywstzvntkypowvuvquvoymvlmwn: land uuovmywstzvntkypowvuvquvoymvlmwn (mootx01)

## 28.0.1 -- 2026-12-24

- umtwwknpqvmvztwzvuvwsmwlrtomtlpw: land umtwwknpqvmvztwzvuvwsmwlrtomtlpw (orc)
- sryskvvyxuwkypruwwkvywtoqkwyuloq: land sryskvvyxuwkypruwwkvywtoqkwyuloq (mootx01)

## 28.0.2 -- 2026-12-24

- xxupyrykvuyuwottzzxopoptosztnxzr: orc: kit docs homes, spec rulings and public twins since 13d41671cb

## 29.0.0 -- 2026-12-28

- konzouuzqwpklwwottvzzvqmnszxokoy: land konzouuzqwpklwwottvzzvqmnszxokoy (orc)
- xxslswwvprommpnrzlronxtnlwmxovtr: land xxslswwvprommpnrzlronxtnlwmxovtr (mootx01)

## 29.0.1 -- 2026-12-28

- xzslrvrwyvzxpynvwxksvtxrwzspzppx: orc: ADRs 0323-0327 and their spec lines: new estate files take the requested posture, the identify-first maintenance open Status, the LoRA base package layout with one adapter for both runtimes, the FactExtractionKit base row, the product extractor on the resident base with base and adapters shipped as defaults, community contract 1.4.0 with reason code posture-mismatch, and the INSTALLER/MRK lines for the base and adapter kinds. Doc-Level: minor

## 30.0.0 -- 2026-12-28

- nmznspsmvtmyumrnxwytrlqrwrzxpwmt: land nmznspsmvtmyumrnxwytrlqrwrzxpwmt (orc)
- olvnvvpurntslmulownppxvysmvlyoqn: land olvnvvpurntslmulownppxvysmvlyoqn (mootx01)
