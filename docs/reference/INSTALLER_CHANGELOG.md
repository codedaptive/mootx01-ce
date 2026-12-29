# INSTALLER changelog

Append-only: newest at the end. Written at each promotion; never edited by hand.

## Earlier entries, moved from INSTALLER_INTERFACE.md on 2026-11-12

### 3.0.2 -- 2026-11-02

k788-upgrade-line-repin (K-788). PATCH (VERSIONING § 3.3): corrects the model-packages
`--no-restart` help citation to the current Swift flag declaration and corrects the
3.0.0 entry's inaccurate anchor claim. No requirement, behavior or public surface changes.
Companion CLI documents: MOOTX01_CLI_SPEC 4.0.3 and MOOTX01_CLI_INTERFACE 4.0.3.

### 3.0.1 -- 2026-11-02

upgrade-converge-pg-parity (K-685, S-128). PATCH (VERSIONING § 3.3): wording correction.
No step, command, option, exit code or public signature changes.

- § Preference table migration: the sentence that the step runs directly after the manifest
  refresh is replaced by the membership order. On a PostgreSQL estate: manifest refresh,
  then the audit-layout ladder and the estate-ID archive (MOOTX01_CLI_SPEC § 5.5), then this
  step. The two PostgreSQL steps do nothing on SQLite. Swift's convergence route runs the two
  PostgreSQL steps from this version (MOOTX01_CLI_SPEC 4.0.2).
- Companion to MOOTX01_CLI_SPEC 4.0.2 and MOOTX01_CLI_INTERFACE 4.0.2.

### 3.0.0 -- 2026-10-29
upgrade-floor-mark-and-results (S-134). MAJOR (VERSIONING § 3.3, row 1: removes or redefines an existing requirement): up to 2.45.1, § `ResidentDaemonQuiesce` said a step whose daemon would not stop is skipped and the next upgrade retries it; a quiesce failure now fails the upgrade on that run. (This entry replaces the unshipped 2.46.0 entry of the same work.) § `ResidentDaemonQuiesce`: the failure is attributed to where the quiesce was, `estate-quiesce` for the route hold, `flat-layout-adoption` for the Swift adoption before the hold, `corpus-counts-migration` for the Rust step after it; the Swift quiesce lines now print Rust's bytes (`✗ estate migration failed — the resident daemon would not stop, so no step ran`, `✗ <step> failed — the resident daemon would not stop, so the step did not run`); the hold's restart after a failed sequence has no test in either port (evidence gap). The flat-layout refusal prints no resume advice, and `mootx01 install` ends a failed adoption with exit 1 and no `Error:` line. § The install routine: new § Estate step failures paragraph. Every estate conversion step failure stops the sequence, fails the upgrade with one typed failure naming the step and exits 1; the agents restart, Swift's daemon-bundle convergence (now stated to run only when every estate step succeeded) and the encryption offer do not run; nothing is rolled back; running services stay on the current image. No exit-code value is added, but a run that ended with a failed step and exited 0 under 2.45.1 exits 1. A refused key provision in the manifest refresh is not a step failure (S-193 item 3, S-138); a failed manifest write is. A `--converge-only` child that ran and exited non-zero, or was ended by a signal, is a `child-convergence` failure and is not retried in the current image; only an unlaunchable child falls back, after one note both ports print (`Note: converging with the previous binary — the installed one could not run (<cause>).`). § Preference table migration: a sibling registered estate's moved-values read, catalog read, key, storage open or import failure fails the step in both ports and the settings keys stay; a sibling whose database is missing still waits. § Fact source re-grade repair (AD-03, AD-04): an active, pending or contested fact whose floor was recorded whole (bit 17 set, bit 36 clear) and whose source ID is empty or source drawer absent keeps its stored whole floor and gets only bit 36, with one `regradeFromSource` event, counted among the re-graded; later runs skip it. The `active-fact re-grade` line now reads `  ✓ active-fact re-grade: <n> fact(s) re-graded: each raised to the stricter of its own access and its source's, its filed-access floor recorded, or, where its source is empty or absent, its stored whole floor kept and marked`. Pinned by Swift `UpgradeAbsentEstateTests.upgradeMarksStoredWholeFloorWithoutSourceOnce` and Rust `upgrade_real_entry_marks_sourceless_stored_whole_floors_once`, which seed the same distinct held-access and stored-floor vectors and both assert the stored floor survives exactly. The recall time, vault-class, fact source re-grade, derivation quality rank and canonical payload sections say the upgrade exits non-zero on every route; the model-package section states the step is fatal on the estate-only route only. § Model packages (upgrade and a running daemon): the `--no-restart` help is cited (anchor corrected to `UpgradeCommand.swift:423-424` in 3.0.2). Companion to MOOTX01_CLI_SPEC 4.0.0 and MOOTX01_CLI_INTERFACE 4.0.0.

### 2.45.1 -- 2026-10-24
§ plugin-config-crlf (K-575): Swift readers of `~/.codex/config.toml` now accept CRLF line ends, matching Rust (`lines()` + `trim()`). Changed: `PluginDetector.isCodexPluginEnabled` (MCPEntryOwnership.swift), the `MCPClient.wired` TOML branch (ClientConfig.swift), the Installer `replacingTOMLTable` / `mergeIntoTOMLConfig`, `removeFromTOMLConfig`, `cleanupRedundantCodexDirectEntry` and `tomlServerEntry` (Installer.swift), and `CodexNativeMemorySettings.value` and `setting` (CodexMemory.swift). Writers keep untouched lines byte-identical and emit new lines with LF, byte-identical to Rust; a CRLF config no longer gets a duplicate table. Rust unchanged; CRLF twin tests pin parity in both ports. PATCH (VERSIONING § 3.3): behaviour fix, no command, flag, exit code or public signature changes.

### 2.45.0 -- 2026-10-24
§ MCP entry ownership, client-to-plugin table: (a) MootInstallerCore exports the client-to-plugin ownership table and the per-client ownership check as `PluginDetector.pluginOwnedClients` and `PluginDetector.ownsConnection(clientID:homeDirectory:)`. Swift `InstallCommand` consumes them in place of its local table with no behaviour change on Swift: `claude-code` and `codex` both map to `mootx01@mootx01`; `codex` checks config.toml plus the package cache, any other mapped client checks the Claude registry, and an unmapped client never owns a connection. (b) The Rust `mootx01 install` changed behaviour to match Swift. It now skips direct Codex wiring when the Codex plugin owns the connection (enabled config plus a cached versioned manifest). It now writes direct claude-code wiring when the plugin is absent or disabled; base Rust skipped it unless `--no-daemon`. The decision is `install::should_skip_direct_wiring`. Previously Rust mapped only `claude-code`; it now routes `codex` through the same table. (c) New Rust public twins in `core::mcp_ownership`: `is_codex_plugin_enabled`, `codex_installed_version`, `owns_codex_connection`, `plugin_owned_clients`, and `owns_connection_for_client`. MINOR (VERSIONING § 3.3): new public members; no command, flag, exit code or existing signature changes, but the Rust install decision changes as described in (b). Pinned by Swift `PluginDedupeTests` (`pluginOwnedClientsIsExactlyClaudeAndCodex`, `ownsConnectionClaudeCodeFollowsClaudeRegistry`, `ownsConnectionCodexRequiresConfigAndCacheManifest`, `ownsConnectionUnmappedClientIsFalseWithBothRegistries`, `ownsConnectionRejectsOtherHostsFixtures`); Rust `core::mcp_ownership` tests `codex_plugin_detector`, `plugin_owned_clients_is_exactly_claude_and_codex`, `owns_connection_claude_code_follows_claude_registry`, `owns_connection_codex_requires_config_and_cache_manifest`, `owns_connection_unmapped_client_is_false_with_both_registries`, `owns_connection_rejects_other_hosts_fixtures`; and Rust `commands::install` tests `absent_plugin_falls_back_to_direct_wiring`, `disabled_plugin_falls_back_to_direct_wiring`, `enabled_plugin_skips_direct_wiring_as_shipped`, `no_daemon_keeps_direct_wiring_with_enabled_plugin`, `codex_enabled_config_without_cache_keeps_direct_wiring`, `codex_owned_plugin_skips_direct_wiring`.

### 2.44.1 -- 2026-10-24
§ `db delete` refusals: the account of `db delete` now lists the four refusals that run before owner authentication (unknown name, `default`, the active estate, mounted) and states the live-resident refusal separately as the last check, after authentication, confirmation and the directory guard. Both the mounted and the live-resident refusals are `DbDeleteRefusal`, one line each, exit 1 (MOOTX01_CLI_SPEC 3.5.0, R-242). PATCH (VERSIONING § 3.3): this documents behaviour that the code and MOOTX01_CLI_SPEC § 5.14 already have; no command, flag, exit code, output line or public signature changes. Companion to MOOTX01_CLI_INTERFACE 3.7.1, which moves Swift's unknown-name, `default` and active refusals to exit 1.

### 2.44.0 -- 2026-10-24
§ Fact source re-grade repair, access-field repair: both ports print one new transcript line after the access-field repair line and the forbidden-combinations line, `  · accepted outside the trust floor: <d> drawer(s) and <f> fact(s) are accepted with trust outside 3-5; the repair reports them on every run and does not move them into it`, whenever the accepted-outside-floor counts (LOCUSKIT_SPEC 6.2.0, S-41: `AccessFieldRepair.Counts.acceptedOutsideFloorDrawers` and `acceptedOutsideFloorFacts`; Rust `accepted_outside_floor_drawers` and `accepted_outside_floor_facts`) sum above zero. The line is independent of the repaired total and repeats on every run, because the counts are read from the post-repair bitmap each run. It is report-only: the repair does not move those rows into trust 3-5. The text block adds the forbidden-combinations and accepted-outside lines beside the access-field repair line. MINOR (VERSIONING § 3.3): a new transcript line, no change to any command, flag, exit code or public signature. Pinned by Swift `UpgradeAccessFieldRepairStepTests.accessFieldRepairLinesReportAcceptedOutsideFloor` and Rust `access_field_repair_lines_report_accepted_outside_floor`.

### 2.43.2 -- 2026-10-23
§ Release verification, minisign public-key staging: the 2.43.1 entry no longer cites K-332, the minisign child bound settled by 2.43.0. Key staging answers a security-review finding that carries no K-id. Documentation only; no behaviour or signature changes.

### 2.43.1 -- 2026-10-23
§ Release verification, minisign public-key staging: both ports stage the embedded key beside the signature file under a random `mootx01-minisign-pub-<uuid>.pub` name, created exclusively at mode 0600. An existing file or symlink fails verification closed without being overwritten or removed. The staged key and adjacent stderr capture are removed on every path, including the timeout kill. No public signature changes.

### 2.43.0 -- 2026-10-22
§ Release verification, minisign child bound (K-332): every `minisign` child that release verification spawns is bounded by 30 s (`MINISIGN_TIMEOUT` in Rust, `ReleaseDownloader.minisignTimeout` in Swift). The bound covers the Rust `--version` presence probe as well as each `-V` run; Swift runs no probe. On expiry the child is killed and given a 2 s grace to be reaped, and verification fails closed with a message that names the child and the bound. Before this, an unresponsive `minisign` hung `mootx01 upgrade` indefinitely. An absent `minisign` now gives the same install-hint text in both ports. The Rust-only test `minisign_version_probe_that_never_exits_is_killed_at_the_bound` has no Swift twin, because Swift runs no `--version` probe. No public signature changes.

### 2.42.2 -- 2026-10-20
§ Fact source re-grade repair, access-field repair: the forbidden-combinations count covers repaired rows that
fail a forbidden combination or carry an undeclared state, and the report line is quoted in full as both ports
print it. Only a row that fails a forbidden combination has its next gated edit refused until its state moves.

### 2.42.1 -- 2026-10-20
Published text names no Enterprise-only path: the two PowerShell installers and the curl-pipe shell
installer are named by role, not by their repository path (R-137, R-154). No contract change.

### 2.42.0 -- 2026-10-20
§ Model packages: every hosted Core AI package and the NuExtract Tiny load in the process's one
`mootai serve` child, so the compiled-cache death clear is the `mootai` child's
(`ProcessModelRuntime.clearCompiledCache(after:)`) and the cache path's process directory
includes `mootai`. `CoreAILoadSentinel` (public API unchanged) now guards only the in-process
LLMLingua w8a16 load, bracketed by the internal `CoreAILoadGuard` (`ProcessModelRuntime.loadGuard`),
whose first `begin` runs `recoverCrashedLoads`. § Upgrade and a running daemon: a daemon left
running by `--no-restart` starts the new on-disk `mootai`; a protocol mismatch ends the child
(`malformedResponse`) and fact extraction fails until the daemon restarts. The classifier and
NuExtract worker subcommands and the inline extractor host are retired (MOOTX01_CLI_SPEC 2.59.0);
the internal target list names `MootAIProgram`.

### 2.41.2 -- 2026-10-18
Removed the `mergeIntoHermesYAML(at:serverName:url:)` overload from the listing: the overload was deleted from `Installer`, and every caller now passes the full `(at:serverName:binaryPath:url:vaultOff:)` form. No behaviour change.

### 2.41.1 -- 2026-10-17
Clarification of an existing contract, no signature change. § MootProductIdentity.Settings
and the seeder return-value divergence now state that an existing `config.json` the
seeder cannot read, that fails the config readability rule, or whose root or `daemon`
value is not a JSON object is refused and left untouched: Swift returns `false`, Rust returns
`Err`. A missing file is still created. Matches MootProductIdentity 1.4.0. The writer
paragraph now says the writer refuses a non-object root *like* the seeder.
Drafted by the tooling lane; reviewed and adopted by the mootx01 zone, which owns this
document (R-1).

### 2.41.0 -- 2026-10-14
The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
MOOTX01_CLI_INTERFACE move to 2.41.0 together. This document changes in the
`DbCommand` text of § 3: `db delete` requires owner authentication (the
secret-tier password on Rust, LocalAuthentication on Swift) and `-y` never
skips it; `db set-password` and `db create --no-sensitive-tiers` are named as
Rust-only. The paired SPEC adds § 5.14 and § 5.15.

### 2.40.2 -- 2026-10-14
The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
MOOTX01_CLI_INTERFACE move to 2.40.2 together. This document changes in § 2
(argv dispatch) and the CLI note in § 3: the Rust port applies the same three
argv routes as Swift on every OS, and a bare `mootx01` on a terminal prints the
root usage and exits 0. The paired SPEC closes the bare-invocation defect and
records the Rust installer's missing Claude Code marketplace registration as
defect D-17.

### 2.40.1 -- 2026-10-14
The companion documents INSTALLER_INTERFACE, MOOTX01_CLI_SPEC and
MOOTX01_CLI_INTERFACE move to 2.40.1 together. This document changes in § 2
(argv dispatch) and the CLI note in § 3: the Rust bare-invocation behaviour
now cites defect D-15 in MOOTX01_CLI_SPEC § 10.1. The companion SPEC records
D-15 and D-16 and states the single-writer and frozen-serve rules once for
both ports.

### 2.40.0 -- 2026-10-14
Synced to the code in both ports. Scope stated: the MootInstallerCore and
MootEstateOpen libraries, their Rust twin modules, and the install-family
command contracts; the full command registry, argv dispatch, exit codes and the
daemon executables are in MOOTX01_CLI_INTERFACE, and the companion SPEC is
MOOTX01_CLI_SPEC (front matter `purpose` and `relates_to`). § 1 lists the ten
products of `Package.swift` (MootDaemonFederation and MootProductDock marked
Pro/Enterprise only) and the Rust twin convention. § 2: `Installer.install`
gains `daemonURL:`, `directStdio:` and `vaultOff:`, and the remaining public
`Installer` statics, `UninstallOutcome`, `DirectEntryDedupeOutcome` and the
Codex direct-entry cleanup are documented; `MCPClient` gains its HTTP and proxy
fields, `resolvedConfigURL` and `wired`; `PermissionsWriter` takes an injected
tool list (`permissionEntries(toolNames:)`, `merge(into:toolNames:)`) and its
tier API (`Tier`, `classify`, `mergeTiered`, `migrateTiers`,
`hasAnyMootEntries`) and prefixes are documented; `HarnessMemorySettings`
`enable`/`disable` return whether the file changed, and the helpers shown as
public are marked module-internal; `ResidentDaemonQuiesce.hold`,
`ProcessIdentity` and `ResidentMarker.init` added. New § 2 entries: Codex
memory types, `InstallDepth`/`DepthInstaller`/`InstallBundle`/
`CodexPluginInstaller`, `MCPEntryClassifier`/`PluginDetector`/
`VersionSkewAdvisory`, `ClaudeDesktopExtension`, `ArgvDispatch`,
`BotLink`/`McpOneShot`/`McpLoopback` (loopback-only gate), the proxy and serve
helpers, § Daemon bundle (`DaemonBundle`, the `LaunchAgent` bundle install,
activate, assess and uninstall API, `ProviderOwnershipProbe`,
`BundleSignatureVerifier`), `DataRetention`, `ReleaseDownloader` and
`UpdateAdvisor`, each with its Rust twin or "Swift only". § 3: the two public
free functions and the public constant are named; `serve` is no longer called the default subcommand
(routing is `ArgvDispatch`); `db register`/`unregister`, `upgrade`,
`codex-memory`, and the `memory-tool` and `codex-memory` features of
`enable`/`disable` (with `--mode` and `--automatic-recall`) are documented with
their port differences. § 4 documents `InstallerError`, `InstallBundleError`,
`McpOneShotError`, `UpgradeError`, `CodexConfigWriter.WriteError` and the Rust
`MergeError` and `ReleaseError`. § 5 runs the suites through `make test-one`.
§ 6's example passes `daemonURL:`.

### 2.39.1 -- 2026-10-13

Changelog wording: process references removed. No contract change.

### 2.39.0 -- 2026-10-13
Both ports. `preference` reads and sets
`fact_extraction.extractor_unit` (`gpu`, `neural_engine`; unset prints `default`, the GPU). The engine guard's cache
clear is now the engine rung of the fact chain's compute ladder, not a refused load. The embedded install bundle's
`ariaBundleIdentity` follows the ARIA catalog identity (`moot_estate_status` gains `fact_models`).

### 2.38.1 -- 2026-10-12
§ Model packages, *Receipt bypass*: a bad stored
value refuses an install of any kind, and every install against an existing estate opens it once.

### 2.38.0 -- 2026-10-12
Both ports. `preference` reads and sets
`fact_extraction.receipt_bypass` (`on`, `off`). § Model packages, *Receipt bypass*: `models install` validates a finder
package's members under the estate's row; its read policy, warning line and refusal text.

### 2.37.0 -- 2026-10-07
GENIUSLOCUSKIT_SPEC 4.100.0, both ports. § Preference table migration: the step first
folds the estate settings an older build kept in the estate manifest into the preferences table (copied exactly, a
table-held row kept, the manifest rows removed only after the table write commits, a second run a no-op; SQLite only,
the Rust step names a PostgreSQL estate as not moved), with its two output lines and its failure text. § Provider and
worker preferences: the worker preference keys are table rows; `runtime_memory_budget_bytes` is a device file.

### 2.36.0 -- 2026-10-07
Both ports and the install scripts. A required
model whose release tag (or its asset) the repository answers 404 is the typed outcome `releaseMissing` /
`Outcome::ReleaseMissing` naming the tag, the asset and the repository; the step fails and no other repository is
tried, so an Enterprise build never falls back to the Community repository (`MOOTX01_REPO` names another). The model
fetch's refusal carries the HTTP status (Swift `ModelInstallError.httpStatus`; Rust `models::Fetch` now returns
`FetchError { reason, http_status }`). `install.sh`, the generated `Install-RequiredModels`, `fetch-release.sh` and the
release workflow's Windows model step name the tag, the asset and the repository on a failed fetch.

### 2.35.1 -- 2026-10-07
Both ports. Status reads a null `level_map_sha256` as no pin,
as the package load does.

### 2.35.0 -- 2026-10-07
Both ports. `preference` gets, sets and lists `fact_extraction.level.<kind>`
(95, 90, 85, 80, 75; unset prints 90; unknown kinds and levels refused before the estate opens); `status` prints a third
fact chain line, `Fact quality levels: <report>`; the tiered permission default allows
`moot_fact_quality_level_status` and asks for `moot_fact_quality_level_set` (91 ARIA tools).

### 2.34.0 -- 2026-10-07
Both ports. The fact source re-grade repair runs four
transactions: the new second one rewrites every stale drawer fingerprint (a Rust-written row hashed from the lowercase
UUID text, or an unset lineage) and prints `drawer fingerprints`; the access-field repair no longer rewrites
unset-lineage fingerprints, and its `unset lineages` line is gone.

### 2.33.0 -- 2026-10-07
The fact source re-grade repair's first
transaction writes a secret-and-public tunnel private, counts and reports the rows it writes into a forbidden
combination, and rewrites and counts stale unset-lineage drawer fingerprints; two transcript lines.

### 2.32.1 -- 2026-10-07
Review round 1 (perkins5 finding 1): the trail-cleared note's limit is stated.

### 2.32.0 -- 2026-10-07
The fact source re-grade repair notes on each event reason the floor fields
the source's audit trail cleared, and prints the new transcript line `trail-cleared floors` beside the filed-access
floors line. R-5T B stays applicable later from these notes.

### 2.31.2 -- 2026-10-07
Review round 2 (adams5 FAIL 1 and 3, kong5 K1-K2). § Fact source re-grade repair: a first event after the filing is
read only when it is a capture; the transcript line and the event-reason note name the cause as the trail not giving
the access at filing.

### 2.31.1 -- 2026-10-07
Review round 1 (perkins5 finding 1, kong5 C1-C2). § Fact source re-grade repair: the audit trail must replay to the
drawer's row; the first event is read when none precedes the filing; a fallback is noted on the event reason.

### 2.31.0 -- 2026-10-07
Both ports. § Fact source re-grade repair: the floor of an active,
pending or contested fact, and a floor recorded whole, is read against the source's access at the fact's filing, from
the source drawer's audit trail, falling back to the source today; new transcript line `filed-access floors` with the
count of written facts that fell back; floors carrying bit 36 are not re-derived; the residues apply only to the
fallback.

### 2.30.2 -- 2026-10-07
Review round 2 (adams5 FAIL, perkins5 R2-1). § Fact source re-grade repair: the transcript lines and event reasons name
both causes (an undeclared value, or I-22 on a declared row); a drawer that does not decode is still repaired and keeps
its stored fingerprint.

### 2.30.1 -- 2026-10-07
Review round 1 (adams5 FAIL 1 and finding 3, perkins5 finding 3). § Fact source re-grade repair: the access-field
repair refreshes a repaired drawer's fingerprint, writes a declared secret-and-public drawer or fact private, and keeps
a tunnel's exportability.

### 2.30.0 -- 2026-10-07
Both ports. § Fact source re-grade repair: a first
transaction maps undeclared sensitivity and trust values on drawers, kg_facts and tunnels to the next stricter
declared value, with one `repairAccessField` event per row and a count per table; two new transcript lines.

### 2.29.1 -- 2026-10-07
Review round 1 (kong5 C1, adams5 FAIL 2 and finding 3, perkins5 F2). § Fact source re-grade repair: a floor is
re-derived once (bit 36); a demoted fact with no floor takes its whole access; *What it leaves* names the floor-only
write; both upgrade residues stated; the active-fact line no longer calls a floor-only write "raised".

### 2.29.0 -- 2026-10-07
Both ports. § Fact source re-grade repair: the floor is per
field; the repair re-derives floors recorded whole per field (a demoted fact's kept whole) in the same transaction, and
both active-fact transcript lines name the floor.

### 2.28.0 -- 2026-10-07
Both ports. § Vault-class backfill: the step matches
through LocusKit's vault-import rule and sets bit 30 only; it no longer clears bit 18, and no upgrade step touches bit
18. The guard text for the 1.2 mission is withdrawn. The step's place, transcript lines and SQLite-only scope are
unchanged.

### 2.27.1 -- 2026-10-07
Review round 1 (adams5 finding 6). § Fact source re-grade repair: the no-op line names active, pending and contested
facts.

### 2.27.0 -- 2026-10-07
O4 A and O5 A, both ports. § Accepted-fact re-grade becomes
§ Fact source re-grade repair: the step runs after the KGFact identity backfill, adds the active, pending and
contested fact repair (`LaxFactRegrade.backfill` / `backfill_lax`), records floors, and prints two lines; the step name,
skip line, failure line and entry points are renamed.

### 2.26.1 -- 2026-10-07
Review round 1 (kong5 C2). § Vault-class backfill: the bit-18 clause must be deleted before 1.2 assigns bit 18.

### 2.26.0 -- 2026-10-07
Both ports. § Vault-class backfill is retargeted: it sets LocusKit operational
bit 30 (the vault-class mark) and clears bit 18 on the rows it matches. Bit 18 is reserved for the 1.2 read-only lock.
The step's place, its predicate, its transcript lines and SQLite-only scope are unchanged; `<n>` counts the rows
changed.

### 2.25.2 -- 2026-10-07
Review round 2 (adams5 finding 1). § Accepted-fact re-grade: the success line says each contested fact is under the
stricter of its own access and its source's, as the step does.

### 2.25.1 -- 2026-10-06
Review round 1 (perkins5 1). § Accepted-fact re-grade: a contested fact takes the stricter of its own access and its
source's on each field, never a copy that could widen it.

### 2.25.0 -- 2026-10-06
Both ports. New § Accepted-fact re-grade: an upgrade step after
the vault-class backfill, at every call site, that contests accepted facts laxer than their source once (SQLite;
PostgreSQL skipped, forward-only). The `--backfill-only` help lists it.

### 2.24.0 -- 2026-10-06
Both ports. New § Vault-class backfill (ruling J2 A): an upgrade step after the
preference table migration marks drawers vault import captured before the mark; a second run marks nothing;
PostgreSQL forward-only. `jev-judge` is the only way to set the key or turn the judge on (J1 B) and gains
`--allow-plaintext-key`: a key on an estate that stores in clear is refused without it (J4 B).

### 2.23.0 -- 2026-10-06
Both ports. The preference table step imports the shared `config.json` once per
estate (an import marker) and imports every other registered estate in the same run, opening the estate only once
its resident server is quiesced; `jev-judge --key-stdin` reads the key with echo off on a terminal; when a Jev change
reaches a running server is stated exactly.

### 2.22.0 -- 2026-10-06
Both ports. New `jev-judge` command: the Jev judge switch and the TypeSafe
key (read from stdin, never printed) in the estate's preferences table. The tiered permission default allows
`moot_jev_judge_status` and asks for `moot_jev_judge_set` (89 ARIA tools).

### 2.21.0 -- 2026-10-06

New § Preference table migration (an upgrade step, both ports, after the
manifest refresh). `recall-effort` / `candidate-pick` write the estate's preferences rows, not `config.json`.
`preference` reads and sets `fact_extraction.judge` and `fact_extraction.threshold_mode`.

### 2.20.1 -- 2026-10-06

Recall time convergence (review round 1): the report line counts unreadable rows; a refused stored text never
fails the step.

### 2.20.0 -- 2026-10-06

New § Recall time convergence: the upgrade step, both ports, that
rewrites whole-second recall-trace times in the millisecond form, directly after the shared-content reclaim at
every call site; its report line, failure line and exit. The `--backfill-only` help lists it.

### 2.19.1 -- 2026-10-05

The installed-share section names exactly which lookups use the resolver (the encoders and NuExtract; `models install` writes into its configured models directory, `configuredModelsDirectory` / `configured_models_dir`) and which do not (the KGF finder, judge, lattice and recall-compression packages, located by their settings). A missing executable path folds lexically in both ports.

### 2.19.0 -- 2026-10-05

New section "The installed share": `MootProductIdentity.InstalledShare` (Swift) and `moot_product_identity::installed_share` (Rust), the one resolver every model lookup and the install routine use, and the model resolution order. An executable inside an app bundle belongs to the directory holding the bundle, so the daemon provider finds the models installed beside `~/.mootx01/bin`. The required-model fetch defaults to the build edition's repository (EE builds: `codedaptive/mootx01-ee`); `MOOTX01_REPO` still overrides. The `models.json` default names the installed share.

### 2.18.4 -- 2026-10-05

The PowerShell block-name allowlist also refuses a block name that follows an allowed call on the same line; the text states that the rule reads source lines, so a name assembled at run time is beyond it. No signature change.

### 2.18.3 -- 2026-10-05

The drift gate's rule for the PowerShell installers is an allowlist: outside the generated block, the block's names may appear only in the two installer calls (`Install-RequiredModels -ModelsRoot ...`, `foreach (... in Get-RequiredModels)`); any other non-comment mention is refused. No signature change.

### 2.18.2 -- 2026-10-05

The drift gate's override refusal stated exactly: outside the PowerShell installers' generated block, a `function`/`filter` definition or `function:` drive assignment of a block function, in any case or spacing, and any assignment to `$RequiredModelsTsv`. No signature change.

### 2.18.1 -- 2026-10-05

Review fixes: the PowerShell installers' generated block is described (rows plus verify/fetch functions, drift-gated, a redefinition outside the block refused), `install.sh` refuses `\` and `:` in list paths as the ports do, an install skips every host it wired at every depth, and an install that selects no client places nothing beyond the settings defaults. No signature change.

### 2.18.0 -- 2026-10-05

New: § Install routine and required models. `mootx01 install` and `mootx01 upgrade` run one install routine (Swift `InstallConvergence`, Rust `commands::install_convergence`): settings defaults, required models, plugin packages, permission tiers, the estate hook, the agents restart. `mootx01 upgrade` now seeds the `config.json` defaults, places the required models before the estate steps, and in Rust rematerializes plugins and restarts the services in the new binary after the estate steps (they ran in the replaced image before). The required-model list `distribution/required-models.tsv` names the Arctic span encoder and NuExtract; both ports place and verify them in the share slot, from the release payload when its copy verifies, else from the release asset with its sha256 checked; `MOOTX01_UPGRADE_PAYLOAD_DIR` carries the payload to the re-executed binary. `install.sh` reads the list, the PowerShell installers carry its rows in a generated, drift-gated block; each verifies every package and fetches a missing one; new `install.sh --list-models` and `install.ps1 -ListModels`. `--backfill-only` and transient estates keep their contract (no routine). New gate `make check-required-models`.

### 2.17.0 -- 2026-10-05

The tiered permission default asks for `moot_propose_contradictions` in both ports: it is a mutation in the mutation inventory (`ToolMutationInventory.mutationTools` / `tool_mutation_inventory::MUTATION_TOOLS`), because a proposal can settle an existing PROPOSED tunnel, the same tier as `moot_review_tunnel`. The Swift installer allowed it (the Swift inventory had it as an additive write) and the Rust installer asked. No command or signature changes.

### 2.16.0 -- 2026-10-05

`recall-effort` / `candidate-pick`: the MCP tools that set a running server are now `moot_recall_effort_set` / `moot_recall_candidate_pick_set` (the combined show-and-set tools split into status and set). The tiered permission default allows the two status tools and asks for the two set tools. Command behaviour unchanged.

### 2.15.0 -- 2026-10-05

- `CoreAICompiledCache` moves to CorpusKitProviders (the Neural Engine rule's guard clears a refused compile's entry by the same rule); `isMainHash`, `entryName(hashFile:)` public.

### 2.14.0 -- 2026-10-04

- `CoreAICompiledCache.entryNames(descriptor:)`, `isEntryName`, `clear(entryNames:root:processNames:)`; the classifier worker's death clear and the inline host's `CoreAILoadSentinel` use the install's rule; `--no-restart` and a running daemon.

### 2.13.0 -- 2026-10-04

A recall setting command refuses, leaving `config.json` unchanged, when the file is one the recall reader refuses.

### 2.12.0 -- 2026-10-04

§ 3 CLI command surface: `recall-effort [LEVEL]` and `candidate-pick [PICK]`, both ports, read and set the server recall settings in the `recall` section of the estate's settings `config.json`.

### 2.11.1 -- 2026-10-04

- The compiled-cache clear fails closed on what it cannot read and follows no link.

### 2.11.0 -- 2026-10-04

- `models install` and the upgrade model step remove the compiled Core AI cache entries of an installed (or already
  installed) finder or judge package's assets, for the product's process names only (Swift).

### 2.10.2 -- 2026-10-03

- The status refusal text is stated exactly.

### 2.10.1 -- 2026-10-03

- The status switch lines read the selector's architecture as activation does.

### 2.10.0 -- 2026-10-03

- Status: the `Fact judge` line names `package` as a source and a package's default cut;
  the `Fact confidence floor` line carries `(unset)` while the estate sets none. The judge row of the install keys
  states the package default.

### 2.9.1 -- 2026-10-03

- The status switch lines: `; no finder router` when the mode applies to nothing; the router
  config is checked against its manifest; what `unavailable` covers is stated exactly.

### 2.9.0 -- 2026-10-03

- `mootx01 status` prints the fact chain's stage switches (`Fact threshold mode`, `Fact judge`) with their effective
  values and sources, both ports; `models install` never writes `fact_extraction.judge`.

### 2.8.1 -- 2026-10-02

- The finder package named in the models manifest's `shape` row is `kgf-finders-v2` (FactExtractionKit 1.19.0, the
  finder router).

### 2.8.0 -- 2026-10-02

- Both ports keep exactly an HTTP 200 answer; Rust reads curl's final status (`HTTP_STATUS_WRITE_OUT`).
- The `O_NOFOLLOW` boundary is stated: the last path component only; the parent folders are the operator's.
- The binary release path's curl (`core::release::release_curl`) starts as the models fetch's: `-q`, `--proto =https
  --proto-redir =https` and `CURL_TIMEOUTS`, which moves to `core::release` and serves both.
- A finder member and a Bonsai judge package carry a measured-peak `export-receipt.json`; install validation refuses
  one without a valid receipt, as activation does (FACTEXTRACTIONKIT_SPEC § Measured-peak receipts).

### 2.7.2 -- 2026-10-02

The tampered-package paragraph quotes each port's stderr line as printed.

### 2.7.1 -- 2026-10-02

Records how each port reports a tampered installed package at activation.

### 2.7.0 -- 2026-10-02

The settings writer becomes `writeValues` / `write_values`,
merging every key in one write, and the installer writes a package's keys through one
call; a `file` tarball is opened once without following a link and copied from that open
through the counted cap; curl starts with `-q` and gives up when silent (`CURL_TIMEOUTS`),
URLSession after 60 s idle (`fetchIdleTimeoutSeconds`); `models install` exits 1 with one
stderr line for an estate, manifest or id that does not resolve, in both ports; status
shows an earlier package a failed install kept.

### 2.6.2 -- 2026-10-02

The https cap is counted as the bytes arrive in both ports,
a symlinked `file` tarball is refused, an earlier package that cannot be restored is kept
and named, and the reasons sentence says which reasons match between ports.

### 2.6.1 -- 2026-10-02

The archive cap and the https redirect rule, mode
normalization after extraction, the rollback when the keys cannot be written, the
removal reports, the stricter `file` URL rule, the receipt reasons, and the upgrade
help text listing the model package step (it fetches only what the shipped manifest
names). The canonical payload convergence section names the model step after it.

### 2.6.0 -- 2026-10-02

`mootx01 models install <id>|--defaults [--manifest M] [--db PATH]` in both ports:
the models manifest, the install steps, the install record, the keys
per kind, the lines; the `mootx01 upgrade` model package step between canonical
payload convergence and re-projection; `mootx01 status` lists installed packages with
their training IDs. `MootProductIdentity.Settings` gains the writer
(`writeValue` / `write_value`) and the `models.release_catalog` key.
`ReleaseDownloader.sha256Hex(fileURL:)`, `validateTarballMembers(tarballURL:)` (now
public static) and `validateRegularMembers(tarballURL:)`; Rust `sha256_hex` streams.

### 2.5.0 -- 2026-10-01

`mootx01 upgrade` gains the derivation quality rank backfill step and its
report line, in both ports. The step order at every call site
is vector reclaim, the rank backfill, canonical payload convergence, then
template fact re-projection; the `--backfill-only` help lists it.

### 2.4.0 -- 2026-10-01

`mootx01 upgrade` gains the canonical payload convergence step and its report
line, in both ports. It runs directly before template fact
re-projection, and the `--backfill-only` help lists it.

### 2.3.1 -- 2026-09-28

Removed links to private lab records and lab/test commentary; the contract text is unchanged.

### 2.2.1 -- 2026-09-22

A `ResidentMarker` with the pid line alone never names a live resident,
both ports: a frozen stdio serve over a stashed estate whose pre-2.2.0
marker's pid had been reused by a sibling serve refused to open ("a live
resident already serves this estate") because the pid-only marker was
judged on pid and image and the missing port line fell back to the
install's daemon. A marker proves its writer only through its start token.

### 2.2.0 -- 2026-09-21

`ResidentMarker`: the resident's `estate.pid` carries its pid, start token
and bound port, both ports. A stdio serve forwards only to a resident the
marker proves is live (pid and start token) and only to the port that
resident recorded; a pid the operating system reused by another mootx01
process no longer makes a serve forward to the install's daemon and hand
the caller a different estate (2026-09-21). `status` and the upgrade quiesce
read the same marker.

### 2.1.0 -- 2026-09-16

Add offline matrix regeneration, calibration preservation, legacy retirement
and independently retryable physical reclamation.

### 2.0.0 (2026-09-15)

Updated the security repair contract and cross-port API guarantees above.


### 1.15.0 -- 2026-09-14
`DaemonClient.updateMemory(id:mutation:note:)` is removed. Harness memory
no longer supersedes or revives a row: a changed file files a fresh row
at the old row's location and leaves the old row untouched, so the
mutation requirement this method existed for is gone. `getMemory(id:)`
remains the only lookup the ingest path needs.

`IngestResult.Outcome.replaced` is retired; a changed file now reports
`.filed`, the same outcome a no-id file already used. The estate gains a
second row for that (slug, filename) pair: the old row is never
mutated. `HarnessMemoryIngest.summaryLine`'s `filed` count drops the
`.replaced` term accordingly.

### 1.14.0 -- 2026-09-09
Harness-memory re-enable identity and paging (Bob's ruling, 2026-09-09; both
ports). `HarnessMemoryRestore.restore(homeDirectory:daemon:)` discovers every
`harness-import/*` and `harness/*` row itself (the `projectSlugs` and `now`
parameters are gone), writes each file with its estate id as
`moot_memory_id` front matter under `metadata:`, and no longer supersedes the
row. New `HarnessMemoryFrontMatter` (`inject` / `strip`, byte-exact, shared
vector with Rust). `HarnessMemoryIngest.ingestFile` lost `isReEnable`: a file
carrying an id is matched to its row by `DaemonClient.getMemory(id:)` (new
protocol requirement); `IngestResult.Outcome.revived` is replaced by
`.matched` and `.replaced`. `LiveDaemonClient.listMemories` pages with
`limit` / `cursor`, restarts on `cursor_stale` / `cursor_expired`, and fetches
records with `memory_ids` batches of 50. `DaemonError.rpcError` is folded into
the new `DaemonError.refused(code:message:)`, which also carries ARIA v2
refusal frames (HTTP 200 with `result.isError`). Minor bump: the protocol
gained a requirement and two signatures changed inside the same feature.

Generated MEMORY.md round trip (reviewer finding 009; both ports).
`HarnessMemoryFrontMatter` gains the keyed forms `inject(_:key:value:)` and
`strip(_:key:)` plus `generatedIndexKey` (`moot_generated_index`); the
memory-id overloads are wrappers. The MEMORY.md restore generates for a slug
carries `moot_generated_index: true` in front matter and lists
`- [<name>](<name>)` lines sorted in byte order, identical bytes in both
ports. `IngestResult.Outcome` gains `.discardedIndex`: a MEMORY.md with that
marker and no memory id is removed without filing, so a disable → enable
cycle no longer adds one estate row per slug. `mootx01 enable harness-memory`
reports the discarded count in its ingest summary.

`HarnessMemoryIngest.summaryLine(_:)` gives the CLI the Rust port's ingest summary
words (filed, matched, discarded indexes, removed, skipped), so a matched file is
never printed as filed. `LiveDaemonClient.listMemories` treats `has_more` true
without a fresh `next_cursor` as `DaemonError.parseError`, matching Rust's
"malformed page": a wing whose tail is unreachable is never returned truncated.

### 1.13.1 -- 2026-09-09
Documented seeder Bool return-value divergence (Swift `Bool` vs Rust `io::Result<bool>`,
W-4): semantics table added to `MootProductIdentity.Settings` section. Both ports
now surface a stderr warning on seed failure (W-5).

### 1.13.0 -- 2026-09-08
R6 setting (2026-09-09): stats-store path is now a changeable setting.
`MootProductIdentity.Settings` added: reads `<config-dir>/config.json`
for `daemon.stats_store`, returns typed values with defaults.
`MootPaths.daemonStatsStoreDefault(dataDir:)` added: pure computed path,
no settings lookup, used by the install seeder.
`MootPaths.daemonStatsStorePath(dataDir:)` now checks `Settings.load`
first and falls back to `daemonStatsStoreDefault`.
`mootx01 install` calls `Settings.seedDefaultsIfAbsent` to write the
default into `config.json` when the key is absent (idempotent).
`mootx01 upgrade` leaves `config.json` untouched.
### 1.12.0 -- 2026-09-08
**EstateOpen funnel (both ports, M3 item 1).** Added `MootInstallerCore.EstateOpen`
(Swift) and `core::estate_open` (Rust) as the single entry point for opening the
estate catalog. Both ports execute the same two steps in the same order:
`windows_base_adoption` then `catalog_open`. The step list is published as
`EstateOpen.steps` (Swift) / `STEPS` (Rust) and verified by a cross-port parity
test reading `apps/mootx01/Tests/Fixtures/estate_open_steps.json`.

**`unlock` flag removed (R5).** `--db` was not in the `unlock` spec; the flag
is removed from both ports. `UnlockCommand.swift` and the Rust `cli.rs`/`parse_unlock`
no longer accept it; `Command::Unlock` carries only `tier`.

**`--http auto` on Swift `serve`.** `ServeCommand.swift` now accepts `--http auto`
(hunt from `MootPaths.defaultResidentPort` upward) alongside `--http <port>` (exact).
Matches the existing Rust behaviour (`HttpMode::Auto`). The `http` property type is
now `String?` instead of `Int?`.

**Stats-store path from configuration (R6).** `ServeCommand` reads the telemetry
store path from `MootPaths.daemonStatsStorePath(dataDir:)` directly rather than the
`ARIA_MCP_STATS_STORE` environment variable. `InstallCommand` no longer injects
`ARIA_MCP_STATS_STORE` into the launchd plist environment; the path is resolved by
the daemon at runtime.

**`EstateOpening` rename (AriaMcpKit Rust, M5-3).** `SqliteOpening` in
`packages/kits/AriaMcpKit/rust/src/estate_registry.rs`, `server.rs`, and
`dream_runner.rs` renamed to `EstateOpening` (name now reflects all backend kinds).
Callers in `apps/mootx01/rust/src/commands/` updated.

**`db delete` confirm flag aligned (I2-2).** Rust `db delete` now uses `--yes`/`-y`
(matching Swift). `--force`/`-f` is rejected. Abort exits 0 in both ports.

**drain/dream help text (W2-4).** `--db` help string for `drain` and `dream` updated
to `--db <name>|<dir>/<name>` matching `serve`, `query`, and `upgrade`.

**`EstateEncryptionBridge.swift` renamed** to `EstateEncryptionAliases.swift`; the
header now describes the file correctly (type aliases + one extension).

### 1.11.1 -- 2026-09-08
Removed stale `MOOTx01DatabaseError` declaration from §4 (the type was
removed in 1.8.0; its presence in the interface section was an oversight).
Reordered changelog newest-first: 1.8.0 and 1.9.0 were appended out of
order; reordered newest-first.

### 1.11.0 -- 2026-09-08
The Rust `mootx01` commands run on the estate catalog
(`genius_locus_kit::EstateCatalog`): `serve`, `drain`, `dream`, `query`,
`upgrade` and `db` take `--db <name>|<dir>/<name>`; `status` and
`codex-memory doctor` report the catalog's active record; `db` gains
`register` and `unregister` and `delete` refuses the active estate;
`install` records the `--no-encrypt` choice in the default estate's
manifest and reuses or replaces the default record's files; `uninstall`
inventories the catalog's records. The daemon quiesce in `upgrade` is
decided by the estate's own PID marker (`with_resident_daemon_quiesced(
estate_pid_file, step, daemon, work)`, `with_resident_serving`,
`resident_serves`); `upgrade` folds a legacy `no-encrypt` marker into the
manifest and refreshes the manifest after the schema step. Retired from the
Rust port: `MOOTX01_DATA_DIR` (the service unit and task carry no
data-directory value; `core::service::daemon_unit(binary, vault_on)`,
`mgr_unit(binary, token)`, `daemon_task_command(binary, vault_on)`,
`mgr_task_command(binary, token)` are infallible), `core::paths::
{ResidentDataDir, resident_data_dir, resident_data_dir_from,
is_resident_estate, estate_sqlite_path, active_estate, set_active_estate,
config_json_path}`, `core::service::{DaemonRegistration,
daemon_registration, daemon_registration_from_unit_file,
data_dir_from_unit, data_dir_from_task_command, hidden_launcher_path,
is_cmd_safe, is_systemd_safe, DATA_DIR_ENV_VAR}`, `core::encrypt_optout`,
`core::mcp_ownership::OVERRIDE_ENV_KEYS` (an MCP entry is foreign by its
shape or a `--db` argument only), and `install::{default_estate_exists,
apply_reuse(data), apply_replace(data)}` in favour of `estate_exists(
database)`, `apply_reuse(record, configuration)`, `apply_replace(files,
configuration)` and `replaceable_estate_files(record)`; `uninstall::
data_inventory(default_database, named_databases, configuration)`. moot-mgr
reads the configuration directory from `moot_product_identity`.

### 1.10.0 -- 2026-09-08
The community daemon (`mootx01-daemon`, the direct provider shell and the
nested helper) opens the estate catalog's active record once through
GeniusLocusKit (`CommunityEstateHost(record:kit:ownerIdentifier:identityKeyStore:)`,
with `handle()`, `estate()` and `databaseExists` for the coordinators);
`CommunityEstateLifecycleCoordinator`, `CommunityCaptureCoordinator` and
`CommunityReviewCoordinator` take `(host:layoutURL:)` and share that open;
`CommunityResidentMain.makeCommunityDispatch(host:layoutURL:state:...)`
replaces the layout-directory, owner and key-provider form. The daemon's
second database (`glk-estate.sqlite`) and its hand-computed
`~/Library/Application Support/MOOTx01/estate.sqlite` are gone; sidecar
state lives in `<configuration directory>/community-daemon/`. The census's
canonical estate is the app family's catalog default record in the group
container (`…/com.mootx01.ce/databases/default/estate.sqlite`), spelled from
`MootProductIdentity.Storage`. DECISION_INSTALL_TAKEOVER_2026-09-08.

### 1.9.0 -- 2026-09-08
Key custody and the at-rest open posture leave MootInstallerCore.
`EstateKeyProvider`, its `resolveOpenPosture`, `OpenPosture`, `PostureError`
and `KeyProviderError` are removed; the decision is GeniusLocusKit's
`EstateOpenPosture` (GENIUSLOCUSKIT_SPEC § ESTATE_OPEN_POSTURE), which every
mootx01 command, the resident daemon and the app call. MootInstallerCore
keeps `EstateEncryptionMigrator` (the EstateEncryption library under the
commands' spelling) and `DaemonControl.launchd(homeDirectory:)`, and no longer
depends on PersistenceKitSQLite. `DbDeleteCommand` disposes the estate key
through `EstateOpenPosture.disposeKey`.

### 1.8.0 -- 2026-09-08
Estate location leaves MootInstallerCore. `DatabaseManager` and
`MOOTx01DatabaseError` are removed: estate lifecycle (create, register,
unregister, list, open, delete) runs on the GeniusLocusKit `EstateCatalog`
(spec § ESTATE_CATALOG) and `mootx01 db` is its command surface; the
`config.json` active-estate pointer is gone with it. `MootPaths` loses
`dataDirEnvVar`, `estateFileName`, `resolveDataDirectory(environment:homeDirectory:)`
and `estateURL(in:)`: no environment value selects an estate or a data
directory, and the configuration directory is
`EstateCatalog.configurationDirectory`. `ResidentDaemonQuiesce` is documented
as it is: the estate PID marker decides the quiesce, with a `residentServes:`
form for callers that already know. `DataRetention` takes database URLs and
the configuration directory (`estateExists(databaseURL:)`,
`applyReuse(configurationDirectory:)`, `applyReplace(estateFiles:configurationDirectory:)`,
`dataInventory(defaultDatabaseURL:namedDatabaseURLs:configurationDirectory:)`).

### 1.7.0 -- 2026-09-07
The resident data directory comes from the daemon's service registration,
not the platform default. `mootx01 install` bakes `MOOTX01_DATA_DIR` into
the launchd plist / systemd unit / Task Scheduler action, so
`MootPaths.residentDataDirectory(homeDirectory:)` now reads the daemon
plist's `EnvironmentVariables["MOOTX01_DATA_DIR"]` and
`core::paths::resident_data_dir` reads the systemd unit's
`Environment=MOOTX01_DATA_DIR=` line (Linux) or the `mootx01` task's
`set MOOTX01_DATA_DIR=` command (Windows). New types
`MootPaths.ResidentDataDirectory` / `core::paths::ResidentDataDir`
(`directory` | `unreadableRegistration`): a registration that exists but
cannot be parsed makes every estate resident, so every upgrade step
quiesces rather than migrate under a daemon that may hold the estate open.
Changed signatures: `residentDataDirectory(homeDirectory:)` returns
`ResidentDataDirectory`; `isResidentEstate(dataDirectory:residentDataDirectory:)`
and `ResidentDaemonQuiesce.run` take it. New pure surface:
`MootPaths.registeredResidentDataDirectory(homeDirectory:daemonPlist:)`,
`core::paths::resident_data_dir_from`, `core::service::DaemonRegistration`,
`core::service::daemon_registration`, `daemon_registration_from_unit_file`,
`data_dir_from_unit`, `data_dir_from_task_command`, `hidden_launcher_path`.

### 1.6.1 -- 2026-09-04
`mootx01 upgrade` never creates content. The Rust distilled-representation
convergence step now opens the estate through
`EstateRegistry::new_sqlite_for_maintenance_with_report_at` instead of
`new_sqlite`, which skips `seed_wings_non_fatal` and
`register_default_minter_non_fatal`. Upgrade is a migration vehicle: it
converges what already exists and creates none. Default-wing seeding belongs
to `provision` and `serve` only. This matches the Swift port, which opens
through the bare `GeniusLocusKit.open(storage:owner:)` path (no
`seedDefaultWings` call). No new public API surface.

### 1.6.0 -- 2026-09-03
`mootx01 upgrade` quiesces the resident daemon only when the data directory
it is upgrading is the resident estate. Every backfill step in both ports
now routes through one helper (`ResidentDaemonQuiesce.run` /
`with_resident_daemon_quiesced`) that compares the resolved data directory
against `MootPaths.residentDataDirectory` / `paths::resident_data_dir` with
symlinks resolved; a clone reached through `MOOTX01_DATA_DIR` is upgraded
with the daemon left running and one line saying so. New public API:
`MootPaths.residentDataDirectory(homeDirectory:)`,
`MootPaths.isResidentEstate(dataDirectory:residentDataDirectory:)`,
`ResidentDaemonQuiesce`.

### 1.5.0 -- 2026-08-27
Renamed one public entrypoint. `LaunchAgent.honestServerStatus(registration:port:providerReportedState:)`
is now `LaunchAgent.observedServerStatus(registration:port:providerReportedState:)`.

Behaviour is unchanged: a registration, PID, or answering port is still
never reported as a running or ready server, and the provider's own
reported arbiter state still passes through verbatim. The new name states
what the function does (it reports observations and never infers
readiness from them) where the old one described the intent behind that
rule rather than the behaviour.

MINOR rather than PATCH because the public symbol changed. There is no
deprecated alias: the callers are `mootx01 status` and this repository's
own tests, all migrated in the same change, and a forwarding shim would
be the bridge pattern the house rules prohibit.

### 1.4.0 -- 2026-08-18
Added the authenticated coexistence surface.  New public types and
entrypoints in `MootInstallerCore`:

- **`OwnershipProbeOutcome` computed properties.**
  `requiresClientOnlyInstall: Bool`: `true` only for `.healthy(.bundled)`;
  the single gate for skipping daemon + bundle-plist registration.
  `blocksInstallByVersionMismatch: Bool`: `true` for `.incompatible`; no
  second provider is started.
  `normalInstallProceeds: Bool`: `true` for `.absent` and `.unauthenticated`
  (both allow normal install; `.unauthenticated` never kills the running process).

- **`LaunchAgent.authenticatedBundledOwner(outcome:) -> String?` (C5).**
  The single authoritative format point mapping a `ProviderOwnershipProbe`
  outcome into the `providerReportedState` string for `observedServerStatus`.
  `.absent` returns `nil` (fall through to registration/port observation).
  Healthy, incompatible, and unauthenticated outcomes produce non-nil strings
  carrying the provider's own wire vocabulary verbatim: no second copy of the
  arbiter vocabulary ("parallel copies fail").

- **`mootx01 install` coexistence gate (C2/C3/C4).**
  `ProviderOwnershipProbe` runs before every daemon registration decision
  inside the `!noDaemon` block.  Healthy bundled owner → client-only install
  (MCP client wiring only; `LaunchAgent.installDaemon` and
  `installDaemonBundleIfPresent` are both skipped; output: "Using
  MOOTx01-App resident provider").  Incompatible owner → verdict surfaced
  verbatim; no registration; no second provider.  Absent or unauthenticated
  → normal install path; unauthenticated warns but never kills.

- **`mootx01 upgrade` coexistence gate (C2/C4).**
  `UpgradeCommand.convergeDaemonBundle` runs the same probe before
  `LaunchAgent.installDaemonBundleDisabled`.  Healthy bundled → bundle
  convergence silently skipped.  Incompatible → verdict logged; return early.

- **`mootx01 status` provider-verbatim wire (C5).**
  `StatusCommand` calls `ProviderOwnershipProbe().detect()` and threads its
  result through `LaunchAgent.authenticatedBundledOwner(outcome:)` into
  `observedServerStatus`.  The `providerReportedState: nil` placeholder
  is replaced with the live probe result.  Status never equates
  registration/port/PID with readiness.

Minor-version bump: additive surface; all existing signatures unchanged.

### 1.3.0 -- 2026-08-17

- **Daemon provider bundle artifact.** The macOS pkg payload and
  release archive gain the signed app-like daemon bundle
  `Mootx01DaemonProvider.app` (bundle id
  `com.codedaptive.mootx01.macos.daemonprovider`), wrapped from the
  `mootx01-daemon` thin shell and staged inside the `bin/` payload so it
  rides the existing postinstall relocation to
  `~/.mootx01/bin/Mootx01DaemonProvider.app`. All artifact spellings live in
  ONE Swift constant surface, `MootInstallerCore.DaemonBundle`
  (`bundleName`, `executableName`, `bundleIdentifier`, `launchAgentLabel`,
  `residentModeArgument`, `installedBundleURL`, `bundleExecutableURL`,
  `launchAgentPlistURL`, `programArguments`, `ownedArtifactPaths`), and the
  Makefile / distribution/macos/build-pkg.sh / .github/workflows/release.yml
  spellings are parity-checked against it by LaunchAgentTests.

- **LaunchAgent contract.** The bundle-form daemon plist
  (`com.codedaptive.mootx01.daemon`, distinct from the retained legacy
  raw-serve `com.mootx01.daemon`) carries ProgramArguments pointing INSIDE
  the bundle: `[…/Contents/MacOS/Mootx01DaemonProvider, resident]`, never a
  raw binary with `serve`. It is the DISABLED-install variant
  (`RunAtLoad=false`, `KeepAlive=false`); `LaunchAgent.makeDaemonBundlePlist`
  is the source of truth and `LaunchAgent.installDaemonBundleDisabled`
  writes it, verifies it by READBACK, and never bootstraps. The `resident`
  mode exits 4 (`resident-unavailable`) until estate hosting activates;
 the disabled install makes that state unreachable in production.
  Upgrade retains the legacy artifact (plist, label, and running job
  untouched) until the bundle provider proves authenticated readiness.

- **Observed status vocabulary.** `LaunchAgent.observedServerStatus(registration:port:providerReportedState:)`
  plus `DaemonRegistrationObservation` / `DaemonPortObservation`: a
  registration, PID, or answering port is NEVER reported as a running/ready
  server; the provider's own reported arbiter state passes through verbatim
  (the status surface owns no second copy of the arbiter vocabulary).
  `mootx01 status` now reports through this surface.

- **Census dispositions and migration receipt.** `mootx01 install` registers
  the bundle disabled when present and runs the provider's read-only
  `census` mode (class labels, digests, conservative disposition; the five
  dispositions are `none-found` / `one-valid` / `already-converged` /
  `byte-identical-duplicates` / `multiple-estates-hard-stop`, with
  unverifiable identity always classifying toward the hard stop). The
  migration receipt (`MOOTX01-MIGRATION-RECEIPT-v1`, staged-before-rename,
  committed after) lives in the provider directory and is never touched by
  the installer.

- **Uninstall preservation.** Uninstall removes ONLY owned artifacts
  (`DaemonBundle.ownedArtifactPaths`: the bundle and its registration plist,
  plus the previously owned binaries/plists). Estate databases, migration
  receipts, backups, and Keychain credentials (K_install, estate keys)
  survive every uninstall; the explicit data-removal flow is separate,
  typed-confirmation-gated, and never touches non-owned census candidates.


### 1.2.0 -- 2026-08-07
Added Harness Memory Mode public surface. New `MootInstallerCore` types:
`HarnessMemoryPaths`, `HarnessMemorySettings`, `HarnessMemoryCLAUDE`, `HarnessMemoryHook`,
`HarnessMemoryRecord` (Sendable struct), `DaemonClient` (Sendable protocol),
`LiveDaemonClient`, `DaemonError` (new error type), `HarnessMemoryMatcher`,
`IngestResult` + `HarnessMemoryIngest`, `RestoreResult` + `HarnessMemoryRestore`.
New CLI subcommands: `enable harness-memory` (`EnableCommand`) and
`disable harness-memory` (`DisableCommand`), each with `-y`/`--yes` and
`--ingest-all` / `--restore-all` / `--no-restore` flags.
New internal subcommand: `hook-capture` (`HookCaptureCommand`, `shouldDisplay: false`),
invoked by `~/.mootx01/hooks/capture-harness-memory.sh` as a Claude Code PreToolUse
hook handler. Minor-version bump: additive surface, no existing signature changed.

### 1.1.0 -- 2026-08-03
Added `MCPClients.pluginServerName` (Swift) and `core::clients::PLUGIN_SERVER_NAME` (Rust) to the documented surface, and scoped `serverName` / `SERVER_NAME` to DIRECT (non-plugin) entries. The plugin package's MCP server key became `memory` so plugin tools surface as `plugin:mootx01:memory`; direct entries deliberately keep `mootx01`. Both keys are now named constants rather than scattered literals, and the two are not interchangeable. Minor bump: additive surface, no existing signature changed.

### 1.0.3 -- 2026-06-15
Corrected the moot-mgr platform claim again: the Rust `moot-mgr` now ships on **Windows as well as Linux**, not "headless Linux" only. Its admin control channel was reworked from a Unix-domain-socket-only transport to a cross-platform local socket (UDS chmod 0600 on Linux/macOS, named pipe with owner-only ACL on Windows) via the `interprocess` crate, satisfying the platform law (Rust targets Windows AND Linux). The Windows release archive now bundles `moot-mgr.exe`.

### 1.0.2 -- 2026-06-15
Corrected the moot-mgr platform claim: `moot-mgr` is not macOS-only. `apps/moot-mgr/rust` is a complete headless Linux vertical serving the same loopback web dashboard / read-API / control channel; only the macOS SwiftUI GUI is unported.

### 1.0.1 -- 2026-06-15
Corrected: the `mootx01` installer is **not** Swift-only. The Rust vertical (Linux/Windows) reimplements the same install/uninstall CLI natively and wires the same 12 MCP clients; `languages` is now `[swift, rust]`. Documented the split, CLI surface (both ports) vs `MootInstallerCore` library (Swift-only, reimplemented in Rust `core/`) vs `moot-mgr` (both ports; only its macOS SwiftUI GUI is unported, corrected in 1.0.2).

### 1.0.0 -- 2026-06-14
Established under VERSIONING.md: version number removed from the filename; front matter normalized; baselined at 1.0.0.

### 2.3.0 — 2026-09-23

Document the implemented typed runtime/feature/device preference routes, installed-profile discovery and composition boundary. Keep graphical presets, model qualification and device deployment separate.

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

## 8.2.0 -- 2026-11-15

- 2026-11-15 — agent-ac6c64db33023aa88 (request mootx01-onnx-runtime; no K or R id named): the Rust port takes onnx and candle model packages and installs one only where its validation accepts it; a refused package fails the upgrade's model step on the estate-only route only, and a default for a runtime the port does not take is skipped; INSTALLER_INTERFACE and the Rust port's help text state this; no SPEC section changes.

## 9.0.0 -- 2026-11-15

- 2026-11-15 — agent-a52f118ada0cc4811 (R-14; S-581): a models manifest may mark at most one default per kind among the runtimes each port takes (Swift coreai; Rust onnx and candle), refused naming the kind and the port; the Rust test rust_installs_an_onnx_package moves to the integration group; INSTALLER_INTERFACE and its public twin state the rule and the refusal (major); no SPEC section changes.

## 9.1.0 -- 2026-11-16

- 2026-11-15 — agent-a464252727a50f75d (no K or R id): mootai serve records the ONNX Runtime path before it builds its host, and the serve tests that start real processes or estates run in the CLI integration target under one serialized suite; the pure suites are unit tests; the CLI interface names the moved test path and carries its Doc-Level.

## 9.1.1 -- 2026-11-16

- 2026-11-16 — agent-a44cdff783dcf5197 (R-301): the seven pure skip-report cases move from the integration target to the unit target, their shared rendered-path vectors live once in Mootx01TestSupport, and the MOOTX01_CLI_INTERFACE citations name the new files and lines.

## 9.2.0 -- 2026-11-16

- 2026-11-16 — agent-a285928320e6d17d1 (R-34, S-559, S-564, S-568, S-570, S-587, S-590): mootx01's Windows owner-only private files: the owner-only pass opens each file once and restricts that handle, refuses a volume without access lists, a redirected file and a file another account owns, creates through PersistenceKit's create_new_owner_only, and the install key backup subkey gets the owner-only list; the file-writing tests move to the integration group, and six refusal-text tests move to their own file.

## 9.2.1 -- 2026-11-16

- 2026-11-16 — agent-a26dc2b730c46c1b8 (no K or R id; S-595): the Swift manager lane's hosted-estates method gives no reply to an id-less call, a notification, as the Rust lane does; a null id with params still gets -32602, and an empty roster -32603. MOOTX01_CLI_INTERFACE states the rule in both ports, and four tests pin it.

## 10.0.0 -- 2026-11-17

- 2026-11-16 — agent-a183e8b8d6689f923 (no K or R id named): the Rust owner password hash (`sensitivity_hashes::derive_hash`) returns a typed `DeriveHashError::NoDerivedKey` where it used to panic when PBKDF2 yields no key; `verify_password`, `TierHash` and `verify_owner` and their callers propagate it, and an owner check reports it as an I/O refusal, never a pass. Rust port only: the Swift grep found no owner tier-hash path, so no twin changes.

## 11.0.0 -- 2026-11-17

- 2026-11-17 — agent-a5e729b0038593866 (R-363): the Community review session outcome reports `skippedCount` beside the session, the count of records hidden above the caller's unlock; community contract 1.2.0 adds the field, its values `partiallyApplied`, `ever-accepted` and `above-unlock`, and a new fixture digest; the contract review-additions suite runs as an integration test, and the shared contract ShapeValidator is in Mootx01TestSupport. Rust owes the Community contract 1.2.0 (MOOTX01_CLI_SPEC D-23). Doc-Level minor.

## 12.0.0 -- 2026-11-21

- 2026-11-20 — agent-ac4548b1bd1aa25db (no K or R id): the resident gate liveness exit writes its fatal line, last-exit report and marker-removal failures through a write that sets SIGPIPE off for its descriptor, so a closed stderr or stdout is dropped or throws instead of killing the process; the exit still removes its markers and exits 75. A subprocess test runs the contract host's gate-liveness probe with stderr closed and checks the report line, the removed marker and exit 75. The contract tests locate the contract host through one shared helper. The interface names the probe's marker variable, says a failed stderr write is logged to stderr only when stderr is open, and states the no-SIGPIPE rule.
- 2026-11-20 — agent-a3a31ef0c39a9f464 (no K or R id): the upgrade keeps allow grants. The permission migration moves only entries in ask and never tightens an allow grant or loosens a deny. Before binaries are placed, the upgrade stops the resident daemon, the daemon provider bundle when it is enabled, and the management console, and restarts them after convergence whatever the outcome; a refused stop places nothing. The convergence child is told that the parent holds the agents, and the resident check names why no resident serves the estate. The ssc-facts step records its unfinished work in the estate's upgrade-owed.json, so a killed upgrade resumes the keyword rebuild and the basis retrain on the next run. Swift only: the Rust port has no twin yet, and the two ports differ until it lands.

## 13.0.0 -- 2026-11-22

- 2026-11-21 — agent-ac32d2fa1453d08de (mootx01): the contract-test host reads its test root and its gate-liveness marker only in a debug build; a release build of it exits 1 at start, before reading any environment variable, so the host cannot take a first-party root in a release build. The contract tests run the debug build. No change to the production daemon.
- 2026-11-21 — agent-aee76890d81937191 (mootx01, the Rust community daemon in the Rust-half set R-364; S-529, S-531, S-547, S-595, S-563, S-558, R-14): the Rust daemon serves the community half behind the amk-community-hook feature: the estate lifecycle and contract identity, the review family, the LAN tools with the capture-ledger counts, the Obsidian coordinator and its six tools, the transfer tools and their job sidecar, and the manager lane (the SCRAM gate, the setup-control port with its challenge file, the loopback HTTP side and its listener). `serve` starts the manager lane and, off the Mac, the setup-control port. The Rust manager lane's notification and invalid-params answers match Swift's. The manager-lane setup prints the Swift failure line on a start error. Tests that touch real files, sockets or threads move to the integration group.

## 14.0.0 -- 2026-11-28

- 2026-11-22 — mkvyouurzpsmxllmxmovuoktqxqpopkz (mootx01, set contract-moves; v5.4 carries mount-dup, ff4, ff5, dead-stub, slow29): the contract tests are split into unit, integration and validation targets over one shared support target, and the contract root is found from the test products; serve skips a mount that repeats a served estate's directory or database file before its open; the upgrade step-result and real-entry tests are split without losing a test; the empty stub tests are removed; the large-archive pipe test moves to integration; the CLI interface gains its public copy.
- mkmvkxplmklzoqxxpvlylrwyxwyrwuss: mootx01: the drain prints the basis retrain's real outcome and skips the pay on a refused enqueue (both ports); the manager lane writes every admitted answer under a per-listener deadline (default 15 s); the export job refuses a granted directory that is gone or a symlink; the Rust resident serve exits 75 on gate liveness; real-process and real-SQLite tests move to integration targets, with one shared fixture file per helper; the schema step proves audit chronology on the real step; the CLI interface and its public twin follow, with comment and cite fixes.
- yunqzzztuqxrytxvkzxtzlwstnwxoswn: mootx01: the manager lane refuses malformed request heads; dream exits 1 on a refused duty; GLK errors print their description in Rust drain warnings; the allow-tier comment drops the grant floor
- zszxumqkloyyqyylrlsloyrlopnlpyqt: mootx01: the manager lane closes a request with an invalid or differing Content-Length unanswered; the registry-open comment names LocusKit's Storage error
- nmrouxxznxlxmopuunornurqktmttkvu: mootx01: rename training_id to weights_id (Swift, Rust, INSTALLER_INTERFACE)
- vnuzxkkwkywsoppkrqkonpxqpytpnpms: mootx01: governor-mountskip wave: mount posture and skip reporting in both ports, served-estate identity, honest upgrade convergence in Rust, upgrade debt record, Rust provider digest and dream refusal line, grapheme-safe cuts, Windows owner-only builder, mount duplicate twins, platform-log files split out, contract lines re-anchored; bound LAN connection read and write deadlines (denial of service), Swift only: the Rust port has no LAN listener.
- oyslstmqrnvysrpqwtpxrrkpuyyrvpun: mootx01: community transfer contract 1.3.0 (destination-exists), Windows owner-only OS codes, installer tar listing drain priority and large-archive hang guard, drain owed sweep under the one-hour wait cap, follow-ups to the previous review
- xoqswpuvkrxozxmkxmkvlmpxrxwtsyrq: mootx01: combined-amk-1126 (cli-amk-cites, manager-lane-carry, dream-refusal-typed-adopt, format-refusal-comment, manager-lane-unavailable-line, runtime-cites-set-tree). The per-commit Doc-Level trailers (patch, minor) are superseded by this one.
- xyxvlysvoupkvnkqtyxzowmmoynkqowv: mootx01: Rust manager lane takes AriaMcpKit ManagerLaneCapability (set rust-manager-session). serve hands its one capability to start_served_manager_lane; AriaLaneDispatch builds AuthenticatedLane::manager_session(&capability). INTERFACE doc lines made true. Doc-Level: docs/reference/MOOTX01_CLI_INTERFACE.md patch
- ksyrvxqyvqmswpvnrvkmsunsuunstoru: mootx01: build and test the amk-community-hook code in the zone's Rust runs
- nmpsuqzkppxursnxrtklymxqmmuvyktn: mootx01: every Rust cfg feature arm in a zone test set; the Swift lattice scorer classifies through the slot it installs into, with its four-check twin
- upwqlunpqxzpotyzvusslylyxvqvsytr: mootx01: the resident daemon refuses a frozen posture before it binds or opens (ARIA_MCP_SPEC 7.3; FIX-FORWARD tznkpqno#1, sev 1); install reuse opens the estate through PersistenceKit in both ports
- xsoossqlyvovkrqrustrnmvlwlpxqprl: mootx01: serve and the resident daemon print AriaMcpKit's shared frozen-with-HTTP refusal line; serve's text is unchanged and the daemon names itself (mootx01-daemon resident)

## 15.0.0 -- 2026-11-29

- xstymylqkqousvlnunzvkuvrqklznopm: mootx01: set rc-arctic-r2

## 16.0.0 -- 2026-11-29

- okquxyzkouumpnqumzwqywrmzsxqpusl: orc: rc-arctic-r2 docs, second part. MOOTX01_CLI_SPEC § 5.24 client permission tiers with ADR 0001 and the install sentence, the NuExtract-not-shipped line and the § 1 model notices line; INSTALLER_INTERFACE:1577 corrected; ROADMAP NuExtract entry; public twins regenerated.

## 16.1.0 -- 2026-11-30

- yustlwstlptxpuynvlpxvkmwqknrkolr: mootx01: fact extraction off in the shipped build

## 16.2.0 -- 2026-11-30

- qvuovqlqlsouvozrmoqkqqouzxrkwlos: mootx01: install and upgrade find the model notices beside the real binary when launched through a symlink. Both ports resolve symlinks before looking for the payload beside the binary (Swift realpath, Rust canonicalize; the path as given when it does not exist), so a run through the ~/.local/bin/mootx01 link finds bin/share/mootx01/models beside the placed binary. Install accepts PATH links the .pkg postinstall already placed, pinned in both ports. Model-notices headers say where the .pkg carries the notices. INSTALLER_INTERFACE says symlinks are resolved first. CLI interface and Rust drain comments describe the Rust fact-extraction notice paths as implemented.

## 17.0.0 -- 2026-12-09

- qltuytrmkltqrmsnowmtquzlrykvxxus: land qltuytrmkltqrmsnowmtquzlrykvxxus (zone/orc)
- vpqopxouqmtwkopnowtqsuuzxqzoxnnu: land vpqopxouqmtwkopnowtqsuuzxqzoxnnu (zone/mootx01)
- ymoxnrnlmrstztuzsnnoqppruxmvlzls: land ymoxnrnlmrstztuzsnnoqppruxmvlzls (zone/mootx01)
- qsqtsszvwzzoxuzszounsnrxyulwupkn: land qsqtsszvwzzoxuzszounsnrxyulwupkn (zone/mootx01)

## 18.0.0 -- 2026-12-09

- lxrmnooyvpsokqnktuzoyvopzulwksxm: land lxrmnooyvpsokqnktuzoyvopzulwksxm (mootx01)

## 19.0.0 -- 2026-12-11

- vpnpmmqvyylxnpxsmnxkqpuykpxmytlt: mootx01: callers pass their own instant to GeniusLocusKit and LocusKit (GENIUSLOCUSKIT_SPEC I-8 stage 2; Orc #61546, #61566, #61820). mx-glk-now-stage2: Rust fact_source_regrade_repair_step_tests.rs:33 moves to GLK mutate_at at 1_790_000_000_000. Twelve Swift test calls to LocusKit Estate.mutate pass now: testNow: CommunityReviewTests+DuplicatePartialResolution:35-37, +DuplicateResolution:83-85, +UnlockGrant:92, +UnlockResolution:27,:59, +UnlockRestricted:29, +UnlockSessions:104, and Integration CommunityReviewUnlockVisibilityIntegrationTests:28. mootx01-glk-now-stage2b: the community transfer reads the clock once per call at the dispatch boundary (CommunityContractDispatch+Transfer.swift), as Review and Capture do. It passes now: through importPlan, importExecute, exportScopes, exportPlan and exportExecute into occupiedLineageSet(now:) and every kit.recall(_:_:now:). Transfer integration tests pass a fixed instant (transferDrawerCaptureInstant where they capture at it, else testNow). Rust drain run_with.rs:133 polls drain_statuses_at at the drain's start instant. No mootx01 call reaches a clockless GLK form that has a now or _at twin. Doc-Level: none. FIX-FORWARD: apps/mootx01/rust/src/commands/upgrade/fact_source_regrade_repair_step_tests.rs:33 (sev 2): the mutate is stamped 1_790_000_000_000, before the capture's store-clock audit event (:121-123), so the fixture trail sorts mutate before capture. The test still takes the read-the-source-today branch. Pass an instant after the capture's stamp, or assert source_access_at is None. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+Classification.swift:90 (low): JsonSeedFile.parse(..., now: Date()) reads the clock inside a transfer helper. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+PlanToken.swift:39 (low): fmt.string(from: Date()) reads the clock inside a transfer helper. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+ImportJob.swift:46 (low): the job body passes now: Date() to VaultBridge, a second clock read after importExecute holds the dispatch instant; pass the execute's now into the job start. FIX-FORWARD: apps/mootx01/Sources/MootCommunityDaemon/CommunityTransferCoordinator+ExportJob.swift:71 (low): the same for exportExecute. FIX-FORWARD: docs/reference/MOOTX01_CLI_SPEC.md:925 (low, designer): the list of drain start-instant users leaves out the encode-status poll (Doc-Level: patch). FIX-FORWARD: packages/kits/GeniusLocusKit/rust/src/coordinator/drain_statuses.rs:6-8 (low, GeniusLocusKit): the comment still names mootx01 as a clockless caller; it is AriaMcpKit only now. FIX-FORWARD: apps/mootx01/Sources/mootx01/Commands/DrainCommand+settle.swift:142 (low, boundary, GeniusLocusKit): Swift kit.drainStatuses(handle) has no instant form, so the Swift and Rust polls take their ages at different instants; GLK adds drainStatuses(_:now:). FIX-FORWARD: apps/mootx01/rust/src/community/glk_transfer_estate.rs:58 (low, parity): the Rust transfer adapter reads (self.clock)() per recall, so one Rust transfer uses several instants where Swift uses one.

## 20.0.0 -- 2026-12-11

- ympkzrwszpyymykmmxlvwzytpsqnuloz: mootx01: mx-now-fixforward (Orc #61958). These are the FIX-FORWARD lines from squash vpnpmmqv (5191ba0a73). - Swift drain settle's encode-queue poll calls kit.drainStatuses(handle, now:) at the drain's start instant, matching Rust run_with.rs:133. The wait's deadline stays on the wall clock. - The Swift community transfer helpers and job bodies take the dispatch instant: classifyImportFile(at:occupied:now:), isoNow(_:), runImportJob(..., now:) and runExportJob(..., now:). - Rust community transfer: each endpoint reads the clock once and threads it through CommunityTransferEstate::occupied_lineage_ids(now_ms)/scope_sensitivities(scope, now_ms), fresh_plan, GlkTransferEstate's recalls and the job bodies. GlkTransferEstate holds no clock (new(served)). - Rust fact_source_regrade_repair_step_tests asserts source_access_at is None before the step, which makes the read-the-source-today branch explicit. No test watches the instant: Swift has no seam, so one instant per transfer rests on review in both ports. MOOTX01_CLI_INTERFACE wording (:2064-2066, :2095, :2209-2210) is with Orc-Moot as old/new. Doc-Level: none here. FIX-FORWARD: packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/GeniusLocusKit+drainStatusesClockless.swift:10-13 (low, GeniusLocusKit): the comment still names the mootx01 drain command as a clockless caller; the remaining callers are AriaMcpKit diagnostics and VaultKit tests.

## 21.0.0 -- 2026-12-14

- uuqmontmtwwyuvmuqsrlkypmzyuuttyt: land uuqmontmtwwyuvmuqsrlkypmzyuuttyt (mootx01)
- tytunxmwyomkzoqopnkqkqrwwllszynz: mootx01: (1) the upgrade's ONNX Runtime placement checks the archive lib/ before writing anything: a lib/ that is a link, and any link whose target is rooted, drive-prefixed, holds a newline, climbs above lib/ or resolves to a directory, refuses the whole placement; dangling in-tree links are kept; ort_library is set only when the placed library resolves inside lib/ (Rust). (2) The Rust integration tests open SQLite only through persistence_kit::sqlite_open_v2 (adopt_reused_estate, serve_mounts_held support). (3) SetNonBlockingTests move unchanged to a new MootDaemonProviderIntegrationTests target in Package.swift and Package.community.swift. Doc-Level: docs/reference/ONNXRUNTIMELIB_SPEC.md minor (wording in the docs pass).
- xnkokvpnyxxwxwyssvqtuxyymkyqzqnz: mootx01 docs pass for serve-through and pvv-type-only (docs only): MOOTX01_CLI_SPEC new 5.25 stdio proxy and manager-lane contract (reply written as its encoded bytes, doubles %.17g, SERVINGLIB_SPEC 4 item 1); MOOTX01_CLI_INTERFACE proxy row, loopback Host grammar now ServingLib's, 6.4 vector types are ServingLib's with mootx01's +Current and +Legacy extensions, manager-lane lines after mx-lane-rpc-encoded; INSTALLER_INTERFACE proxy helpers and verdict are ServingLib's; AGENTS.md proxy row. Public twins regenerated. Doc-Level: MOOTX01_CLI_SPEC minor; MOOTX01_CLI_INTERFACE major; INSTALLER_INTERFACE major
- wkxuxrxtsrzskzzoutmkkwuknvuyqomx: land wkxuxrxtsrzskzzoutmkkwuknvuyqomx (mootx01)
- yspmktlsmuvsvtonvovkuptrszlqpoms: land yspmktlsmuvsvtonvovkuptrszlqpoms (orc)
- pwqwqvnvxptpqqkvtzowonxwwnxtsyys: orc: Core AI compile signs read in the child's own process (ADR 0060) and the GLK serve line names its unit and provider (ADR 0061); a missing or purged compiled entry is compiled ahead, never loaded again in a request, and the purge clear goes through AIModelCache.deleteEntries (ADR 0062, 0063); Windows installs over an earlier LOCALAPPDATA Programs install move PATH, keep the old files and print one line, and upgrade re-points tasks, client entries and ort_library (ADR 0064); ONNXRUNTIMELIB 7/8 carry the Windows ML catalog provider choices (ADR 0065). Root install.ps1 refuses an archive missing mootx01.exe, mootai.exe or DirectML.dll before placing anything and checks mootai.exe's signature up front (fixes yspmktls#1), and takes an earlier LOCALAPPDATA Programs mootx01 off the user and session PATH with the removable-folders line. install.ps1 not run here (no pwsh); its PowerShell 5.1 parse and install cases go to gammaAI through creator (rule 18).
- wryyorvpwnmpnlrmrouvwmrzumypskym: land wryyorvpwnmpnlrmrouvwmrzumypskym (mootx01)
- upvypwnttlstzswrnvkmoumzurstusoy: land upvypwnttlstzswrnvkmoumzurstusoy (orc)
- nqrmxosmnrutnnkxtlpryqwrmoqsqkzu: orc: spec and ADRs for the ONNX provider lists and the Windows installers. ADR 0074: each list of a rung starts a fresh session with the caller's settings, and a build or configure failure is that list's error (ONNXRUNTIMELIB_SPEC 8). ADR 0075: a placement record names the unit and carries no provider list name. FACTEXTRACTIONKIT: J-v23's ONNX form needs no vitisai block. MODELRUNTIMEKIT_SPEC: mootai compile usage as mx-install-compile built it, and the mootai status line (ADR 0056 built: a load ends only on its answer or the child's exit). ARIA_MCP_SPEC 6.4: a synthesized reply carries the request's id and a relayed body is written as sent (ADR 0068); ADR 0076. INSTALLER_INTERFACE: both PowerShell installers stop running services before they place binaries.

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

## 22.0.2 -- 2026-12-16

- nzmnxokomlrrsswzokpunlpxpuovzvpp: land nzmnxokomlrrsswzokpunlpxpuovzvpp (orc)

## 22.0.3 -- 2026-12-16

- toovylmuqmkqvvxnymvvmnnxxxxmqprm: land toovylmuqmkqvvxnymvvmnnxxxxmqprm (orc)

## 22.0.4 -- 2026-12-16

- uszmymrykmnytzxsznlnslouotkmyszp: orc: ADR 0113 uninstall picker pre-check, ADR 0114 Rust ONNX finder/judge with no runtime reads unavailableBackend (MRK SPEC), ADR 0115 upgrade PATH kind warning (INSTALLER_INTERFACE), FEK SPEC Tiny extractor compile status, ARIA_MCP_INTERFACE result keys in UTF-8 byte order both ports

## 23.0.0 -- 2026-12-16

- mxzntoosyprqylvllxskkzlvuwnwqzzk: land mxzntoosyprqylvllxskkzlvuwnwqzzk (orc)
- yruynntvqovqoqtpwwltttykqqlvvrzq: land yruynntvqovqoqtpwwltttykqqlvvrzq (mootx01)

## 23.0.1 -- 2026-12-16

- tsvvmkotuqyvwqmqwykrxxpypqrvsyur: land tsvvmkotuqyvwqmqwykrxxpypqrvsyur (orc)

## 24.0.0 -- 2026-12-16

- mnvvnsppsmwswnyqyouozvwklulzsmrl: mootx01: Kong's qzptrpqt fix-forwards (agent picker parity, compile tests, uninstall and upgrade tree), candle feature drop, interface docs

## 24.1.0 -- 2026-12-16

- soyopuqtlxmxypwtqutvozuxtvumxxrm: land soyopuqtlxmxypwtqutvozuxtvumxxrm (orc)

## 24.2.0 -- 2026-12-16

- nrystqxrqzksvvxrwkqoktvsvoxzlrpw: docs: INSTALLER_INTERFACE AgentPicker: a failed read at the numbered prompt confirms the current selection, as EOF does, and a byte that is not UTF-8 is read as U+FFFD and never ends the prompt (ADR 0121); a Rust Status line marks prompt_select until mootx01 changes it; the Swift fallback Status line is out, Swift is the toggle loop on develop (fixes soyopuqt#1). Doc-Level: minor

## 24.3.0 -- 2026-12-16

- znvnxsswvpxutlmukpusxvnprnluvton: land znvnxsswvpxutlmukpusxvnprnluvton (orc)

## 24.4.0 -- 2026-12-16

- zyytxquqwtyqkslozvmxuvyqouxyksvt: land zyytxquqwtyqkslozvmxuvyqouxyksvt (mootx01)

## 24.4.1 -- 2026-12-16

- vuxzvzoywlnmyvknlqopskorowqyrnpv: land vuxzvzoywlnmyvknlqopskorowqyrnpv (orc)

## 24.5.0 -- 2026-12-16

- mtunlltuqwzuylnvtnxkntxxwwrwqxlp: mootx01: harness-memory parity fix-forwards (no-restore order, sweep text, strict disable settings, reader rows)

## 24.5.1 -- 2026-12-16

- rswvtsknnxtnuznqupmqvzpxsyzottuv: docs: designer specs after LatticeLib nsokmrop and for harness-memory enable and settings backup. MODELRUNTIMEKIT_SPEC: the lattice classifier reads its rungs' compiled entries through onnx_compiled_entry like every other Rust ONNX loader; its no-entry Status line goes. INSTALLER_INTERFACE: enable harness-memory runs the same five steps every time in both ports (a settings file that is not JSON stops it before the question with exit 1, a declined Proceed? prints Cancelled — no changes made. and exits 0, the ingest sweep runs on every enable and --ingest-all drops only its per-project questions), Status for Rust's already-enabled stop and Swift's Aborted. and lenient read (ADR 0133). A command that changes settings.json first copies it as settings.json.mootx01-bak-YYYYMMDD-HHMMSS (UTC) in both ports; no change, no write and no copy; an existing copy is kept; a failed copy stops the command before the change; Status for the port gaps (ADR 0134). Doc-Level: minor

## 24.5.2 -- 2026-12-16

- kynxtvnsotzotqslowkntkwknpwtvqtp: docs: designer specs after set main-hash-size and mootx01 mtunlltu, and the client-config backup rule. INSTALLER_INTERFACE: backupExisting copies to <name>.bak-YYYYMMDD-HHMMSS in UTC in both ports, keeps a copy already there and fails the call before the write when the copy fails, Status for the port gaps (ADR 0135); --no-restore answers the offer before the daemon in both ports so its Rust Status goes, restoreMemories takes yes:, Swift SweepStep and HarnessMemorySettingsParseError rows with their Rust twins, disable harness-memory refuses a settings file that is not JSON with exit 1 in both ports, Status for the false Rust --yes advice on that line. MODELRUNTIMEKIT_SPEC: rung_unit is the providers crate's public unit mapping, Status for the FEK and CorpusKit copies; refusal_clear_ending builds the refusal ending, CorpusKit included; ONNXRUNTIMELIB_SPEC § 8 and the FEK compile-ahead Status name onnx_compiled_entry, and an unlistable plan folder naming the graph makes the entry unreadable (ADR 0136). Doc-Level: minor

## 24.5.3 -- 2026-12-16

- kptusyukxrmyqqwokquxklzowsnlsrpl: docs: designer specs. MODELRUNTIMEKIT_SPEC: Swift ModelComputeLadder.NoRung is the no-rung failure of an uncaptured walk that tried no rung; a pinned compile that lands is recorded on the pinned unit (ADR 0137). INSTALLER_INTERFACE: enable sets autoMemoryEnabled false, disable and uninstall remove it only when false; uninstall runs its harness-memory step after the estate check and Codex restore and before any unwiring, and its failure stops the uninstall; Status for the port gaps (ADR 0138). Doc-Level: minor

## 25.0.0 -- 2026-12-16

- wwpnxmzvkwwlontozyqzqunqqtovqkwr: land wwpnxmzvkwwlontozyqzqunqqtovqkwr (mootx01)

## 25.0.1 -- 2026-12-17

- xltnkvxuwksxxwytrxlxttoxmmwuynqw: docs: designer specs after set walk-entry-at-use and mootx01 wwpnxmzv. INSTALLER_INTERFACE matches the harness-memory enable, disable, uninstall and backups (ADR 0143, 0144); harness restore treats a slug or name as one path segment on every OS, skipping backslash and colon names in both ports, and a failed estate listing prints its reason (ADR 0146, 0148). CORPUSKIT_SPEC and CORPUSKIT_INTERFACE skip and no-rung wording; MODELRUNTIMEKIT_SPEC and FACTEXTRACTIONKIT_SPEC ADR 0142 Status out; the Rust Tiny no-rung walk and an ONNX Runtime that does not initialize answer the host Failed with their reasons through one ModelRuntimeKit mapping (ADR 0145, 0147). Doc-Level: major

## 26.0.0 -- 2026-12-17

- xwnluruuzrzorvkwyutxuxmkltwkppkn: mootx01: harness-memory fix-forwards from wwpnxmzv, both ports (INSTALLER_INTERFACE ADR 0143, ADR 0146)

## 26.0.1 -- 2026-12-17

- smwlyyyxkuqxzotppvpoupyqznxnzyyv: docs: the spec follows the code just landed. The Core AI cache folder is the bundle identifier, else the process name (CoreAICompiledCache.cacheFolderName; MODELRUNTIMEKIT_SPEC, INSTALLER_INTERFACE install clear and load sentinel; ADR 0150). The worker program Tiny loader gives a no-rung walk Failed with its reasons and registers through mootai_wire::walk_backend_loader, so a runtime that does not start keeps its status (MODELRUNTIMEKIT_SPEC, FACTEXTRACTIONKIT_SPEC; ADR 0151). The ONNX Tiny geometry check, the whole load check, is an asset failure, built (ADR 0149 Status). Loaders that name the rung by ModelComputeUnit take its directory through unit_cache_dir_from_default. INSTALLER_INTERFACE harness-memory rows follow the strict settings read, the hook-path directory stop and the step callback, and ingest matches a restored file estate row by its exact location string (ADR 0152). Doc-Level: minor

## 26.0.2 -- 2026-12-17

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
