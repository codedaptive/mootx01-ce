---
title: mootx01 CLI and Daemons Specification
version: 30.0.0
status: active
date: 2026-12-28
description: Behavioural contract of the mootx01 product package (apps/mootx01) in Swift and Rust, covering the mootx01 command line, the single-writer rule, frozen serving, offline migrations, the signed provider's activation order and descriptor custody, the resident composition, the edition switch and cross-port parity.
spec_type: app
package: mootx01
languages: [swift, rust]
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOTX01_CLI_INTERFACE.md           # the command and API surface this spec contracts
  - docs/reference/INSTALLER_INTERFACE.md             # install, uninstall, upgrade, enable, disable, db, models, preference; MootInstallerCore
  - docs/reference/MODELRUNTIMEKIT_SPEC.md            # mootai (MootAIProgram), the mootai child
  - docs/reference/FACTEXTRACTIONKIT_INTERFACE.md     # MootFactExtractorActivation
  - docs/reference/ARIA_MCP_SPEC.md                   # the server the CLI hosts; the first-party descriptor wire
  - docs/reference/GENIUSLOCUSKIT_SPEC.md             # the estate catalog, open posture and migration catalog
  - docs/reference/MOOTPRODUCTIDENTITY_SPEC.md        # every product string this package uses
---

# mootx01 CLI and Daemons Specification

This document carries the package's documentation version: one number shared
by this SPEC and the companion `MOOTX01_CLI_INTERFACE.md`, which change
together. The number continues the documentation line of this application;
the package manifests do not carry it.

Source of truth:

- Swift: `apps/mootx01/Sources/` (targets `mootx01`, `mootx01-daemon`,
  `mootx01-daemon-contract-host`, `mootai`, `MootDaemonProvider`,
  `MootCommunityDaemon`, `MootDaemonFederation`, `MootProductDock`,
  `MootInstallerCore`, `MootEstateOpen`, `MootAIProgram`,
  `MootFactExtractorActivation`)
- Rust: `apps/mootx01/rust/src/` (crate `mootx01-cli`)
- Tests: `apps/mootx01/Tests/`, `apps/mootx01/rust/tests/` and the unit tests
  inside `rust/src/`
- Fixtures: `apps/mootx01/Tests/Fixtures/`, `apps/mootx01/testdata/`

Written from the code of both ports. Line references are anchored to those
files as of 2026-10-14; § 5.14, § 5.20, § 10.1 D-18 and § 10.3 were
re-pinned on 2026-10-20. On 2026-10-22, the anchors of both ports in § 5.16
and § 5.19, the Rust `db.rs` and `install.rs` anchors in §§ 5.9, 5.14, 5.15,
5.20 and § 10.1 D-18, the `DbCommand.swift` anchors in §§ 5.9, 5.14, 5.20 and
§ 10.1, and the Rust `upgrade.rs` anchors in §§ 5.3, 5.5 and 5.20 were re-pinned;
§ 10.1 D-18's Swift install replace-list anchors were rechecked without change.
On 2026-10-26, the anchors in §§ 5.5, 5.16, 5.19 and 10.1 (D-5) were re-pinned to the current code.
On 2026-10-28, the `ServeCommand.swift` anchors in §§ 5.3, 5.4, 5.5, 5.9, 5.14, 5.17 and 10.1 (D-7, D-9, D-10)
were re-pinned after the serve format-stamp change (R-287 item 3), and again, with § 4 (I-2) and the
`ServeMounts.swift` anchors in § 5.17, after the mount stamp pre-check.
On 2026-10-29 (4.0.0), the `UpgradeCommand.swift`, `ResidentDaemonQuiesce.swift`, `FlatLayoutStep.swift`,
`upgrade.rs` and upgrade test-file anchors in §§ 5.3, 5.5, 5.16, 5.19 and 5.20 were re-pinned to the current code.
Active `cli.rs` and `mootai.rs` references were also re-pinned to the working
tree as of 2026-10-22 (including the preference option-order fix and the stress
rewrite from cli-option-syntax); anchors quoted in earlier changelog entries remain
historical.

## § 1: What this package is

`apps/mootx01` is the product application. It ships:

- **the `mootx01` command line**, in both ports: the ARIA MCP server (`serve`),
  its stdio bridge (`proxy`), the installer and upgrader, estate management,
  settings commands, one-shot query paths (`query`, `botlink`) and the
  background finishers (`drain`, `dream`, `reindex`);
- **the signed resident daemon** (`mootx01-daemon`), Swift only: a thin shell
  over the provider substrate `MootDaemonProvider` and the resident composition
  `MootCommunityDaemon`, packaged as a signed app-like bundle on macOS;
- **the contract-test host** (`mootx01-daemon-contract-host`), Swift only; it takes its root only in a debug build, and a release build exits 1;
- **the model worker program** (`mootai`), both ports, specified in
  MODELRUNTIMEKIT_SPEC (§ The model worker program, § The mootai child).

`mootai` is the only model child either port starts. A product process
(`mootx01`, `mootx01-daemon`) runs every hosted Core AI package, the span
encoders and pair scorer of its encoder lanes (MODELRUNTIMEKIT_SPEC § The mootai
child, The product's encoders; ADR 0157) and the NuExtract Tiny, when one is
installed or configured, in `mootai serve` children, one for each model
(ADR 0054), started from the `mootai` installed beside the running executable. The
required model set does not carry NuExtract; when none is configured or
installed, the absence is logged and fact extraction stays off. When `drain` has
no `mootai` it can start (no regular file with an exec bit, symlinks followed, beside its executable, or the executable's path
cannot be resolved), what runs in the child stays off or owed for a later run
that has one: recall compression, whichever LLMLingua export is configured (both
load in the child; ADR 0155), the lattice-score lane, the span-encode and
fact-vector lanes, whose encoder runs in the child (ADR 0157), and, with NuExtract
selected, the fact-extraction lane. What the process runs itself goes on:
Swift's in-process Apple extractor (`factExtractor` `.apple`) still extracts
facts. Status: Swift still loads LLMLingua's w8a16 export in its own process, so
with that export configured it still compresses (MODELRUNTIMEKIT_SPEC § The
mootai child, No LLMLingua load in a product process). Status: both ports still
build the encoders in process, so with no `mootai` `drain` still encodes spans
and fact vectors, and its line names neither lane. In both ports `drain` prints one stderr line
naming only what stays off and owed, for example `mootx01 drain: no mootai
beside the current executable; the lattice-score and fact-extraction lanes stay
owed` (the cause is `could not resolve the current executable` when the path
cannot be resolved). It reports no settle error for those lanes and goes on with
the rest of the drain. With the estate's `fact_extraction` preference on and no
extractor, the drain's fact step still prints its no-extractor notice
(ARIA_MCP_SPEC § 8.5.3) beside that line. In Swift, `ProcessModelRuntime.installMootAIChild(settingsDirectory:executableURL:into:)`
installs it into the process-wide slot (`MootAIChildSlot`,
`ProcessModelRuntime.mootaiChild`), configured by
`mootAIChildConfiguration(settings:executableURL:)` from
`InstalledShare.mootaiExecutable` and the settings `mootai.idle_seconds` and
`mootai.maximum_requests` (no setting bounds a model load; ADR 0056); the provider id
stays `apple-coreai-nuextract-worker` with host policy `.worker`. In Rust,
AriaMcpKit's `configure_mootai_child_from_settings` builds it. The Rust `mootai serve` records the ONNX Runtime library path
`recall_compression.ort_library` from the product configuration directory before
it builds its host or answers a frame (`record_onnx_runtime_then_serve`, through
AriaMcpKit's `configure_onnx_runtime_from_settings` with no estate directory), whichever
estate its parent serves, so a model the child loads on ONNX Runtime finds the library
without `ORT_DYLIB_PATH`. With no setting it records nothing and a load fails
`NoLibraryPath`. For a registered estate that directory is the estate's settings
directory; a transient estate's own directory, which the parent's host reads, is never
read by the child, so a library named only there does not reach it. A Swift
product process loads no LLMLingua export itself and keeps no load sentinel
(ADR 0155). Status: it still loads the w8a16 export, bracketed by
`CoreAILoadGuard` (`ProcessModelRuntime.loadGuard`, over `CoreAILoadSentinel`;
INSTALLER_INTERFACE § Model packages). MootProductIdentity's
`fact_extraction_worker_executable` setting (`fact_extraction.worker_executable`)
has no reader in `apps/mootx01`.

The Swift Tiny's package descriptor lists its model files and `tokenizer.json`,
and the export receipt when the file is present. Its package id is derived from that list, so the
package id at 2.59.0 differs from the id an earlier build derived, once: every
estate re-extracts with the Tiny once after the upgrade.

The Rust Tiny's package id is ModelRuntimeKit's canonical derived package id
(`derived_package_id`). It differs from the id earlier Rust builds derived, so a
Rust estate that has run extraction re-extracts with the Tiny once after the
upgrade that brings it. No carry-over maps the old id to the new one. The finders
router's `finders-tiny:<sha256>` id is built from the canonical member package ids,
so it changes with them, once, and is never kept in its old form. The new
execution identity changes the host recipe id, and the first activation is a
recipe switch that re-extracts each source once (GENIUSLOCUSKIT_SPEC, host recipe
ID); no upgrade step runs. Extraction runs only in an estate that opted in
(GENIUSLOCUSKIT_SPEC § FACT_EXTRACTION_DUTY, the gate), so an estate that never
opted in has nothing to re-extract (ADR 0242).

`mootx01 install` and `mootx01 upgrade` place `THIRD_PARTY_MODEL_NOTICES.txt`
beside the required models in the installed share's models directory, copied
from the release payload. When no payload carries it (the per-model release
assets do not), they print a warning and the required-model step's result is
unchanged (INSTALLER_INTERFACE § Required models). They also place
`models.json` at `<install dir>/../share/mootx01/models.json` from the same
payload, replacing an earlier copy.

On Linux and Windows the Rust `mootx01` is the whole product and the resident
is `mootx01 serve --http`. On macOS the Swift binary carries both the stdio
server and the HTTP resident, and the signed bundle is the provider that owns
the authenticated first-party descriptor.

## § 2: Scope

This specification defines: invocation and implicit routing (§ 5.1); exit
codes and version output (§ 5.2); the single-writer rule (§ 5.3); frozen
serving (§ 5.4); offline migrations (§ 5.5); provider activation (§ 5.6);
descriptor publication and generations (§ 5.7); the production composition
(§ 5.8) and estate open order (§ 5.9); the absence of environment bypasses of activation, the lock and custody in production
binaries (§ 5.10); the edition switch (§ 5.11); federation sync ordering
(§ 5.12); the daemon shell modes (§ 5.13); estate deletion and its owner
authentication (§ 5.14); the tier passwords and their setter (§ 5.15); an empty or absent
estate file (§ 5.16); declared long-option syntax for `mootx01` and `mootai` (§ 5.22);
conformance (§ 7) and the known defects (§ 10).

It does not restate the behaviour of `install`, `uninstall`, `upgrade` step
lists, `enable`, `disable`, `db`, `models` or `preference`: INSTALLER_INTERFACE
owns those contracts. It does not restate the ARIA tool surface (ARIA_MCP_SPEC)
or the model worker protocol (FACTEXTRACTIONKIT_SPEC, MODELRUNTIMEKIT_SPEC).

## § 3: Position in the kit family

The package is the top of the topology: it composes AriaMcpKit (server,
dispatcher, resident loop), GeniusLocusKit and its migrations, LocusKit,
PersistenceKit, SynapseKit, CorpusKit, NeuronKit, QueueKit, VaultKit,
FactExtractionKit, ModelRuntimeKit, EstateEncryption, ContextDistillLib,
LoopbackHTTP, SubstrateKernel, SubstrateTypes and MootProductIdentity, and in
Pro/Enterprise builds ConvergenceKit and MootFoundationModelsKit. Nothing
depends on it except the Apple app project, which links `MootDaemonProvider`,
`MootCommunityDaemon`, `MootDaemonFederation` and `MootInstallerCore`.

Every estate open goes through the catalog (`EstateOpen.catalog(selecting:)`
in Swift, `core::estate_open` in Rust); no command computes an estate path.

## § 4: Invariants

- **I-1 One writer per estate.** An estate on disk is written by at most one
  resident; an stdio `serve` that finds a live resident for the same estate
  forwards to it instead of opening a second writer (§ 5.3).
- **I-2 Frozen is side-effect free.** A frozen serve runs no background
  worker, records no trace or reward mark, refuses mutating tools, never
  forwards to a live resident and never runs over HTTP (§ 5.4).
- **I-3 Migrations are offline.** A historical estate format is migrated only
  by `mootx01 upgrade`; every other opener refuses it (§ 5.5). In Swift the
  `serve` check of an existing estate's format stamp runs before any estate
  write, with the qualifications in § 5.3 and § 5.5.
- **I-4 Nothing before the lock.** Provider activation performs no side
  effect before the exclusive provider lock; a race loser makes zero Keychain,
  estate, bind or publish calls (§ 5.6).
- **I-5 One root, minted once.** The installation root is minted only on
  genuine Keychain absence, by an eligible process holding the production
  lock; every other Keychain fault is fatal (§ 5.6).
- **I-6 Generations never move backwards.** Credential, provider and
  descriptor generations are durable, checksummed and monotonic, and travel as
  decimal strings (§ 5.7).
- **I-7 A descriptor is a proven claim.** It is published only after lock,
  estate, bind and authenticator readiness are proven, and removed only by the
  instance and generation that published it (§ 5.7).
- **I-8 No bypass in production.** No production binary carries an
  environment path that skips activation, the lock or Keychain custody (§ 5.10).
- **I-9 Edition is compiled, not configured.** Pro/Enterprise behaviour is
  present exactly when its modules are compiled in (§ 5.11).
- **I-10 Both ports agree on the shared surface.** Where a command exists in
  both ports, argv parsing, exit codes and the shared fixtures agree (§ 7.2);
  every known disagreement is listed in § 10.
- **I-11 Plaintext needs an explicit choice.** The rule has three parts:
  1. A new SQLite at-rest posture, meaning a file that an upgrade or an open
     creates, or a manifest declaration for a file that does not exist, is
     written plaintext only by a path that carries the owner's explicit choice
     (a flag or a recorded marker). It is never derived from file absence, file
     state or record kind. The recorded marker is the manifest's plaintext
     declaration that `install --no-encrypt` writes (§ 5.16).
  2. An existing SQLite file's posture is observed and recorded as it is, so an
     existing plaintext header stays plaintext and nothing is newly chosen.
  3. A non-file backend, such as PostgreSQL, has no at-rest file posture and is
     outside this invariant (§ 5.16).

  Every selector that attaches by directory checks the registered records by
  canonical path first. This specification states that selector rule. After catalog
  selection, `db create` and `db register` apply it before subsequent write effects
  (§ 5.20). The match itself is GeniusLocusKit's registered lookup.

  No estate is created or registered under `~/.mootx01` (`%USERPROFILE%\.mootx01` on Windows), the tree every
  uninstall removes whole (INSTALLER_INTERFACE, Uninstall; ADR 0090). `db create`, `db register` and every other
  command that would create a new estate database there refuse it before any write to that path, in both ports, and
  `mootx01 uninstall` stops while a registered estate has files there; INSTALLER_INTERFACE, No estate inside the
  tree, gives the tree's home rule, what counts as inside, the texts and the exit code. Uninstall prints and removes
  the same tree the refusals use, taken from GeniusLocusKit's `EstateCatalog.installTree()` (Swift) and
  `EstateCatalog::install_tree()` (Rust); when that is nil or `None`, because no absolute home resolves, it removes
  no install tree, prints this line, and the rest of uninstall goes on:

  ```
    ⓘ Found no absolute home directory; no install tree was removed.
  ```

  Status: built in both ports.

## § 5: Behavioural contracts

### § 5.1: Invocation and implicit routing

Swift (`Sources/mootx01/MootEntry.swift:38-60`): on macOS the raw arguments go
through `ArgvDispatch.resolvedArguments`
(`Sources/MootInstallerCore/ArgvDispatch.swift:82-103`):

1. argv0 basename `mootx01-botLink` prepends `botlink` (unless the first
   argument already is `botlink`), so `mootx01-botLink ping` is
   `mootx01 botlink ping`;
2. otherwise a bare invocation with argv0 basename `mootx01-proxy` becomes
   `proxy`;
3. otherwise a bare invocation with stdin a pipe becomes `serve`, so a client
   configuration that names only `mootx01` starts the server.

A bare invocation on a terminal prints the root usage and exits 0.

Rust (`rust/src/main.rs:21`, `rust/src/cli/resolve_argv0_dispatch.rs:21-48`
`resolve_argv0_dispatch`, `rust/src/cli/resolve_argv0_dispatch.rs:51` `parse(&[])` giving
`Command::Help`, `rust/src/main.rs:43-46` printing the root usage to stdout and
exiting 0): the same three routes, in the same order, on every OS. Stdin is a
pipe when it is not a terminal.

Before it runs any dispatched Rust command, `commands::dispatch`
(`rust/src/commands/mod.rs:74-133`) calls `configure_onnx_runtime_from_settings`
with the configuration directory and records `recall_compression.ort_library`
as the process ONNX Runtime path. Commands that open an estate without the serve
host, and the span-encode backfill's direct encoder build, load ONNX Runtime from
that path. Every command is dispatched except version and help: `--version`,
`--help`, `-h`, `help`, `help <subcommand>` and `<subcommand> --help` are answered
in `rust/src/main.rs:32-50` and never reach dispatch, and a usage error exits 64
before it (`rust/src/main.rs:23-30`). Recording the path loads no library. A later
host call replaces the recorded path only when its settings name `ort_library`,
and a recorded path has no effect once a runtime has loaded. This requirement is
Rust only: the Swift port uses Core AI, not ONNX Runtime.

The contract for a bare `mootx01` is one rule in both ports: stdin a pipe
starts `serve`; a terminal prints the root usage on stdout and exits 0. The
Rust port applies the routes on every OS. The Swift port's routing is
macOS-only, because the Swift CLI's non-macOS registry has no `serve`. The
installer writes explicit arguments (`serve`, `proxy`) into client
configurations, so no installed client depends on the bare route. The Rust
config writer keeps one entry shape that would: a stdio entry with `args: []`
for a client with neither local HTTP nor the proxy bridge
(`rust/src/core/merge/entry_for.rs:28`), which no supported client selects, since every
client in `rust/src/core/clients/supported.rs:20-45` sets one of the two.

The installer places `mootx01-proxy` and `mootx01-botLink` as relative
symlinks beside the binary (INSTALLER_INTERFACE).

### § 5.2: Exit codes and version

Both ports: 0 success (including "Already up to date"), 1 operational failure,
64 usage (unknown subcommand, bad flag, missing argument)
(`rust/src/exit.rs:3-9`; Swift through swift-argument-parser and the explicit
`ExitCode(64)` in `UnlockCommand.swift:79` and `BotLinkWiring.swift:51`).
`botlink` adds 2: the tool ran and reported `isError: true`, with the raw
result object on stdout, so a failed recall is distinguishable from a dead hop
(`Sources/MootInstallerCore/BotLink+Ping.swift:32`; `rust/src/commands/botlink.rs:9-17`).

`dream` adds no exit code. Swift: a duty enqueue or drain the HLC refuses
(GeniusLocusKit `counterExhausted`) passes up out of `run()` as
`DreamDutyRefusal`, and the command exits 1 with
`mootx01 dream: <duty> duty refused: <description>`
(`DreamDutyRefusal.swift`, `DreamCommand+DreamStage.swift`); any other duty or
cycle error warns and the pass continues, except `estateNotOpen`, which prints
the closed-estate line and exits 1 with no later step run (§ 6); a
lattice-score error other than a refusal also exits 1. Rust exits 1 on any `Err` from the
runner (`commands/dream_exit_code.rs`). In both ports a failed estate-manifest refresh after
the open is fatal: the command prints `mootx01 dream fatal: estate open/wiring failed: <cause>`
and exits 1, running no REM cycle. Swift refreshes before wiring the GLK substores; Rust
refreshes in the runner's after-open step, after wiring. `drain` makes a failed manifest refresh
fatal in both ports as well: it prints `mootx01 drain fatal: estate migration/wiring failed: <cause>`,
closes the estate and exits 1 with no settled line. `drain` also exits 1 when the estate still
owes its Merkle root rebuild after its settle passes and one more root-rebuild pass
(`merkle_rollup_pending` still `1`): it closes the estate and prints
`mootx01 drain: roots still owed for <estate>` with no settled line. AriaMcpKit's runner (`dream_runner.rs`)
hands a refusal from its fact-extraction batch, lattice-score or duty pass up as
that `Err`, and the command prints `mootx01 dream: <duty> duty refused: <description>`
(`commands/dream_error_line.rs`), so those refusals exit 1 in both ports. A Rust
lattice scorer activation failure or lattice-score error other than a refusal or
a closed estate also exits 1, printed as a cycle error; a closed estate prints the
closed-estate line (§ 6) and exits 1. Any other Rust fact-extraction error
(neither a refusal nor a closed estate) is logged as
`mootx01 dream: fact extraction cycle failed: <cause>` and the run goes on
(interface § 4.1); a closed estate there prints the closed-estate line (§ 6) and
exits 1.

**Gate liveness exit: 75.** A resident host, `mootx01 serve` with the HTTP
transport and `mootx01-daemon resident`, installs AriaMcpKit's gate liveness
reporter once, before it serves (ARIA_MCP_SPEC § 6.2; S-617 item 2, S-628).
The bound (900 s) is the kit's. When the reporter fires, the host leaves the
accept thread and then, in order:
1. writes `<host> fatal: gate-liveness: no request completed for <s>s with the
   request gate full (bound <b>s, maxConcurrent <c>, maxQueued <q>); exiting 75
   so launchd restarts it` to the unified log and, when stderr is open, to
   stderr;
2. writes one last-exit report line to stdout,
   `{"mode":"resident","moduleDigest":…,"outcome":"gate-liveness-exit","reason":"gate-liveness: …"}`
   with sorted keys (for the bundle, launchd sends it to the provider log,
   where `ProviderLastExit` quotes it);
3. removes the PID markers and discovery files it holds: the served estate's
   `estate.pid` when it wrote one and each opened mount's marker (the bundle
   holds none), and the bundle's `manager-lane.port` (§ 5.23; S-684). It does
   not remove the daemon's first-party descriptor; the restarted provider
   republishes it. A report write or marker removal that fails is logged to
   the unified log and, when stderr is open, to stderr, and the exit goes on;
   the report write cannot raise SIGPIPE;
4. exits 75 (`EX_TEMPFAIL`).

No other exit uses 75. Every serving registration has KeepAlive true (S-625),
so launchd restarts the host. Swift: `ResidentLivenessExit`
(`Sources/MootDaemonProvider/ResidentLivenessExit.swift`), installed at
`ServeCommand.swift:681` and, inside the daemon's serve closure,
`CommunityResidentMain+ResidentServer.swift:94`. Rust installs the same reporter before its
HTTP serve (`serve.rs:612-618`), and its last-exit report carries the same
`moduleDigest` as Swift (the shared vector, checked by the Swift test
`ProviderModuleDigestVectorTests`).

`mootx01 --version` prints the identical first line in both ports,
`<version> (<release date>)`, followed by the hydration and recall converter
identities (`MootMain.swift:28-42`; `main.rs:32-40`). The Swift version is the
literal `Mootx01.currentVersion` (`MootMain.swift:23`); the Rust version is
`CARGO_PKG_VERSION` (`current_version.rs:3`); both release dates are literals
(`MootMain.swift:26`, `current_version.rs:8`) and must match.

### § 5.3: Single writer

The resident records itself in the estate's own directory: `estate.pid`, a
`ResidentMarker` carrying pid, process start token and bound port
(`ServeCommand.swift:434`; `rust/src/commands/serve.rs:532-535`). A marker
names a live resident only when a live mootx01 process other than the reader
holds that pid with the same start token
(`Sources/MootInstallerCore/ResidentMarker.swift:89-94`;
`rust/src/core/resident_marker/methods.rs:55-64`), so a recycled pid never counts and
a marker without a token is stale.

**stdio serve forwards.** An stdio serve of an on-disk estate whose marker
names a live resident probes that resident's recorded port (the configuration
directory's port when the marker carries none) with one loopback request. If
it answers, the serve becomes `proxy` to `http://127.0.0.1:<port>` and opens
nothing; if it does not, the serve logs that the marker is unreachable and
opens the estate directly (`ServeCommand.swift:235-245`, `ServeCommand+LiveResident.swift:33`, `:42`;
`serve.rs:432-456`). An in-memory serve never forwards and never writes a
marker.

**A resident refuses a second resident.** Each estate has one writer (I-1): a
resident refuses to start when that estate's marker names another live
resident, and removes a stale marker (`ServeCommand.swift:408-423`). The check
is per estate, so a resident for a different estate starts. In Swift it runs after the
at-rest posture, the SQLite open and the format check (`ServeCommand.swift:391`),
and before the marker is written (`:433`), so a serve refused for its format
stamp performs no DDL, ledger, stamp, manifest, conversion, normalization, key
mint, `estate.pid` or other estate write, and leaves the estate's stamp, contents
and manifest as they were. A stale `estate.pid` marker is left as it was too. That
guarantee starts after catalog selection. The catalog
open before it (`EstateCatalog.open`, `ServeCommand.swift:133-137`) creates the catalog
when none exists and, under `GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG`, runs legacy
flat-layout adoption (`FlatLayoutMigration.run`), which can create directories, relocate
keys and move a legacy flat estate's database, manifest and `estate.pid`. That adoption
is GeniusLocusKit-owned and open (R-287 item 1; § 5.5). The raw SQLite connection setup
that precedes the check (the PersistenceKit open: parent directories, file creation
attributes, the WAL pragma) is not an estate write and is outside that guarantee too
(GENIUSLOCUSKIT_SPEC § B-17). The Rust resident
does not yet implement this rule for the served estate (§ 10.1 D-9). Its mounts
do (§ 5.17).

**Mounted estates each have one writer.** A mount is checked before anything opens: a marker
that names a live resident (§ 5.17, check 5) makes the mount a skipped mount. It is not mounted,
nothing is written for it, it is reported, and the serve carries on with the served estate and
the other mounts. A stale marker is not a skip, because the mount's host overwrites it on start.
Each mounted estate's host writes its own `estate.pid`, with the same contents as the served
estate's marker (pid, process start token and bound port), and removes it when the host stops.
The check is per estate, so it does not depend on the install-wide `daemon.port` test of D-9.
A mount's format stamp is checked by its own open, right after its own raw SQLite open and after
the served estate has opened (§ 5.17). A stale mount is skipped the same way and does not change
the served estate or the other mounts. The Rust mount runs the same stamp check inside AriaMcpKit's
open (`packages/kits/AriaMcpKit/rust/src/estate_registry/classify_sqlite_estate.rs:60-62`), and a failed Rust mount is
skipped through the runtime's report (§ 10.1 D-19).

**Migrations quiesce the resident.** Every `upgrade` estate route runs its steps
inside one quiesce hold, and each step inside it calls the per-step quiesce, which
finds the daemon already held and runs its work: Swift `ResidentDaemonQuiesce.hold` and
`.run` (`Sources/MootInstallerCore/ResidentDaemonQuiesce.swift:24-55`, `:62-99`; the
route hold is `UpgradeCommand.runEstatePhase`, `UpgradeCommand+quiesceEstate.swift:24 .. UpgradeCommand+runEstatePhase.swift:21`, and a
step's own quiesce is `quiesceEstate`, `:273-285`), Rust `hold_resident_daemon_quiesced`
and `with_resident_daemon_quiesced` (`rust/src/commands/upgrade/with_resident_daemon_quiesced.rs:12`, `upgrade/hold_resident_daemon_quiesced.rs:9`; the route holds are `upgrade.rs:332`, the estate-only route, and `upgrade.rs:510`, the
convergence route; the PostgreSQL steps' own quiesce calls are `upgrade/run_pg_audit_layout_ladder.rs:15` and `upgrade/run_pg_estate_id_archive.rs:14`).
The daemon is stopped only when the estate's own marker names a live resident, and
restarted after the work if it was running, whatever the work's outcome. Two steps run
outside a route hold and quiesce on their own: the Swift flat-layout adoption, before
the catalog open (the adoption is `UpgradeCommand.swift:317-328`, with `residentServes: true`, because a
flat estate has no marker), and the Rust corpus-counts migration, after the convergence
route's hold (`upgrade/run_corpus_counts_migration.rs:4`).

When the daemon will not stop, nothing in the hold runs and the upgrade fails. It does
not report no-work, and it is not a skipped step that a later run picks up: the
invocation fails on that run. The failure is attributed to where the quiesce was:

- the route hold: the `estate-quiesce` step (Swift refusal `daemonWouldNotStop`, Rust
  refusal `Quiesce`), and no estate step ran. Both ports print
  `  ✗ estate migration failed — the resident daemon would not stop, so no step ran`
  (two leading spaces; `upgrade/hold_resident_serving.rs:25`, `ResidentDaemonQuiesce.swift:47`);
- the Swift flat-layout adoption's quiesce: the `flat-layout-adoption` step, cause
  `.refused(.daemonWouldNotStop)`;
- the Rust corpus-counts migration's quiesce: the `corpus-counts-migration` step, cause
  `Refused(Quiesce)`.

A per-step quiesce failure prints, in both ports,
`  ✗ <step> failed — the resident daemon would not stop, so the step did not run`
(`upgrade/with_resident_serving.rs:30`, `ResidentDaemonQuiesce.swift:91`), and the outcome is the
failure above. The line holds for every caller of the per-step quiesce, `reindex`
included: on a refusal the work does not run and the caller fails. Both lines are
pinned by Swift `ResidentDaemonQuiesceTests.daemonThatWillNotStopSkipsTheWork` and
`holdThatCannotStopRunsNothing`.

Restart after failed work is the quiesce's cleanup. The per-step quiesce is pinned by
Swift `ResidentDaemonQuiesceTests.failedWorkStillRestarts` and Rust
`failed_work_still_restarts_the_daemon` (`upgrade/tests/resident_hold.rs:50`). The hold's restart after a
failed sequence follows from its code in both ports (Swift `hold` restarts whenever the
daemon was running, `ResidentDaemonQuiesce.swift:50-53`; Rust `hold_resident_serving`,
`upgrade/hold_resident_serving.rs:7`). The hold tests (`holdQuiescesOnceAroundTheSequence`,
`holdThatCannotStopRunsNothing`; `hold_quiesces_once_around_the_sequence`,
`hold_that_cannot_stop_runs_nothing`) cover success and refusal. A failed sequence is
driven through the production route phases with a fake running daemon, in two places:
Swift `UpgradeEstateStepResultRoutingTests.eachStepIsFailFast` fails each step of each route in
turn and asserts exactly one restart; Rust, on the convergence route only,
`convergence_pg_ladder_failure_restores_and_stops_later_work` and
`convergence_pg_archive_failure_restores_and_stops_later_work` (in
`rust/src/commands/upgrade/estate_step_result_tests/pg_convergence.rs`) fail the PostgreSQL
ladder or the archive and assert one restart. Rust's other failed-step tests stub the
hold without stopping or starting a daemon, so they do not pin the restart. These
injected-step tests run no PostgreSQL service and no migration.

**Estate step results are checked (S-134).** An `upgrade` estate route runs its steps in
the order the route names and stops at the first failed step. A failed step fails
the upgrade with one typed failure that names the step and carries its cause:

- Swift: `UpgradeCommand.UpgradeFailure.estateStep(_:cause:)` (`UpgradeCommand+EstateStepCause.swift:13 .. UpgradeCommand+UpgradeFailure.swift:31`).
  The cause (`EstateStepCause`, `:181-184`) is `.thrown(any Error)` for an error the owner
  threw, kept as thrown, or `.refused(StepRefusal)` (`:68-110`) for a refusal the CLI
  decided. `runEstateSteps` (`:261-269`) makes the failure and never wraps one already
  made.
- Rust: `UpgradeFailure::EstateStep { step, cause }` (`rust/src/commands/upgrade/upgrade_failure.rs:4`).
  The cause (`StepCause`, `upgrade/step_cause.rs:11-25`) is one of three:
  - `StepCause::Owner { cause, rendered }`: the owner's error value, kept as the owner
    returned it, and its rendered text. The text is the value's Display
    (`owner_display`, `:93-96`) or, for an owner value without Display, its Debug
    (`owner_debug`, `:98-101`). Some call sites prefix it with CLI context
    (`StepCause::context`, `:103-110`, for example `basis ladder: ` or
    `the plaintext declaration's removal could not be confirmed: `), so the rendered
    text is not always the owner's Display alone. The value is read back only by tests:
    `OwnerCause::as_any` (`:55-66`) is compiled for tests only, and production presents
    the cause through its rendered text.
  - `StepCause::OwnerText { owner, text }`: an owner API that returns an opaque `String`,
    labelled with the owner and function it came from and rendered
    `opaque owner text (<owner>): <text>`. The labels in use name the crate and the
    function that returned the text:
    `AriaMcpKit estate_registry::EstateRegistry::new_sqlite_for_maintenance_with_report_at`
    (the maintenance open every registry-opening step makes through `maintenance_registry`,
    `upgrade/maintenance_registry.rs:9`, and the matrix-records open, `upgrade/matrix_records_upgrade_in.rs:10`),
    `AriaMcpKit runtime::read_fact_config` and
    `AriaMcpKit runtime::fact_selector_package` (`:1726`, `:1728`),
    `FactExtractionKit selector_package::installed_template_library` (`:1731`),
    `GeniusLocusKit EstateCoordinator::rewind_derivation_acceptance` (the cursor rewind,
    `rewind_derivation_acceptance`) and
    `GeniusLocusKit manifest_preference_fold::run` (the preference table migration's
    manifest fold, `:2283`). The CLI does not claim to recover the erased error type.
    Pinned by `owner_text_boundary_tests` (a registry open that fails, through the helper
    and through each step whose first owner call it is; a rewind through a coordinator that
    did not open the handle) and
    `a_fold_the_estate_refuses_fails_the_step_as_the_folds_labelled_owner_text`.
  - `StepCause::Refused(StepRefusal)` (`:141-168`): a refusal the CLI decided. A
    poisoned estate-coordinator lock is one: std's poison is not an owner error, so it
    is a refusal whose text keeps the poison's Display
    (`estate coordinator lock poisoned: <poison>`).

No owner public API changes, and the CLI adds no wrapper around one. A missing result
where one is expected (the quiesce hold) is a step failure. Nothing to do is success.

**What a failed step does.** Every failure of an estate conversion step:

- stops the sequence: no later step runs;
- fails the upgrade with the one typed failure, which names the step;
- exits non-zero with the existing operational failure code, 1 (`exit::FAILURE` in
  Rust; interface § 4.1). No exit-code value is added;
- skips what follows the estate steps: the install routine's agents restart, Swift's
  daemon-bundle convergence (the routine's `afterEstate`, which runs only when the
  estate phase succeeded, `UpgradeCommand+runEstatePhase.swift:25 .. UpgradeCommand.swift:130`), and the encryption offer.
  The quiesce's own restore of a daemon it stopped still runs;
- rolls nothing back. Steps that completed before the failure keep their writes, and
  a failure after the binary is placed leaves the placed binary in place. A rerun
  runs the sequence again.

Without the agent hold (below; there is none with `--no-restart`, where launchctl may
not serve the home (Swift, § 5.21), or without per-user systemd (Rust, Linux)), the agents restart is skipped, so the
registered services that were running when the upgrade began keep running the image
they started with, the current one, until they are next restarted, and the upgrade
does not stop them beyond the resident quiesce. Under the hold, the parent restarts
them after a failed convergence as after a successful one.

**Agent hold.** `mootx01 upgrade` stops, in order: the daemon
(`MootPaths.daemonLabel`); the provider bundle (`DaemonBundle.launchAgentLabel`), only
when its installed plist is the enabled form and the host is not client-only; the
manager (`MootPaths.launchAgentLabel`). It then places the binaries and converges.
After that, or after any refusal, it restarts the bundle (only if its stop succeeded),
then the daemon and manager. The bundle restarts only through the signature gate:
verified bootstraps the existing plist; unverified or absent leaves it stopped until
the next upgrade, with a warning line. The convergence child is told through
`MOOTX01_UPGRADE_AGENTS_HELD` that the parent holds the agents. `--no-restart` places
the binaries with no hold. A parent killed mid-hold leaves the agents booted out;
KeepAlive does not apply to a booted-out job; the next upgrade's hold stops them
(stopping an absent job succeeds) and its restart bootstraps them again.

Rust (Linux, Windows): the hold stops the daemon service only (systemd `mootx01.service`,
Windows task `mootx01`) and restarts the services after its body through the routine's
restart, which also restarts the mgr service best-effort; the hold never stops the mgr.
Rust places no moot-mgr; it places `mootai` beside `mootx01` (and `DirectML.dll` on
Windows) from the archive (`core::release::place_binary`, `upgrade_placements`).
There is no hold with `--no-restart` or without per-user systemd. A parent killed mid-hold leaves the daemon stopped until the next
upgrade. The Rust binary does not ship on macOS (`apps/mootx01/rust/Cargo.toml:7-8`).

**How a failure is printed.** A failed step first prints its own lines on stdout (for
example `  ✗ vector reclaim failed: <reason>` and its advice line). The refusal lines and
the port differences in these lines are:

- **Schema step refusals.** A refusal prints one line, the same bytes in both ports, and
  no generic failure line or advice after it: `  ✗ schema upgrade <refusal>`, where
  `<refusal>` is the unsupported-schema text below (which carries its own advice),
  the not-an-estate text
  `refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed`
  (no advice: a rerun refuses the same file the same way),
  `repair: <columns> still missing after the replay`, or
  `expected LocusKit schema <expected> after the hop, found <found>`; the last two end
  ``. Run `mootx01 upgrade` to retry.`` (Swift `UpgradeCommand.swift:790`, `:876`, `:837`,
  `:899`, and the refusal catch `:931-934`; Rust `run_schema_upgrade`,
  `upgrade.rs:627`). An owner error at the schema step prints differently:
  Swift `  ✗ schema upgrade failed: <error>` and
  ``    Completed changes remain applied. Run `mootx01 upgrade` to retry.``
  (`:935-943`), Rust `  ✗ schema upgrade <error>` and no advice line on stdout.
  Audit chronology repair errors print `  ✗ schema upgrade audit chronology repair
  refused: <error>` in Swift, without the generic line or its advice (`:802-807`,
  `:937`). Rust reports `audit chronology repair refused: <owner error>` through
  the schema step's normal failure reporting (`upgrade.rs:627`), with
  the same prefix; the owner error rendering may differ.
- **Dense-pooling still-stale refusal.** Both ports print
  `  ✗ dense pooling convergence: <providers> still at an earlier basis format after the rebuild.`
  and ``    Run `mootx01 upgrade` to retry.`` and nothing else (Swift `UpgradeCommand.swift:1112-1121`;
  Rust `upgrade/run_dense_pooling_convergence.rs:91`).
- **Estate key unavailable (Swift only).** A Swift data step resolves the estate's key
  (`EstateOpenPosture.resolveWithKeyOrigin(for:)`) before it opens the estate; when the
  key is unavailable it prints
  `  ✗ <step> failed — estate key unavailable: <error>` (for example
  `  ✗ vector reclaim failed — estate key unavailable: <error>`, `:2591`) and the step fails
  with that error as thrown. Rust has no such line.

The typed failure then adds one final diagnostic on stderr:

- Rust (`report_upgrade_result`, `upgrade/report_upgrade_result.rs:3-8`) prints the failure's Display
  (`upgrade/upgrade_failure.rs:6-14`): `upgrade estate step <step> failed: <cause>` followed by
  ``. Run `mootx01 upgrade` to retry.``. The retry advice is left out for an
  unsupported schema, for a file that is not an estate, for a private file another
  account owns, for a private file reached through a redirect or with more than one hard
  link, and for a private file on a volume that keeps no access lists
  (`StepCause::rerun_can_clear`, `:123-127`), because a rerun of the same
  binary as the same account refuses each the same way; the unsupported-schema text then
  names what does move the estate, and the owner refusal names the account to run as
  (below). That line reads, with `<found>` the ledger's schema, `<floor>`
  LocusKit's supported upgrade floor and `<serves>` the schema this build serves:

  ```
  upgrade estate step schema failed: refused: this estate is at LocusKit schema <found>.
      This build upgrades schema <floor> (CE 1.0.35/1.0.37) and serves schema <serves>; nothing was changed.
      A pre-release development estate at 11–18 is moved to a supported version by the schema surgery script, not by this build; a newer estate needs a newer build.
  ```

  (Rust `StepRefusal::UnsupportedSchema` Display, `upgrade/step_refusal.rs:39-41`; Swift
  `UpgradeCommand.unsupportedSchemaRefusal(found:)`, `UpgradeCommand.swift:69-75`, the
  same bytes.)
- Swift throws the failure out of `run()`. `UpgradeFailure` is
  `CustomStringConvertible` and not `LocalizedError`, so swift-argument-parser prints
  `Error: <description>` on stderr and exits 1. The description
  (`UpgradeCommand+UpgradeFailure.swift:15-30`) has the same frame, `upgrade estate step <step>
  failed: <detail>` plus the retry advice, and leaves the advice out for an unsupported
  schema and a file that is not an estate exactly as Rust does. For a refusal the detail is `StepRefusal.rendered`
  (`:92-109`); for a thrown error it is `String(describing:)` of the error.

The two ports print the same frame and the same step names. Every refusal both ports
have renders Rust's Display byte for byte (`StepRefusal.rendered`):

| Swift refusal | Text after `failed: `, both ports |
|---|---|
| `daemonWouldNotStop` | `the resident daemon could not be quiesced` |
| `unsupportedSchema` | the unsupported-schema text above |
| `notAnEstate` | `refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed` |
| `schemaColumnsMissing` | `repair: <columns> still missing after the replay` |
| `schemaVersionMismatch` | `expected LocusKit schema <expected> after the hop, found <found>` |
| `denseProvidersStillStale` | `provider bases still at an earlier format: <a>, <b>` |
| `modelPackagesUnavailable` | `model package installation reported failure` |
| `childFailed` | `exit status: <code>`, or `signal: <n> (<NAME>)` for a child ended by a signal |
| `declarationRepairFailed` | the reason itself |

Rust returns the dense-pooling, model-package and still-present declaration texts as
`StepRefusal::Invariant` (`upgrade/step_refusal.rs:32`), an unconfirmable removal as
an owner cause holding the lstat's `io::Error` behind the context prefix
`the plaintext declaration's removal could not be confirmed: ` (`:3850-3851`, the same bytes
as Swift's reason), and a launched child's `ExitStatus` through its Display
(`after_reexec`, `:542-544`). Swift's `ChildExit`
(`UpgradeCommand+ChildExit.swift:11-71`) reads a signal from `Process.terminationReason` and names
it as Rust's standard library does on Apple targets, dropping the name for a signal Rust
does not name; `Process` does not report a core dump, so Rust's ` (core dumped)` suffix has
no Swift counterpart. The two Swift-only flat-layout refusals, `defaultEstateMissing` and
`flatLayoutConflict`, belong to a step Rust does not have and render as their case. A thrown
owner error's text is each port's own rendering of its own error, so it can differ between
the ports.

The shared steps have the same names in both ports. Swift also has
`flat-layout-adoption`, and Rust also has `corpus-counts-migration`.

**Routes.** The routes apply that rule as follows. Their step lists are Swift
`estateOnlyOrder`, `alreadyCurrentOrder` (the same list) and `convergeOrder`
(`UpgradeCommand+EstateRoute.swift:17 .. UpgradeCommand.swift:98`), and Rust `ESTATE_ONLY_STEPS` and `CONVERGENCE_STEPS`
(`upgrade.rs:215-237`).

- **Estate-only** (`upgrade --backfill-only`, a transient estate): every step result
  is checked, including the model-package step, whose failure fails the upgrade.
- **Up-to-date path** (no newer release): Swift runs the `alreadyCurrent` route,
  which is the estate-only list run through the install routine; Rust runs its
  convergence route. The model-package step's failure does not fail the upgrade.
- **Convergence** (the convergence in the placed binary, `--converge-only`, after a
  download or `--from`, and the in-image fallback when that binary cannot be
  launched): every step result is checked except the model-package step, whose
  failure does not fail the upgrade. Rust also runs the corpus-counts step after the
  quiesce hold (`upgrade.rs:557-561`), and its failure is a `corpus-counts-migration`
  failure (K-687 keeps it there).
- **Install routine hook** (the up-to-date and convergence routes): a failed estate
  step makes the hook return false. The routine stops before the agents restart, and
  the typed failure is returned after the routine (Swift `runInstallEstatePhase`,
  `UpgradeCommand+runEstatePhase.swift:25 .. UpgradeCommand.swift:130`; Rust `run_converging_route`, `upgrade.rs:516-528`).

**Owner-only private files (Rust, Windows only).** `run_convergence`
(`upgrade.rs:496-512`) first runs the `owner-only-private-files` step, outside both
route lists, so the up-to-date path, `--converge-only` and the in-image fallback run
it, and transient or `--backfill-only` runs do not. Its targets are those that exist
of: the tier-password hash file, each catalog estate's `db.key`, the install key
backup folder and its record files when `InstallKeyBackup::platform_default()` names
a folder, and the backup subkey `HKEY_CURRENT_USER\<subkey>` when it names the
registry (S-564, S-570, S-576). The subkey is never created. The pass reads at most
1024 entries of the backup folder; a folder with more fails the step naming the
folder (`backup_paths.rs:17`, Perkins F-3).

The pass runs in two phases (`restrict_private_files`, `restrict_private_files.rs:14-38`),
so that the file checked is the file written (S-568 item 1, Perkins F-1):

1. **Check every target.** A path that is not absolute, or has a `.` or `..` component, fails
   the step before any open (`<path>: owner-only access list: the path is not absolute or has
   a . or .. component`). Each file is opened once without following links, through
   PersistenceKit's `OwnerOnlyTarget::open` (EstateEncryption's, R-34), and its owner and
   volume are read on that open file. A missing file is skipped (S-559 item 4: "where they
   exist"). A file another account owns, or the subkey when another account owns it, refuses
   the step with exit 1 and no retry advice, `<path>` being the file path or
   `HKEY_CURRENT_USER\<subkey>`:

   ```
   upgrade estate step owner-only-private-files failed: refused: <path> belongs to another account, not the one running this upgrade; nothing was changed. Run `mootx01 upgrade` as the account that owns the estate.
   ```

   A link, a junction (in the last component or a middle folder), a placeholder, a subst or
   mapped drive, an 8.3 short name, or a file with more than one hard link refuses the step the
   same way (S-587; S-558: refuse where unsure). A crash during the key create can leave
   `db.key` linked to a `.db.key.create-*` file in its folder; removing that extra link clears
   it:

   ```
   upgrade estate step owner-only-private-files failed: refused: <path> is reached through a link, a junction, a placeholder, a subst or mapped drive or an 8.3 short name, or has more than one hard link, so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate is opened from its long-name path (not a subst or mapped drive or an 8.3 name), no link or junction is on the path, and the file has only one hard link: remove the extra link (for example a leftover .db.key.create-* file in the same folder from an interrupted key create) and keep the file itself.
   ```

   A file on a volume that keeps no access lists (FAT, exFAT) refuses the step the same way:

   ```
   upgrade estate step owner-only-private-files failed: refused: <path> is on a volume that keeps no access lists (such as FAT or exFAT), so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate or file is moved to a volume that keeps access lists (NTFS or ReFS).
   ```

   (`StepRefusal::NotOwnedByRunner`, `Redirected` and `VolumeKeepsNoAccessLists`, `upgrade/step_refusal.rs:21`,
   `:31`, `:25`, Display `:36-59`. None is one `rerun_can_clear` offers a retry for, `upgrade/step_cause.rs:59-63`.) Every
   phase-1 failure returns before any target changes.
2. **Restrict, through the same open files.** Only when every target passed does the pass set,
   on each opened file and then on the subkey, an access list naming only that user with
   inheritance off (S-558 items 1-2, S-568 item 2). On each file it writes the list only, never
   the owner: phase 1 has already proved the owner is that user (S-585 item 1). The subkey is
   still set by name, owner and list together (`restrict_current_user_key_to_owner.rs:31-49`);
   it is in the runner's own hive, which another account cannot reach (S-547 item 8). Any failure here, whatever
   its kind, fails the step as an owner cause with the retry advice, because earlier targets
   may already have changed:

   ```
   upgrade estate step owner-only-private-files failed: <path>: <error>. Run `mootx01 upgrade` to retry.
   ```

The step fails before the install routine runs and the agents restart. On Linux and
macOS the step does nothing (S-559 item 4).

**Swift app-container adoption.** A pre-catalog Mootx01-App estate
(`mootx01/mootx01.sqlite` under the user's Application Support folder) is
adopted into the default record only by a Swift `upgrade`, through
GeniusLocusKit's `AppContainerLayoutMigration`; the app and every runtime open
only refuse it read-only and name `mootx01 upgrade` (MOOTX01_APP_INTERFACE).
Status: not built; mootx01's upgrade ladder change adds the step, and the
app's refusal lands with it.

**Swift flat-layout adoption.** When a 1.0.x flat estate sits in the configuration
directory, a Swift `upgrade` runs `FlatLayoutStep.adopt` (`FlatLayoutStep.swift:46-57`)
as the `flat-layout-adoption` step, before the catalog open and before any route hold,
in its own quiesce (`UpgradeCommand.swift:317-328`). Its failure fails the upgrade as
any step's does. Before retiring a catalog candidate, GLK's `reclaimDefaultSlot`
proves it read-only; a refusal leaves it unchanged (S-276, S-285; see
`GENIUSLOCUSKIT_INTERFACE` for the candidate proof and its unchanged guarantee).
Two outcomes are told apart in what it prints:

- a refusal moved nothing and prints only its own line: two default estates that
  cannot be reclaimed print `  ✗ estate layout: two default estates found and nothing
  was changed.` with both paths and `Move or remove one of them, then run the command
  again.` (`StepRefusal.flatLayoutConflict`, `FlatLayoutStep.swift:94-103`), and a catalog
  with no default record prints `  ✗ estate layout: the catalog names no default estate;
  nothing was changed.` (`StepRefusal.defaultEstateMissing`, `:65-68`). No resume advice
  follows a refusal;
- an owner error, which can follow moves already made, prints
  `  ✗ estate layout migration failed: <error>` and
  `    Completed moves remain in place. Run the command again to resume.` (`:54`, `:89`).

`mootx01 install` runs the same adoption before its catalog open
(`InstallCommand+ExistingDatabase.swift:30-41`). A failed adoption, refusal or error, ends the install
with exit 1 (`ExitCode.failure`) and no `Error:` line: the step's own lines are its
diagnostic. The typed estate-step failure is `upgrade`'s; install does not surface it.

**PostgreSQL step membership.** The PostgreSQL storage layout step
(`pg-storage-layout`, § 5.5: PersistenceKit's storage layout upgrade, which runs the
audit-layout ladder and then the estate-ID schema archive) is on the routes below, in
the place the two steps hold today, between `refresh-manifest` and
`preference-table-migration` (ADR 0210). Status: on develop the R-35 audit-layout ladder
and the R-10 estate-ID schema archive are two steps of their own, as the rest of this
paragraph and its tests describe; the PersistenceKit firewall order and mootx01's caller
change fold them into the one step, and an injected failure of it fails convergence the
same way. Today's two steps (§ 5.5) are on these routes:

| Route | Swift | Rust |
|---|---|---|
| Estate-only | yes | yes |
| Up-to-date path | yes (`alreadyCurrent` is the estate-only list) | yes (convergence list) |
| Convergence in the placed binary, and its in-image fallback | yes | yes |

On every route, both ports run `refresh-manifest`, then
the two steps, the ladder and then the archive, then `preference-table-migration`. The route
vectors are pinned by `UpgradeEstateStepResultRoutingTests.productionOrderIsLiteral`
(`Tests/Mootx01CLITests/UpgradeEstateStepResultRoutingTests.swift:76`). The convergence order is
also checked through the production convergence phase on a recorder
(`convergence_runs_pg_ladder_then_archive_before_preferences`, Swift; the test of the
same name in `rust/src/commands/upgrade/estate_step_result_tests/pg_convergence.rs:9`). An injected ladder or archive failure
fails convergence with the step's typed cause; the hold calls the fake daemon's start
once, and later steps and the install routine's restart do not run. Swift's post-estate
hook representing daemon-bundle convergence is also skipped
(`convergence_pg_ladder_failure_restores_and_stops_later_work` and
`convergence_pg_archive_failure_restores_and_stops_later_work`, both ports). These
new injected-step tests run no PostgreSQL service or migration and do not enter
the full `mootx01 upgrade` command: they prove the call order and failure gates,
not what the ladder or archive converts or moves. Earlier install hooks have already
run; no estate rollback is promised. On a SQLite estate both steps return
without work. Separately, both ports place `ssc-facts-backfill` by route: before
`search-projection-backfill` on the convergence route, after `recall-time-convergence` on
the estate-only route.

**ssc-facts-backfill (debt ledger)** (both ports; INTERFACE § 10).
The step keeps its debt in the estate directory's `upgrade-owed.json` under
`ssc-facts-backfill`, items `facts-pass`, `keyword-reindex`, `basis-retrain`, in this order:

1. Read the record. Unreadable (the file exists but cannot be read, or is not a version-1 record; only a missing file owes nothing): treat `facts-pass` and `keyword-reindex` as owed.
2. Record owed ∪ {facts-pass}, then pay the facts duty.
3. Nothing owed and no drawer written: clear the record and stop. The basis gate is not
   consulted.
4. Facts written, or `facts-pass` or `keyword-reindex` owed: record (owed minus
   facts-pass) ∪ {keyword-reindex}, then rebuild the keyword (BM25) documents of every
   indexed drawer (`reindexKeywords`). No vector is re-embedded (CorpusKit B-27).
5. The basis retrain is owed if `basis-retrain` was owed (gate not asked) or
   `basisRetrainOwed()` (CorpusKit B-25) is true. In one write, record {basis-retrain}
   or clear.
6. If owed: retrain through the `retrainBasis` duty, then clear.

A run killed at any point leaves the next upgrade the item it died on. A run that writes
no facts and owes no keyword work never consults B-25; it leaves a retrain owed by corpus
growth to `mootx01 drain`, `moot_reindex`, or the next import tail on a resident; drain
status reports it as pending. A legacy `retrain-basis` item counts as debt still owed.

**Upgrade steps under ADR 0203.** Schema steps live in the kit that owns the store, behind
that kit's upgrade firewall (GENIUSLOCUSKIT_SPEC § Schema migrations and the upgrade
firewall). `mootx01 upgrade` runs them through each kit's public upgrade routine and holds
no compute of its own. Every schema step runs only when the store's stamp is below the
version that introduced its need, and writes its target last, so a current estate runs no
step and reads no row: a kit routine on a current store reads only the stamps and ledger
versions that gate its steps (ADR 0209). Values a schema step leaves blank are recomputed by the owning
kit's queue duties: maintenance finds them and the slow-drain queue pays them; the server
or `mootx01 drain` drains them. The estate modes:

- `upgrade --db <estate> --queue-only`: the schema steps of that one estate, then exit;
  the owed recompute stays queued.
- `upgrade --db <estate> --offline`: the schema steps, then the same kit queues drained to
  empty in the same process, then exit.

Neither mode runs the install routine, installs model packages or restarts the agents.
They replace `--backfill-only` (a breaking change: MAJOR). Plain `mootx01 upgrade` places
the binary, runs the install routine (settings, required models, plugin packages,
permission tiers), then the stats-store step, then the schema steps of each registered
estate, then restarts the agents; the restarted daemon drains the queues. Before it
upgrades an older estate, interactive `upgrade` and `install` ask (`Upgrade estate <name>
from <version> now? [Y/n]`, read as ADR 0122 and 0123 read every yes/no answer). A yes
in `install` runs that estate's schema steps through the `upgrade` command's own code,
which mints the estate's `SchemaUpgradeAdmission`; install's own code mints none (ADR
0206). With no terminal (a script, a package manager's post-install) nothing is upgraded:
the command lists each stale estate, and the stats store when it is below current, prints
the command to run, and exits non-zero. "No terminal" means stdin is not a terminal, the
input every yes/no answer is read from (§ 5.26). `--yes` answers only the download
confirmation; it is not consent to upgrade an estate or the stats store, so a run with no
terminal and `--yes` places the binary and runs the install routine, then lists and exits
non-zero as above. A script upgrades an estate with `--db <estate>` and `--queue-only` or
`--offline` (ADR 0203 item 10, ADR 0209). The upgrade routine takes one estate at a time and
holds nothing process-wide.

**The stats-store step (ADR 0206).** The data directory's one ObserverSink stats store
is not an estate, so it has a machine-level step of its own. Plain `mootx01 upgrade` runs
it once per run, after the install routine and before the first estate, under the agent
hold (the resident, which holds the store open, is stopped). It mints one
`SchemaUpgradeAdmission` and calls ObserverSink's upgrade routine (OBSERVERSINK_SPEC § 5),
whose hop commits in one transaction, so an opener the hold does not stop (a moot-bridge)
writes before it or after it. It asks no question of its own and prints its own line,
`  ✓ stats store: ObserverSink <from> → <to>`, or nothing when the store is current or
absent. A failure rolls the hop back, prints `  ✗ stats store: <error>`, and the
estates still run, since no estate depends on the stats store; the run then exits
non-zero (ADR 0209):

- in a run that converges in its own process (the up-to-date path in Rust, the in-image
  fallback), the stats line is the whole diagnostic: no estate-step line, and in Swift no
  `Error:` line, follows it, as for install's flat-layout adoption (§ 5.3), and the exit
  is 1;
- in a run that converges in the placed binary, the child prints the stats line and exits
  non-zero, and the parent reports the `child-convergence` failure as for any child that
  ran and exited non-zero (§ 5.3, Re-executed convergence): only the exit status crosses
  the process boundary, and no exit-code value is added.

Which runs take the step (ADR 0209):

- `upgrade --db <estate>` naming a registered estate, with no mode flag, is a plain run:
  it runs the install routine and the stats-store step under the agent hold, then the
  schema steps of that estate.
- A `--db` that attaches a transient estate takes the estate-only route: no install
  routine and no stats-store step, since install-wide work belongs to the machine's own
  estates.
- The up-to-date path (no newer release) takes the same agent hold as the convergence
  route, so every plain run has one shape whether or not a binary is placed. With
  `--no-restart` no route takes the agent hold (§ 5.3, Agent hold).
- The estate modes (`--db` with `--queue-only` or `--offline`) do not run it, since they
  upgrade one named estate and leave the agents running.

`install` does not run it: a fresh install creates the stats store at current,
and an older one is refused by its openers with `migrationRequired` until `mootx01
upgrade` runs.

| Today's step | Under ADR 0203 | Owner and gate |
|---|---|---|
| schema | schema step | LocusKit and PersistenceKit ladders, by schema version; the audit chronology repair becomes the PersistenceKit hop past the pre-full-HLC audit layout |
| matrix-records | schema step | GeniusLocusKit chain, by estate format; computed values it leaves blank go to the queues |
| retire-legacy-encryption-opt-out | schema step | by estate format |
| refresh-manifest | schema step for manifest fields; computed parts to queues | by estate format |
| pg-audit-layout-ladder and estate-id-schema-archive | one schema step, `pg-storage-layout`: PersistenceKit's storage layout upgrade on a PostgreSQL store, which runs the ladder, then the archive, and returns what the archive moved (ADR 0210) | PersistenceKit, by storage layout |
| (vector tier and sync side schemas, migrated at open today) | schema steps inside GeniusLocusKit's upgrade routine, through each kit's own upgrade routine (ADR 0210); `Corpus.migrate` calls SynapseKit's for a standalone corpus store | SynapseKit (vector ladder to 7, claims at 1, the former-id ledger move) and ConvergenceKit (CloudKit side schema to 11, Swift; Federation side schema to 8, both ports), each by its own ledger version |
| preference-table-migration | schema step | GeniusLocusKit, by estate format |
| vault-class-backfill | queue duty | owning kit |
| kg-fact-identity-backfill | schema step | LocusKit 10 → 19 hop |
| fact-source-regrade-repair | access-field repair: schema step; re-grade and fingerprints: queue duty | LocusKit, the hop to the estate format that added the write gate (1.16) |
| search-projection-backfill | queue duty | LocusKit |
| whole-record-vacuum | schema step | gated on a recorded pending mark, so a kill does not lose it |
| shared-content-reclaim | schema step | GeniusLocusKit, by estate format |
| recall-time-convergence | queue duty | LocusKit |
| ssc-facts-backfill | queue duty | GeniusLocusKit; the `upgrade-owed.json` debt record goes with it |
| dense-pooling-convergence | queue duty | CorpusKit |
| span-encode-backfill | queue duty | GeniusLocusKit |
| vector-reclaim | VACUUM: schema step on a recorded pending mark; row deletion: queue duty | SynapseKit |
| derivation-quality-rank-backfill | queue duty | GeniusLocusKit |
| canonical-payload-convergence | removed: the defect never shipped | none |
| model-packages-install | install routine | once per machine, not per estate |
| template-fact-reprojection | queue duty, run when the installed library changes | GeniusLocusKit |
| (corpus chunk stamps) | schema step inside `Corpus.migrate` 3 → 5; it checks for the stamp columns before it adds them | CorpusKit |
| corpus-counts-migration (Rust only today; vocabulary rows cleared, counts blobs set to the invalidation sentinel, reindex owed) | schema step inside `Corpus.migrate`, in both ports, for the clear and the sentinel; the rebuild of the counts is CorpusKit's queue duty; mootx01 keeps no step of its own (ADR 0209) | CorpusKit, by the counts store's version that needs the clear |
| (stats-store monitoring default, run in ObserverSink's `open()` today) | machine-level stats-store step, once per plain `upgrade` run, before the estates | ObserverSink, hop 6 → 7 by its ledger version |

Status: the table below and the route lists above describe today's code; the ADR 0203
conversion replaces them.

**Which steps keep a debt record.** Only `ssc-facts-backfill` keeps a record, because
every other step derives its work from the estate's own data each run. Rows 12 and 18
lose their VACUUM trigger after a kill (space only); row 16 consumes its trigger early
and recovers it at the next wire. (UC = `apps/mootx01/Sources/mootx01/Commands/UpgradeCommand.swift`, or the `UpgradeCommand+<member>.swift` a row names;
line numbers as of the small-files conversion, 2026-12-08.)

| # | Step | How it knows it has work | file:line |
|---|---|---|---|
| 1 | schema | ledger row plus format stamp | UC:737, :770-771, :811, :844 |
| 2 | matrix-records | glk_estate_format stamp through prepare(offlineUpgrade:) | UC:599/665; GLKMigrationCatalog+prepare.swift:38-78; GLKMigrationCatalog+runCompiledChain.swift:82-229 |
| 3 | retire-legacy-encryption-opt-out | no-encrypt marker | UpgradeCommand+retireLegacyEncryptionOptOut.swift:18 |
| 4 | refresh-manifest | estate.json against the current manifest | UpgradeCommand+refreshManifest.swift:77/92; EstateManifestRefresh.swift:44-57 |
| 5 | pg-audit-layout-ladder | hlc_packed column | UpgradeCommand+runAuditLayoutLadder.swift:15; PostgreSQLStorage.swift:254-312 |
| 6 | estate-id-schema-archive | pk_ relations | UpgradeCommand+runEstateIDSchemaArchive.swift:20; PostgreSQLArchive.swift:126-181 |
| 7 | preference-table-migration | manifest rows, config keys, import marker | UpgradeCommand+manifestFoldLine.swift:9; UC:1428; ManifestPreferenceFold.swift:51-62; PreferenceTableMigration.swift:81-124 |
| 8 | vault-class-backfill | rule match, bit 30 clear | UpgradeCommand+vaultClassBackfill.swift:12/18; VaultClassMarker.swift:39-65 |
| 9 | kg-fact-identity-backfill | KGFactIdentityBackfill rules | UC:952; KGFactIdentityBackfill.swift:109-218 |
| 10 | fact-source-regrade-repair | row tiers and fingerprints | UpgradeCommand+factSourceRegradeRepair.swift:24/79; FactSourceRegrade.swift:1096, :1230; AccessFieldRepair.swift:37 |
| 11 | search-projection-backfill | searchProjectionVersion | UC:1031; KGFactSearchProjectionBackfill.swift:84 |
| 12 | whole-record-vacuum | row counts before and after prepare (VACUUM trigger lost after a kill; space only) | UpgradeCommand+runWholeRecordVacuum.swift:17, :39-61, :87 |
| 13 | shared-content-reclaim | reclaimPending record | UC:1593; GeniusLocusKit+completeSharedContentReclaim.swift:48-91 |
| 14 | recall-time-convergence | LIKE pattern | UC:1391; UpgradeCommand+runRecallTimeConvergence.swift:17; RecallTimeConvergence.swift:51-72 |
| 15 | ssc-facts-backfill | NULL ssc_facts plus `upgrade-owed.json` | UpgradeCommand+runSSCFactsBackfill.swift:16; SSCFactsConvergence.swift; ConvergeDebtLedger.swift; SSCFactsBackfill.swift:42 |
| 16 | dense-pooling-convergence | basis frame version (trigger consumed early; recovered at next wire by digest-keyed coverage) | UC:1036, :1126-1147; CorpusContentEngine.swift:3500-3586, :1845-1853 |
| 17 | span-encode-backfill | bit 27 | UC:1164; SpanEncodeBackfill.swift:108-150 |
| 18 | vector-reclaim | retired rows, then VACUUM (trigger lost after a kill; space only) | UpgradeCommand+reclaimVectorRows.swift:35-48; UC:1585; VectorStore+ReclaimVectorRows.swift:26-102 |
| 19 | derivation-quality-rank-backfill | rank mismatch | UC:1285; DerivationQualityRankBackfill.swift:24-51 |
| 20 | canonical-payload-convergence | decode mismatch | UC:1321; CanonicalPayloadConvergence.swift:41-84 |
| 21 | model-packages-install | archiveSHA256 against models.json | UpgradeCommand+runModelPackagesInstall.swift:21; ModelPackageInstaller+Place.swift:19, :21, :58-64 |
| 22 | template-fact-reprojection | payload against library | UpgradeCommand+runTemplateFactReprojection.swift:29; TemplateFactReprojection+reproject.swift:8-94 |

Order: estate-only UpgradeCommand+EstateRoute.swift:17 .. UC:86; convergence UC:89-98.

**Shared-content reclaim (step 13).** The reclaim first admits the estate with GeniusLocusKit's online admission,
the one the install reuse uses. A stamp that is not current, or a storage layout that is older or absent, refuses it
there, before anything is written. It then normalizes the estate's geometry and opens it. It runs no layout upgrade
of its own: a failed step stops the upgrade, so the reclaim only ever runs after the schema step has brought the
file to the current layout. A PersistenceKit layout refusal raised later, at the open or the migrate, is a backstop
and is classified the same way. A refusal, from the admission or from PersistenceKit on an absent or older layout,
prints `  ✗ shared-content reclaim refused: <text>` with no "Completed changes remain applied" line, and the layout
text ends `; run mootx01 upgrade`. Any other failure prints `  ✗ shared-content reclaim failed: <error>` with its
advice. Both ports classify alike. Status: on develop the reclaim normalizes and opens without admitting first; that
changes with mootx01's `mx-corpus-migrate-in-upgrade`.

**A step's SynapseKit store open (ADR 0217).** When a step opens SynapseKit's `VectorStore` (vector-reclaim, and the
span-encode backfill's store) and the open meets PersistenceKit's frozen-schema refusal, the step reports it as a
refusal, not a failure. The refusal reaches the step as `SynapseKitError::SchemaStoreFailed` holding it where
SynapseKit made the open (Rust `VectorStore::open_shared`), and as PersistenceKit's error itself where the step made
the open (Swift). Either way the step reports GeniusLocusKit's `migrationRequired`, cause `kitSchema` (kit
`synapsekit`, the stored and required versions), the same mapping GeniusLocusKit uses (SYNAPSEKIT_SPEC I-10a), and
prints the step's refused line, `  ✗ <step> refused: <text>`, with no "Completed changes remain applied" line. Any
other open failure, `SchemaStoreFailed` with another cause included, prints the step's failed line with its advice.
It is a backstop: the step runs after GeniusLocusKit's upgrade routine has brought the store to its declared version,
so it is seen only when that routine was skipped or failed. Both ports classify alike.

**Re-executed convergence.** `upgrade` runs the convergence in the binary it placed,
with `--converge-only` (Swift `runConvergenceInNewBinary` and `finishChildConvergence`,
`UpgradeCommand.swift:2010 .. UpgradeCommand+finishChildConvergence.swift:19`, `UpgradeCommand.swift:1996-2008`; Rust `reexec_convergence` and
`after_reexec`, `upgrade/after_reexec.rs:6`, `upgrade/reexec_convergence.rs:11`). The child's outcome decides what
happens next:

- The child converged: success.
- The child could not be launched (the binary is missing, cannot run, or fails to
  spawn): the current image runs the convergence itself. This is the only fallback.
  Both ports first print one note, the same bytes, with `<cause>` the launch error:
  `Note: converging with the previous binary — the installed one could not run (<cause>).`
  (`UpgradeCommand+finishChildConvergence.swift:17`, `upgrade/after_reexec.rs:6`). A child that ran prints no note.
- The child ran and exited non-zero, or ended by a signal: a `child-convergence`
  failure (Swift refusal `childFailed(ChildExit)`, classified by
  `executeConvergenceChild`, `UpgradeCommand.swift:1985-1994`; Rust an owner cause holding
  the child's `ExitStatus`). Both render `exit status: <code>`, or `signal: <n> (<NAME>)`
  for a signal (the table above). The current image does not retry it, so a
  conversion the new binary refused is never run again by the older image, and the
  install routine's agents restart does not follow it (the agent hold's restart
  still does).

Only the child's exit status crosses the process boundary. The child's own typed
cause does not cross the exec, so the parent reports the status and not the owner's
error.

### § 5.4: Frozen serve

`--frozen` wins, else `MOOTX01_FROZEN=1` (`EstatePosture.resolve`;
`ServeCommand.swift:90`; `serve.rs:140-147`, where the flag is written into the
environment for the runtime's dispatcher). A frozen serve:

- refuses `--mount` (any value) with exit 1, before the `--in-memory` and HTTP
  refusals below and before the port hunt (§ 5.17, step 1). Without `--mount` it
  mounts nothing and ignores recorded mounts without a notice;
- refuses `--in-memory` with exit 1, after the frozen `--mount` refusal and
  before any catalog open, so it holds when `--db` names no estate. It comes
  before the frozen and HTTP refusal below. Nothing is written and stdout is
  empty. The stderr line is exactly:
  `mootx01 serve fatal: --in-memory cannot be combined with --frozen / MOOTX01_FROZEN=1 — a frozen serve requires an existing estate.`
  The line is byte-identical in both ports (Swift `ServeCommand.swift:95-98`,
  constant `frozenInMemoryRefusal` at `:45`; Rust `serve.rs:164-166`, constant
  `REFUSE_IN_MEMORY_FROZEN` at `serve.rs:670`). Tests: Swift
  `frozenInMemoryIsRefusedBeforeAnythingOpens`
  (`Tests/Integration/Mootx01CLIIntegrationTests/MultiEstateMountServeTests.swift:72`); Rust
  `frozen_in_memory_is_refused_before_anything_opens`
  (`rust/tests/multi_estate_mount/serve_posture_and_in_memory.rs:61`);
- is refused with HTTP (`--http` or `MOOTX01_HTTP_PORT`), exit 1, printing AriaMcpKit's shared
  line `EstatePosture.frozenHTTPRefusalLine(host:)` (Rust `EstatePosture::frozen_http_refusal_line`)
  with host `mootx01 serve` (`ServeCommand.swift:206`; `serve.rs:461-468`);
- never forwards to a live resident: it exits 1 when one answers
  (`ServeCommand.swift:242`; `serve.rs:439-447`);
- requires an existing estate. The in-memory case is refused early, above. An
  on-disk estate that is absent or zero-length is refused before the file is
  created. Rust refuses it in AriaMcpKit's SQLite open (`packages/kits/AriaMcpKit/rust/src/estate_registry/classify_sqlite_estate.rs:48-50`,
  `classify_sqlite_estate`, called by `open_sqlite_estate` (`open_sqlite_estate.rs:57`); text `FROZEN_SQLITE_FIRST_RUN_REFUSED`, `estate_registry/frozen_open_refusals.rs:12`). Swift refuses it after the catalog read and
  before the SQLite storage opens, at `ServeCommand.swift:279-282`, with the text
  `frozen serve requires an existing estate`; the file state is read first
  (`ServeCommand.isNewEstate`, `ServeCommand+NewEstate.swift:37`, read at `ServeCommand.swift:279`). "Absent or zero-length" is the product
  classifier's `.absent` and `.empty` (`EstateOpenPosture.fileState`, § 5.5). In Swift the estate must already be
  at the current format, and is never migrated: the stamp is checked by
  `requireCurrentEstateFormat` (`ServeCommand+RequireCurrentEstateFormat.swift:36`), called at
  `ServeCommand.swift:391` for every existing estate, frozen or live, before
  any write after catalog selection (§ 5.3) (Rust's stamp check is AriaMcpKit's `admit_estate_stamp`,
  `admit_existing_sqlite_estate/admit_estate_stamp.rs:4`, which asks GeniusLocusKit's `admit_stamp` with
  `compiled_floor()` on the online path and refuses a historical stamp as `MigrationRequired` with cause `FormatStamp`;
  `admit_existing_sqlite_estate` (`admit_existing_sqlite_estate_fn.rs:13`, called at
  `estate_registry/classify_sqlite_estate.rs:39`) calls it at `:43`, and `estate_registry/classify_postgres_estate.rs:24`
  calls it for PostgreSQL. Status: built in AriaMcpKit's stamp-ladder change, not yet on develop). The served estate is classified once,
  after the catalog read; each mount right before its own raw open (`ServeMounts.open`,
  through `openStorageAndWire`, `ServeMounts+OpenStorageAndWire.swift:23`). A first run then reads the database
  again right before its raw open: GeniusLocusKit's classifier mints a `NewEstateDatabase`
  token from the same path (`ServeCommand.mintNewEstateDatabase`, `ServeCommand+NewEstate.swift:60-67`,
  called at `ServeCommand.swift:373` and `ServeMounts+OpenStorageAndWire.swift:39`; an in-memory serve classifies its new storage,
  `EstateDatabaseClassifier.classify(storage:)`, `ServeCommand.swift:348-350`), and only that token
  lets the catalog's `createCurrentLayout` lay out and stamp the database. A file filled after the
  classification mints no token, and the first run is refused before the raw open with
  `mootx01 serve fatal: cannot create estate at "<path>": the database is no longer empty;
  nothing was created` (`ServeCommand.FirstRunDatabaseNotNew`, `ServeCommand+FirstRunDatabaseNotNew.swift:29-36`). A frozen serve is
  refused as a first run before the token is read;
- logs `EstatePosture.frozenLogLine`, byte-identical in both ports;
- spawns no detached dreamer or drainer, records no recall trace or reward
  mark, and refuses every mutating tool (the dispatcher's posture,
  ARIA_MCP_SPEC).

The resident daemon (`mootx01-daemon resident`, Swift) resolves the posture the same way, from
`MOOTX01_FROZEN` alone (it takes no flag), and refuses a frozen start before it binds port 4242 or
opens the catalog or estate: it writes the shared frozen and HTTP refusal line, with host
`mootx01-daemon resident`, to stderr, prints
`{"mode":"resident",...,"outcome":"startup-failed","reason":<that line>}` on stdout, and exits 1
(`FrozenResidentRefusal.swift`, called from `CommunityResidentMain.run`). Rust has no resident
host other than `mootx01 serve --http`, which the HTTP refusal above already covers. Tests: Swift
`CommunityResidentFrozenRefusalTests.frozenResidentRefusesWithoutWriting`
(`Tests/Integration/MootCommunityDaemonIntegrationTests/CommunityResidentFrozenRefusalTests.swift`);
Rust `serve_frozen_http_refuses_without_writes` (`rust/tests/integration/serve_frozen_http_refusal.rs`).

The frozen contract in § 4 I-2 is stated without qualification. Two deviations from it are open and
named in § 10.1 with their owners: the catalog open before a frozen serve can write (D-20), and a
Swift frozen stdio serve creates `queue.sqlite` (D-21).

### § 5.5: Migrations only through `mootx01 upgrade`

Each executing upgrade reads an instant at entry and passes it through its routes and
dispatcher to clock-dependent estate steps, including the schema step's audit repair and
estate-format stamps. Swift also passes it to every GeniusLocusKit open and store the upgrade's
steps make (the matrix step's `kit.open`, each later step's open, the reclaim and backfill stores),
to the matrix step's `GLKMigrationCatalog.prepare` (`createCurrentLayout` for a new database) and
`wireGLKSubstores`; Rust passes it to the matrix step and to every maintenance
open (`new_sqlite_for_maintenance_with_report_at`). A re-executed convergence child owns its own instant; no flag or environment
variable transports it. Swift's Gatekeeper quarantine timestamp is a separate file attribute,
not estate data (S-276, S-274; Swift `UpgradeCommand+run.swift:11`, `UpgradeCommand.swift:134-170`, `:624-641`;
Rust `rust/src/commands/wall_now_millis.rs:8`, `upgrade.rs:627`, `upgrade/matrix_records_upgrade_in.rs:10`, `upgrade/maintenance_registry.rs:9`).

`drain` reads the clock at its start; the estate open, migration, manifest refresh, wiring and the owed-drawer sweep use that
instant. Both ports' encode-status polls use it too (Rust `drain_statuses_at`, `rust/src/commands/drain/run_with.rs:133`;
Swift `drainStatuses(_:now:)`, `DrainCommand+settle.swift:145`). Each duty kind reads its own instant when its pass starts, and the basis retrain reads one for its enqueue and pay.
The encode-poll deadline is a wait cap (wall clock in Swift, monotonic in Rust), not the command's instant.

For a SQLite-backed record, the schema step skips an absent file without constructing
storage, and leaves a zero-length file (a new database to GeniusLocusKit's classifier) unopened
(Swift `UpgradeCommand.swift:768-773`; Rust `commands/upgrade.rs:652-661`),
printing `  ✓ schema: no LocusKit ledger row; schema <n> is created on the first open`; the
matrix step lays it out.
Otherwise it reads the raw LocusKit schema version and refuses an unsupported version before
repair. It then calls PersistenceKit's explicit audit-chronology repair before any
schema-capable open, ladder replay, migration or format stamp. A database with no tables
skips the repair, and only a zero-length file is new: a non-empty file with no tables is
neither new nor an estate, so the step refuses it before any stamp or schema write, printing
`  ✗ schema upgrade refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed`
with no retry advice (S-513; Swift `UpgradeCommand.swift:875-878`; Rust
`upgrade/step_refusal.rs:17`, returned at `upgrade.rs:776`, printed through `upgrade/step_refusal.rs:45`). Every populated database is repaired, including one
without a LocusKit ledger row. Only a file the repair ran on is stamped: one without a ledger
row and without a format stamp is then stamped 1.0, as a 1.0.x estate is, so the matrix step's
chain carries it to the current format in the same run (Swift `UpgradeCommand.swift:864-885`; Rust `upgrade.rs:627`). An owner refusal, such as an INTEGER-less packed HLC, missing audit
table or epoch-sentinel instant, closes or drops the storage and fails the step before
any later schema-capable open. If rows or indexes needed work, both ports print
`  ✓ schema: audit chronology repaired: <n> row(s) restored, <k> index(es) rebuilt`;
a no-op prints nothing. The refusal output and port differences are in § 5.3 (Swift
`UpgradeCommand.swift:711-718`, `:752-807`; Rust `upgrade/repair_audit_chronology_before_schema_open.rs:4`,
`:829-897`). Tests: `Tests/Mootx01CLITests/UpgradeAuditChronologyStepTests.swift`,
`Tests/Mootx01CLITests/UpgradeAuditChronologyRouteTests.swift`
(`foreignPopulatedEstateFailsClosedBeforeTheMatrixStep`),
`Tests/MootInstallerCoreTests/UpgradeCommandSourceTests+SchemaAndMigration.swift`, `Tests/MootInstallerCoreTests/UpgradeCommandSourceTests+RouteOrder.swift`,
`rust/src/commands/upgrade_audit_chronology_tests.rs`
(`the_schema_step_forwards_the_command_instant_to_the_repair`), `rust/tests/upgrade/`
and `rust/tests/upgrade_real_entry/foreign_estate.rs`
(`foreign_populated_estate_fails_closed_before_the_matrix_step`); the tableless-file refusal,
`Tests/Integration/Mootx01CLIIntegrationTests/UpgradeTablelessFileRefusalTests.swift` and
`rust/tests/integration/upgrade_tableless_file_refusal.rs`, which assert the refusal and that the file still
holds no table, no format row and no ledger row, never unchanged bytes: the raw open's WAL pragma is not an
estate write (S-518; § 5.3); the fixture vectors copy PersistenceKit's
`packages/kits/PersistenceKit/Tests/Conformance/historical_reserve12.flat.sqlite`.

**Step order.** For each estate, current or historical, the upgrade runs: stamp read and admission; the
audit chronology repair; the storage layout upgrade (`upgradeStorageLayout()` / `upgrade_storage_layout`);
the schema step's open; geometry normalization at the matrix step; GeniusLocusKit's migration chain;
`Corpus.migrate`; ConvergenceKit's upgrade routine; wiring. GeniusLocusKit runs the ConvergenceKit step
inside `continueUpgrade`, as it runs `Corpus.migrate` (GENIUSLOCUSKIT_SPEC, the upgrade entry gate). Inside the chain, the hops that need the corpus current call `Corpus.migrate`
themselves (the 1.0 → 1.1 hop before its drawer rebuild, the 1.19 → 1.20 hop first; GENIUSLOCUSKIT_SPEC, the
upgrade entry gate); the call after the chain serves an estate the chain did not move and writes nothing on a
current corpus. Every `Corpus.migrate` call in the upgrade is GeniusLocusKit's: `continueUpgrade` takes the
caller's QueueKit handle and passes it to `Corpus.migrate`, and `mootx01 upgrade` passes its handle to
`continueUpgrade` and makes no CorpusKit upgrade call of its own (ADR 0218). CorpusKit's upgrade routine stays after the chain and is not moved into the schema step: the 1.0 →
1.1 hop calls it only after that hop's own earlier steps, so on such an estate the corpus cannot be migrated before
the chain. The routine runs on the storage the estate's one admission read, under that admission (ADR 0209).
Admission refuses before any write. The order binds what happens to each store, not which
function runs each step: GeniusLocusKit's `continueUpgrade` may run the layout upgrade itself, as long as no
store is opened or migrated before its layout upgrade. `continueUpgrade` runs on the storage that admission
read (GENIUSLOCUSKIT_SPEC, the upgrade entry gate). Admission comes before `kit.open` and before any other
store open on that storage, in both ports: the matrix step admits the storage it opens, then opens the estate,
then continues. Status: Swift `matrixRecordsUpgrade` admits after `kit.open` until mootx01's
`mx-corpus-migrate-in-upgrade` is on develop. Geometry normalization comes after the audit
repair, because a rebuilt index can name `physical_time`, which only the repair adds; it runs at the matrix
step, because Rust normalization replaces the database file, which the schema step holds open. Normalization
runs only here: an online open of a current estate writes nothing (GENIUSLOCUSKIT_SPEC, the upgrade entry
gate). Pinned by Swift `UpgradeSchemaStepOrderTests` and the Rust `upgrade_schema_step_order` test target,
over the reserve-12 fixture.

`GLKMigrationCatalog.prepare` admits the estate by its format stamp, with no DDL
and no write, before anything opens it (`GLKMigrationCatalog.admit(storage:offlineUpgrade:)`
and `admitStamp`, Rust `admit_migration_chain` and `admit_stamp`). A runtime open
or an install passes `offlineUpgrade: false` and admits only a current stamp: a
stamped historical format is refused as `migrationRequired` with cause
`formatStamp` ("estate format <stored> requires migration to <required>; run
mootx01 upgrade with the estate stopped"). Only `mootx01 upgrade` passes
`offlineUpgrade: true`, which also admits a historical stamp the compiled chain
carries to the current format. A stamp below the compiled floor is refused as
`belowCompiledFloor` and a newer one as `unsupportedFuture`, whoever asks. Both chains refuse an unstamped estate as
migration required ("estate is initialized but carries no format stamp; run
mootx01 upgrade with the estate stopped") and never stamp it. Only a new
database is laid out and stamped current: GeniusLocusKit's classifier reads the
path before any store opens on it (`EstateDatabaseClassifier.sqliteFile(at:)`,
Rust `sqlite_file`; `classify(storage:)` for an in-memory store) and mints a
`NewEstateDatabase` token for an absent or zero-length file, and
`GLKMigrationCatalog.createCurrentLayout` (Rust `create_current_layout`) takes
that token. In Swift `serve` and its mounts, `drain`, `dream`, `reindex`,
`withOpenEstate` (`preference`, `facts`), the resident's estate host and the
matrix storage step mint it before their store opens and call
`createCurrentLayout` for a new database (`ServeCommand.swift:373`,
`ServeMounts+OpenStorageAndWire.swift:39`, `DrainCommand.swift:114`, `DreamCommand.swift:140`,
`ReindexCommand.swift:95`, `withOpenEstate.swift:53`,
`CommunityEstateHost+OpenEstate.swift:70`, `UpgradeCommand.swift:685`); in Rust
`provision_database` (`db create`, the preference commands; an absent or zero-length file only, and a non-empty
file is left as it is) does
(`db/provision_database.rs:31`, `:76`). In Swift only the upgrade's matrix storage
step passes `offlineUpgrade`. In Rust every `EstateRegistry::new_sqlite_for_maintenance_with_report_at`
open runs the offline chain: the matrix storage step, the later upgrade steps
(which open an estate the matrix step has already made current, so the chain
does nothing there), and `mootx01 reindex` (which opens it only after
`refuse_historical`, `reindex/refuse_historical.rs:27`, has refused a historical or missing stamp; a
new database passes it unread and the open lays it out, the chain does nothing for a
current one, and it refuses a stamp above `CURRENT` as `unsupportedFuture`), each inside a resident quiesce.
The matrix storage step runs in the resident quiesce: Swift
`runMatrixRecordsUpgrade` (`UpgradeCommand.swift:625-653`) calls
`UpgradeCommand.matrixRecordsUpgrade(configuration:identityKeyStore:now:)`
(`UpgradeCommand.swift:668-706`), which classifies the database before its storage opens
(`:1037-1042`) and runs `GLKMigrationCatalog.createCurrentLayout` for a new
database, else `GLKMigrationCatalog.prepare` with `offlineUpgrade: true`
(`:1051-1057`), then wires the GeniusLocusKit
sub-stores at `now` (`wireGLKSubstores`), whose composite open stamps the composite
ledger to the live `GeniusLocusKitSchema.version`, and returns the grant ids
the grant hop could not convert; Rust `run_matrix_records_upgrade`
(`upgrade/run_matrix_records_upgrade.rs:8`) calls `matrix_records_upgrade_in` (`upgrade/matrix_records_upgrade_in.rs:10`), which
opens the estate through `EstateRegistry::new_sqlite_for_maintenance_with_report_at`
at the command's instant
(`packages/kits/AriaMcpKit/rust/src/estate_registry/estate_registry_sqlite.rs:113`), whose open
(`open_sqlite` at `estate_registry/estate_registry_sqlite_open.rs:24`, calling `open_sqlite_estate` at `:52`) lays a new
database out with `create_current_layout` (`estate_registry/wire_sqlite_semantic_recall.rs:71`, in
`wire_sqlite_semantic_recall`, on the token `classify_sqlite_estate` minted,
`estate_registry/open_sqlite_estate.rs:57`) and runs `run_offline_migration_chain` on an existing one (`wire_sqlite_semantic_recall.rs:72`,
reached with `offline_upgrade` set), then wires the
GeniusLocusKit sub-stores through `wire_glk` (`estate_registry/wire_sqlite_semantic_recall.rs:77`), whose
composite open stamps the composite ledger the same way, and returns the chain's report;
`matrix_records_upgrade_in` returns that report's `grant_unreadable_ids`. The
matrix-records step carries the GeniusLocusKit chain to the current estate
format; the 1.16 -> 1.17 grant wire-form rewrite (R-42) is one hop of it, so a
successful step leaves the estate at the current format and the composite
ledger current.
`serve`, `drain`, the resident's estate host and, in Swift, every later
upgrade step open without it (`DrainCommand+settle.swift:55`, `CommunityEstateHost+PrepareExisting.swift:10`),
so a historical or unstamped estate is refused there: a serve exits 1, and the resident's
activation fails with `startup-failed` (`activation-failed: …`), which
`mootx01 status` quotes from the provider's exit report. The resident's estate-lifecycle
`inspect` and `open` report that refusal as `migrationRequired`, and a stamp newer than this
build as `blocked{format-unsupported}` (MOOTX01_CLI_INTERFACE § 13.4). Swift `serve` calls
`createCurrentLayout`, and writes the manifest, only for a new estate (`ServeCommand.swift:870-884`).
A new estate is one the product's file-state classifier
(`EstateOpenPosture.fileState`, over `EstateEncryption`'s `detectEstateFileState`) reports as
`.absent` or `.empty`. `.absent` includes a directory at the database path, which the
new-database classifier (`EstateDatabaseClassifier.sqliteFile(at:)`) then refuses before the
SQLite open, with `mootx01 serve fatal: estate format storage failure: the database path
<path> is a directory, not a database file`. A dangling symbolic link at the path is `.ciphertext`, not
`.absent`: the catalog's file check (`verifyFilesStayInside`) refuses it before the
classifier is consulted, and its target is never created. A zero-length main file beside a
non-empty `-wal` is not `.empty`: the classifier reads the `-wal` and reports `.ciphertext`, so
it is an existing estate, and a transient estate is refused by the at-rest posture before any SQLite
open, with both files left as they were. For an existing estate it
refuses every stamp that is not current at the format check
(`ServeCommand.swift:391`), before any DDL, ledger, stamp, manifest,
conversion, normalization, key-mint, `estate.pid` or other estate write. That guarantee
starts after catalog selection. The catalog open before it (`EstateOpen.catalog` -> `EstateCatalog.open`,
`EstateCatalog.swift:515-529`) creates the catalog when none exists and, under
`GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG`, runs legacy flat-layout adoption
(`FlatLayoutMigration.run`), which can create directories,
relocate keys and move a legacy flat estate's database, manifest and `estate.pid`. That
adoption is GeniusLocusKit-owned and open: it is part of the R-287 item 1 integrate set,
and this zone does not change it. The raw SQLite connection setup that precedes the check
is outside that guarantee too (§ 5.3). This is the Swift serve. The Rust serve and mounts are not described
here: their open still carries the migration prepare, and its removal is
sequenced separately under R-287 item 3. A Swift serve that refuses the stamp exits 1 with
`mootx01 serve fatal: cannot open SQLite estate at "<path>": <description>`, where
`<description>` is GeniusLocusKit's description of its refusal, unchanged: a missing stamp,
an older stamp (`migrationRequired`, cause `formatStamp`), a stamp below the compiled
floor (`belowCompiledFloor`) and a newer stamp (`unsupportedFuture`) each read as
GeniusLocusKit words them. This binary writes only the prefix and never its own copy of the
refusal text (D-24, ADR 0281). A mounted estate wraps
the same text (§ 5.17). A new database is laid out and stamped current by the open
that creates it (`createCurrentLayout`). A non-empty unstamped estate is never stamped
current: the chains refuse it, and `upgrade`'s schema step stamps it 1.0 so the matrix
step migrates it; a future format is refused as `unsupportedFuture`.

**Every other command on a non-current estate.** No mootx01 command other than `upgrade` opens an estate whose
storage layout is missing or older than current, or whose format stamp is not current. Every command that opens
an estate refuses one, reads included: `serve`, `drain`, `dream`, `reindex`, the stand-alone maintenance steps,
`preference` (`get` as well as `set`), `facts`, `jev-judge` and `recall-effort`. It refuses before any estate
write, with the run-`mootx01 upgrade` line, and exits 1. `status` is the one exception: it reads the admission
verdict only, opens nothing for writing, reports `migrationRequired` with the reason, and exits 0. `db delete`
reads only the estate id and never refuses on the layout or the stamp. The decision is made once, by
GeniusLocusKit's storage admission (GENIUSLOCUSKIT_SPEC, the upgrade entry gate), which maps PersistenceKit's
typed layout refusal; mootx01 calls it from its shared open and keeps no rule of its own. Status: not built.
GeniusLocusKit's storage admission is not on develop; until it is, mootx01's shared open carries the check as one
function, replaced by the call when the admission reaches mootx01's tree.

The matrix-records step reports the grants the 1.16 -> 1.17 grant wire-form
hop could not convert. The hop stamps the estate 1.17 regardless. Each such
grant keeps its legacy texts and stays refused at read, so it fails closed
until its owner re-issues it. Both ports print, after the success line, one
line per such grant id in the order the kit reports them, then one instruction
line. Swift renders them with `UpgradeCommand.grantReissueLines`
(`UpgradeCommand+grantReissueLines.swift:15`) and Rust with `grant_reissue_lines`
(`upgrade/grant_reissue_lines.rs:7`), byte for byte the same text:

```
  ⚠ grant <id> was not converted to the 1.17 grant format and is refused until re-issued
  ⚠ re-issue each grant listed above: issue a new grant with the same scope and lifetime to the same holder
```

`<id>` is the grant row's stored id as the kit reports it: the grant's UUID,
or `<no id>` for a row without one. A clean upgrade, or a rerun on an estate already
at the current format, prints neither line. The Rust ids are the kit's
`MigrationChainReport.grant_unreadable_ids`, the same ids the Swift kit
reports, so a row without an id is `<no id>` in both ports.

In Swift `mootx01 reindex --lane keyword` is not an offline-chain caller:
`GLKMigrationCatalog.prepare` runs without `offlineUpgrade`. In Rust it is one,
but only behind the pre-open stamp check described below, so the chain never
sees a historical or missing stamp. A stamped historical estate (below
`EstateFormatVersion::CURRENT`) is
refused with the fix-it text above, printed as `mootx01 reindex: keyword
reindex failed: matrix storage upgrade required; run mootx01 upgrade with the
estate stopped`, and the command exits 1. In Rust the stamp is read through a
raw handle before any open (`apps/mootx01/rust/src/commands/reindex.rs`,
`refuse_historical`), so a refused pass leaves the estate's main database file
byte-identical and quiesces no resident. In Swift the refusal comes from
`GLKMigrationCatalog.prepare` (run without `offlineUpgrade`; printed at
`ReindexCommand.swift:122-123`) inside the resident quiesce, so a refused Swift
pass stops and restarts a resident serving the estate. The byte-identical
guarantee is stated for Rust only. A non-empty unstamped estate is refused at the
same points with the migration-required text, `mootx01 reindex: keyword reindex
failed: estate is initialized but carries no format stamp; run mootx01 upgrade with
the estate stopped` (Rust `reindex/refuse_historical.rs:55`). A new (zero-length) database passes
Rust's check unread and is laid out current by the open (Swift `createCurrentLayout`,
`ReindexCommand.swift:95`, `:102-107`); a current estate reindexes. A stamp above
`CURRENT` is left to the existing open path, which refuses it as `unsupportedFuture`.

**Standalone corpus chunk stamps (R-322).** `mootx01 upgrade` has no chunk step of its own. A
standalone CorpusKit store at version 3 with a `chunks` table reaches version 5 through
`Corpus.migrate`, which GeniusLocusKit's `continueUpgrade` calls at its place in the step order above, with the
command's instant: CorpusKit's 3 → 5 bundle hop adds the three full-width stamp columns, fills
them by the backfill derivation, rebuilds `chunks`, re-creates `idx_chunks_hlc` and stamps 5,
in one transaction (CORPUSKIT_SPEC, the chunks schema paragraph and the backfill derivation). An
empty v3 store takes the same hop; a store at 5 is unchanged. A failed hop rolls the store back
to its v3 layout and ledger, and both ports print
`  ✗ matrix storage upgrade: migration failed, estate unchanged: <error>`, where `<error>` begins
`corpus migrate CorpusKit` (Swift `corpusMigrationFailureLine`, Rust
`corpus_migration_failure_line`). Only a CorpusKit migrate refusal from the matrix storage step
(`store unavailable: corpus migrate CorpusKit: <reason>`) takes that line, as
`  ✗ matrix storage upgrade: migration failed, estate unchanged: corpus migrate CorpusKit: <reason>`; any other
store-unavailable text takes the generic line. Status: CorpusKit's 3 → 5 hop is on develop in the
library's `Corpus.migrate`, but on develop the conversion is still mootx01's own `corpus-chunk-hlc`
step, run directly after the manifest refresh. mootx01 removes the step in both ports and makes no
`Corpus.migrate` call of its own: GeniusLocusKit's `continueUpgrade` runs it (the step order above).

**PostgreSQL estates.** `mootx01 upgrade` also acts on an estate whose backend is
PostgreSQL (`EstateBackend::Postgresql` in Rust; `.postgresql(connectionString:)` in
Swift).

*The step (ADR 0210).* One step, `pg-storage-layout`, runs PersistenceKit's storage layout
upgrade on the estate's `PostgreSQLStorage` with the run's admission (Swift
`upgradeStorageLayout(of:admission:)`, Rust `upgrade_storage_layout(storage, admission)`;
PERSISTENCEKIT_SPEC § Storage layout upgrade). That call runs the audit-layout ladder,
then the estate-ID schema archive, and returns the archive's moved entries; mootx01
calls neither part itself. On success the step prints what items 1 and 2 below print:
nothing from the ladder, and the archive's header and one line per returned entry when
the archive moved at least one (the names in those lines come from PersistenceKit's
public archive-schema and manifest-table constants). On failure both ports print
`  ✗ PostgreSQL storage layout upgrade failed: <error>` (for a failed open too), then
fail the step with PersistenceKit's error, kept typed, reported as a `pg-storage-layout`
failure (§ 5.3). It sits where the two steps sit today, on the same routes, and leaves
SQLite estates untouched. Status: on develop the two steps below run as steps of their
own, calling the public ladder declaration and the public archive helper; they leave
with the PersistenceKit firewall order and mootx01's caller change, which land together.

Today's two steps leave SQLite estates untouched. They run on such an estate, in this order,
after the manifest refresh and before the preference-table
migration, inside the resident quiesce of § 5.3. They run on every route that § 5.3's PostgreSQL step membership table
names, in both ports: the estate-only route, the up-to-date path and the convergence route
(the placed binary and its in-image fallback).

1. **R-35 audit-layout ladder.** Swift `PostgreSQLStorage.auditLayoutLadder()` applied
   with `migrate(to:)` (`UpgradeCommand.runAuditLayoutLadder`, `UpgradeCommand+runAuditLayoutLadder.swift:30 .. UpgradeCommand+runEstateIDSchemaArchive.swift:18`);
   Rust `persistence_kit::postgres::audit_layout_ladder()` applied with `Storage::migrate`
   on the opened `PostgresStorage` (`run_pg_audit_layout_ladder`, `upgrade/run_pg_audit_layout_ladder.rs:11`).
   It converts a Swift-layout `_storagekit_audit` (packed `hlc_packed`) to the Rust
   layout. It prints nothing on success. On failure both ports print
   `  ✗ PostgreSQL audit layout ladder failed: <error>` (Rust for a failed open too) and
   then fail the step with the owner's error, kept typed (Swift throws it; Rust returns it
   as `StepCause::Owner`). The upgrade reports it as a `pg-audit-layout-ladder` failure
   (§ 5.3).
2. **R-10 step 3 archive.** Swift `PostgreSQLStorage.archiveEstateIDSchemas()`; Rust
   `PostgresStorage::archive_estate_id_schemas()`. It moves the relations of each old
   `pk_<random>` estate-ID schema into the archive schema `moot_archive` of the estate's
   PostgreSQL database, and records each move as a row in `_moot_archive_manifest`. It
   deletes nothing and drops no rows: the archived table keeps its rows. N counts every
   entry the helper returns, so an index is its own entry: a table and its primary-key
   index are N = 2 and two lines. When N >= 1 it prints the header line below, then one
   line per moved entry, in the order the helper returns them. When nothing moved it
   prints nothing. On failure both ports print
   `  ✗ PostgreSQL estate-ID schema archive failed: <error>` (Rust for a failed open too)
   and then fail the step with the owner's error, kept typed, reported as an
   `estate-id-schema-archive` failure (§ 5.3) (Swift `runEstateIDSchemaArchive`,
   `UpgradeCommand+runEstateIDSchemaArchive.swift:35 .. UpgradeCommand.swift:620`; Rust `run_pg_estate_id_archive`, `upgrade/run_pg_estate_id_archive.rs:10`).

```
  ✓ PostgreSQL estate-ID schemas: moved N relation(s) into moot_archive (manifest _moot_archive_manifest); nothing deleted
    <sourceSchema>.<sourceName> -> moot_archive.<archivedName>
```

A second run prints nothing from either step and changes nothing. On success both ports
print the same bytes for the same input. On failure both print the same step line, whose
`<error>` is each port's own rendering of the owner's error, and then the typed
diagnostic of § 5.3. The steps' order inside the routes is the route lists of § 5.3:
the manifest refresh, then the ladder, then the archive, on every route.

Status: no GeniusLocusKit format step runs on a PostgreSQL estate in either port; every format step is
SQLite-only. `mootx01 upgrade` converts a PostgreSQL estate below this build's format the same way it
converts a SQLite one, and until it does, such an estate is refused at open and cannot be converted.

### § 5.6: Provider activation

`DaemonProvider.activate()` (`Sources/MootDaemonProvider/DaemonProvider+Activation.swift:13-109`)
runs, in this order:

0. **Proof-context refusal.** A production Keychain authority
   (`ProductionCredentialAuthority`) composed with a proof context throws
   `keychainFatal(.proofContextRefused)` (`:142-144`).
1. **Eligibility.** The process's own signed identity is read
   (`SecCodeEntitlementReadback`) and judged
   (`ProviderEligibilityJudge.swift:46-90`, `SecCodeEntitlementReadback.swift:6-11`): unsigned → `unsigned`; ad-hoc →
   `adHocSigned` (claims not examined); no team → `wrongTeam`; no App Group
   equal to `MootProductIdentity.Apple.appGroup` or its team-prefixed form →
   `wrongGroup`; no Keychain group ending in the shared access group suffix →
   `wrongGroup`; a matching group under another team's prefix → `wrongTeam`.
   The matched App Group spelling and the expanded Keychain group are carried
   forward; no group is a compiled-in literal.
2. **Root and hygiene.** The layout comes only from the App Group resolver:
   `<container>/Library/Application Support/MOOTx01/provider`, the descriptor
   beside it; a proof context is a UUID leaf under `provider/proof/`
   (`ProviderRootLayout.swift:95`). The provider directory is created 0700 and
   must be a directory owned by the effective uid with no group or other write
   (`SecureFiles.swift:15`).
3. **The lock.** `provider.lock` is opened `O_NOFOLLOW|O_CLOEXEC`, parent
   checked, regular file with link count 1, then `flock(LOCK_EX|LOCK_NB)`;
   contention throws `lockUnavailable` (`ProviderLock.swift:40`). The
   race loser stops here having made no further call. Every later step
   validates the lock proof, which dies with the handle.
4. **Installation root.** `InstallationRootAuthority.ensureRoot`
   (`InstallationRootAuthority.swift:87-140`, `DataProtectionKeychainAuthority.swift:6-18`): refuses a production authority
   under a non-production lock; reads the root; mints 32 random bytes only on
   `notFound`, adds, reads back and compares in constant time; a duplicate add
   is accepted only for identical bytes. Wrong length, missing entitlement,
   interaction required, unavailable and disagreement are fatal.
5. **Generations.** First activation writes (credential 1, provider 1,
   descriptor 0); every later one bumps the provider generation (`:175-183`).
6. **Estate open** through the injected `EstateLifecycleAuthority` (§ 5.9).
7. **Bind readback** through the injected `BindAuthority`.
8. **Publish**: bump the descriptor generation durably, seal, publish (§ 5.7).

A failure after the lock releases it before the error propagates (`:228-233`).
`shutdown()` removes only this provider's own descriptor, then releases the
lock (`:304-322`). `rotateCredential()` bumps the credential generation,
revokes sessions, re-proves estate and bind, bumps the descriptor generation
and republishes (`:254-300`); it never re-mints the root.

### § 5.7: Descriptor publication, generations and MAC domains

**Generations** (`GenerationStore.swift`). One record beside the lock,
`generations.v1`: `mootx01-provider-generations-v1 credential=<d> provider=<d>
descriptor=<d> sha256=<hex>`, atomically replaced, read through the full
hygiene matrix. A checksum or grammar failure is `torn`; an unopenable record
is `unreadable` (never reset to zero); a counter moving backwards is
`rollback`; a stale `expecting` is `mismatch`; `UInt64.max` refuses to advance
(`overflow`). Wire spelling is a decimal string with no sign and no leading
zero (`:35-64`).

**Publication** (`DescriptorPublisher.swift:89-135`, `DescriptorPublisher+Removal.swift:15-19`). The publisher refuses
unless: the lock proof is live; every fixed field equals its contracted
value (the provider, service, endpoint and auth key names equal their
`ServingProfile.mootx01` values; the schema version, auth protocol, contract
revision and MCP protocol version equal ServingLib's `FirstPartyAuthProtocol`
constants) and the MAC is the right length (`descriptorMalformed`); the bind readback equals the contracted endpoint's
host and port (`bindMismatch`); the estate proof names the descriptor's estate
(`estateNotReady`); the authenticator's capabilities equal the descriptor's and
include `authenticated-first-party` (`authenticatorIncomplete`). The record is
the schema-3 canonical JSON of 23 sorted keys, generations as decimal strings,
MAC as base64url without padding, then fsync and atomic rename. Port liveness
is never consulted. A schema-2 record does not decode and is treated as
foreign.

**Removal** (`:297-328`) reads through `O_NOFOLLOW` and unlinks only a record
with the same instance UUID and descriptor generation; anything else is
`left-foreign`.

**MAC keys.** Each is HKDF-SHA256 of the installation root with a distinct
info string:

| Key | Info | Salt | Source |
|---|---|---|---|
| descriptor (schema 3) | the descriptor domain of `ServingProfile.mootx01` | per ARIA_MCP_SPEC | ServingLib's `ProviderVersionVector.schema3MAC(descriptor:vector:installationRoot:profile:)`, called with `.mootx01` (`DaemonProvider+SealedDescriptor.swift:33-35`) |
| provider preference | `MOOTX01-PROVIDER-PREFERENCE-v1` | 32 zero octets | `providerPreferenceDomain.swift:10`, `ProviderPreference.swift:110` |
| handover lease | `MOOTX01-HANDOVER-LEASE-v1` | 32 zero octets | `HandoverLease.swift:26, 85-95` |
| migration grant | `MOOTX01-MIGRATION-GRANT-v1` | SHA-256 of the challenge transcript | `MigrationGrantEnvelope.swift:36`, `MigrationGrantEnvelope+MAC.swift:7-16` |
| migration receipt | `MOOTX01-MIGRATION-RECEIPT-v1` | 32 zero octets | `MigrationReceipt.swift:10`, `MigrationReceipt+MAC.swift:7` |

The migration challenge digest uses `MOOTX01-MIGRATION-CHALLENGE-v1`
(`MigrationChallenge.swift:17`). A preference record is read without the
lock and fails closed: unreadable, malformed, wrong-domain or MAC-invalid is
"no preference"; a write of an equal or lower generation is refused.

### § 5.8: Production composition

`CommunityResidentMain.runProduction` (`Sources/MootCommunityDaemon/CommunityResidentMain+runProduction.swift:23-268`),
reached through `mootx01-daemon resident`:

1. Pre-bind 127.0.0.1:4242 with a no-tool server, reserving the port before
   activation (`:154-171`).
2. Build the production authorities: `DataProtectionKeychainAuthority`, the
   estate host over the catalog's active record (`buildEstateHost`,
   from `:406`), `ProductionBind` reporting the reserved port, the session
   authority (`ProductionSessions`, from `:197`).
3. Activate the provider with `proofContext: nil`, capabilities
   `authenticated-first-party`, `resident-estate`, `tool-surface` plus the
   edition's extras, randomness from `SecRandomCopyBytes` (`:195-227`).
   Ineligible exits 2, lock lost 3, any other failure 1.
4. Start the first-party tool host when one is injected; failure shuts the
   provider down (`:233-241`).
5. Compose the six coordinator families through `makeCommunityDispatch`
   (`:249-274`), with sidecar state in
   `<configuration directory>/community-daemon` (`:387-394`).
6. Build the dispatcher (server name `ARIA_MCP`), the first-party auth server
   over the Keychain root provider for the eligibility's expanded group, the
   manager lane's password gate over the verifier in the state directory
   (§ 5.23), and the optional application service (`CommunityResidentMain+runProduction.swift:138-175`). No HTTP server
   is built here.
7. Build the model runtime configuration (`CommunityResidentMain+runProduction.swift:184-199`;
   `CommunityResidentMain+ModelRuntime.swift:18-55`). The activations' models run in the
   process's `mootai` child (§ 1).
8. Run `AriaResident.runResidentDaemon` in a task that a SIGTERM cancels
   (`:348-365`), until SIGTERM or a gate-liveness exit 75 (§ 5.2). The runner
   builds one host per estate and starts them in a task of their own, the
   default first and then each mount in order (a host that fails to start is
   named on stderr and the others go on, § 5.17 Host start and stop). At the
   same time it calls the serve closure that `residentServe` returns
   (`:623-652`) with the host roster, so serving never waits for a host start.
   A mount host writes its marker when it starts, so a mount marker can appear
   after serving has begun. That closure first installs the
   gate liveness exit (§ 5.2; `:636`), then starts the manager
   lane over the roster (`startManagerLane`, in
   `CommunityResidentMain+ManagerLane.swift`; § 5.23), builds the
   HTTP server over the roster through `makeResidentServer` (`:582-600`), with
   the gate as its manager setup window opener, and serves the socket reserved
   in step 1, so the first-party `mootx01/host/hosted-estates` method answers
   from the roster's live host statuses, which follow each host as it starts.
   When the serve returns, the closure stops the manager lane; the runner waits
   for the host starts to finish, then stops the hosts (the mounts, then the
   default), and then `runProduction` shuts
   down the application service, the tool host and the provider, in that order
   (`:368-371`).

Every startup failure after activation tears down what was started and exits
1 with a sorted-key `startup-failed` JSON line naming the reason; no partial
readiness is advertised.

**Rust** (S-529, S-530, S-531; R-364). The Rust resident serves the Community
endpoints from its own handler, behind AriaMcpKit's community hook:

- **Which serves.** Only the resident HTTP serve of an on-disk SQLite estate gets the
  handler; stdio, in-memory and PostgreSQL serves get none. Neither port serves the
  Community tools for a PostgreSQL estate: Swift's community host opens only SQLite
  (`CommunityEstateHost+OpenEstate.swift:74-77`).
- **The served estate.** The handler receives it through AriaMcpKit's `attach_estate`;
  there is no second open.
- **The tools.** The contract identity tool, the six estate-lifecycle tools, the six
  `moot_community_review_*` tools, the five `moot_community_lan_*` tools (§ 5.18) and
  the transfer family, with Swift's outputs and errors. They are served on the manager
  lane only (§ 5.23); no other Rust lane reaches them.
- **Identity** (S-531). `daemonInstanceID` is a new random UUID at each start and is
  never persisted. `estateID` is the served estate's GeniusLocusKit
  `EstateHandle.estate_uuid`.
- **Sidecars.** The folder is `community-daemon` under
  `EstateCatalog::configuration_directory()`, as in step 5. If it cannot be made, the
  resident refuses to serve with `daemon-state-directory-unavailable`, as Swift's does.
  Review sessions are kept in `review-state.json` there, keyed
  `<sessionID>@<unlock scope>`, with Swift's fields; transfer jobs in
  `transfer-jobs.json` beside them.
- **Bookmarks** (S-530). A bookmark argument is base64 of UTF-8 text holding an
  absolute `file:` URL, the second form Swift's daemon already reads
  (`CommunityBookmarkResolution.swift`). How such a URL maps to a Windows path is in
  the INTERFACE.
- **Transfer.** A Rust import or export holds the served estate's lock for the whole
  job, so the other Community tools wait until it ends.
- **Obsidian** (R-364, S-553). The six `moot_community_obsidian_*` tools keep Swift's
  contract, outputs and errors. Their state is kept in `obsidian-authorization.json`
  and `obsidian-state.json` in the sidecar folder above, in Swift's key form.
  `select_vault` reads the bookmark in the form above (a `/C:/...` path reads as a
  Windows drive path), and `vaultURL` echoes it unchanged. The sync coordinator exists
  only in a build with the `vault-resident-hook` feature, which runs VaultKit's resident
  service; any other build lists none of the six tools and gives Swift's
  no-coordinator answers. Known difference: Rust holds one lock across the whole sync
  start, so status never answers `starting`.

The community-1.1 fixtures bind the wire shape of the coordinators' bookmark calls (methods, argument and
result shapes, reason codes and scenario coverage; `Contracts/community-1.1/README.md:27-29`), not the
daemon's answer to their placeholder bookmark bytes, which are opaque (`:34`) and which the S-492 decode
(`CommunityBookmarkResolution.swift`) may deny (S-496).

**Contract 1.4.0 (ADR 0327).** The Community contract is version `1.4.0` (`Contracts/community-1.1/contract.json`,
`CommunityContractConstants.contractVersion`, Rust `CONTRACT_VERSION`). It adds the lifecycle reason code
`posture-mismatch`: when an estate's open is refused because its encryption posture does not match the request
(GeniusLocusKit `EstateOpenPosture.PostureMismatch`), the estate's lifecycle state is `blocked` with reason
`posture-mismatch`, and the refusal's description goes to the log. Status: the Swift daemon gives it; the Rust daemon
does not yet, since its posture check before the first write is still owed (§ D-23).

### § 5.9: Estate open order

`CommunityEstateHost.performOpen` (`Sources/MootCommunityDaemon/CommunityEstateHost+OpenEstate.swift:31-110`),
called once (concurrent callers share the in-flight open) from inside the
provider lock:

1. legacy app-layout check, when a legacy Application Support directory is
   configured (`:32-41`): for the registered default record, the posture check on
   the declared encryption (a manifest the catalog refuses throws
   `EstateCatalogError`), then the pending refusal (`CommunityAppEstatePending`,
   `:38-40`);
2. the sandboxed helper's creation-only readiness check, when no canonical
   database exists (`:42`);
3. the at-rest posture: registered records are encrypted and fail closed on a
   missing key, transient records are plaintext (`:43-47`);
4. the database classified before anything opens it (on a first run its parent
   directory created, then `EstateDatabaseClassifier.sqliteFile(at:)`, which mints the
   `NewEstateDatabase` token for an absent or zero-length file; a first run that mints
   none is refused before the open, `:48-56`), then SQLite storage over the record's
   database (`:57-61`);
5. runtime accounting, encoder settings and the bundled model resolver
   installed on the kit (`:70-73`);
6. `Estate.create` on a fresh record, then `kit.open` with federation on
   (`:77-80`);
7. recall settings installed; the default encoder provisioned on a fresh
   record (`:83-86`);
8. `GLKMigrationCatalog.createCurrentLayout` on that token for a new database, else
   `GLKMigrationCatalog.prepare` (online, § 5.5); the manifest refreshed, the GLK
   substores wired, the derived accelerators rebuilt, all at one `now` (`:87-97`);
9. the proof: estate UUID and the storage's schema version (`:101-103`).

The same order is pinned for the CLI's own opener by
`apps/mootx01/Tests/Fixtures/estate_open_steps.json` (§ 7.2).

**Encryption pending (R-32).** A registered SQLite estate whose file is plaintext
while a key exists for it opens plaintext, and the open reports the GeniusLocusKit
notice `encryption pending: run mootx01 upgrade` (`ENCRYPTION_PENDING_NOTICE`,
`estate_open_posture/encryption_pending_notice.rs:6`; `EstateOpenPosture.encryptionPendingNotice`,
`EstateOpenPosture+encryptionPending.swift:27`). `mootx01 upgrade` encrypts the estate with that key.
Each command prints the notice where its open is reported:

- `db list`: stdout, on the line under the estate's row, indented four spaces. Rust
  `commands/db/list.rs:3-19` (`list`, which calls `print_encryption_pending` at `:16`; that
  function, at `db/print_encryption_pending.rs:5-11`, prints the notice that `encryption_pending_notice` returns, at
  `db/encryption_pending_notice.rs:9-12`); Swift `DbCommand.swift:115-135` (`DbListCommand.run`, through
  `EncryptionPendingNotice.dbReport` at `EncryptionPendingNotice.swift:34`, printed at
  `DbCommand.swift:132`).
- `db open <name>`: stdout, the bare line after `Active estate set to '<name>'.`.
  Rust `commands/db/open.rs:3-18` (`open`, its notice printed at `:16`); Swift `DbCommand.swift:149-164`
  (`DbOpenCommand.run`, printed at `:433`).
- `serve`, `drain`, `dream`: stderr, as `mootx01 <command>: encryption pending: run
  mootx01 upgrade`, after the posture resolves and before the estate is opened. Rust
  `serve.rs:726-728`, `drain/run_with.rs:63-64`, `dream/run.rs:59`; Swift `ServeCommand.swift:735`,
  `DrainCommand.swift:100`, `DreamCommand.swift:126`, each through
  `EncryptionPendingNotice.commandLines` (`EncryptionPendingNotice.swift:52`).
The Rust `serve` line is printed by `runtime_estate_for_record`, which every mount
also passes through, so each mount prints its own notice, in set order (§ 5.17).

The check behind `db list` and `db open` is read-only. Rust asks
`EstateOpenPosture::encryption_pending(record)` (`commands/db/encryption_pending_notice.rs:9-12`, which calls
GeniusLocusKit's `estate_open_posture/encryption_pending.rs:38`). That check reads the file header and
lstats the key path, and it never loads, mints or restores a key. It is pending only
for a registered SQLite estate whose file is plaintext with something at the key
path beside it; a PostgreSQL estate is never pending. Swift asks
`EstateOpenPosture.encryptionPending(for:)`, which reads the Keychain item to confirm
that a well-formed key exists. It writes nothing and opens nothing with the key. A
failed check in `db list` or `db open` writes `warning: could not check encryption
posture for '<name>': <error>` to stderr, and the command still succeeds. A failed
check in Swift `serve`, `drain` or `dream` writes `mootx01 <command>: could not check
encryption pending: <error>` and the command goes on, because the posture resolve has
already decided the open. Rust has no such check for those three commands: the notice
reads the pending flag that the posture resolve already decided.

An estate whose manifest records `off` is never pending (ADR 0287): the check
answers false without reading a key, a Keychain item or the key path, and no
command prints the notice for it. Its posture reads as plaintext wherever
posture is shown. A registered estate created under Off prints the off form of
the creation notice, `mootx01 <command>: created estate '<name>' UNENCRYPTED at <dir>.`,
which carries no upgrade sentence because the upgrade makes no encryption offer for
it; `serve` prints it too when it creates an off estate. A plaintext creation keeps
the upgrade sentence. A transient estate gets neither form, off or plaintext: `serve`
prints only its transient line, as aria-mcp does (ARIA_MCP_SERVER_INTERFACE, plaintext
creation row), because a transient estate is never encrypted and has no upgrade
offer to point at.

**Rust serve memory lock.** The Rust serve asks the kernel to keep its memory out of
the swap file (`lock_memory_from_swap`, `rust/src/commands/serve.rs:306`). The lock is
best effort. It runs after the argv and catalog refusals above it (including § 5.17's
`--mount` refusals) and the mounts' manifest and live-resident checks, but before any
estate's posture resolves, which is the first point a key can load. A serve refused
before this call prints no lock warning. On macOS `mlockall` is not implemented and warns.

### § 5.10: No environment bypasses in production binaries

`mootx01-daemon` has no environment branch that skips activation, the lock
or Keychain custody. The headless contract path lives only in
`mootx01-daemon-contract-host`, which reads `MOOT_CONTRACT_TEST_ESTATE_DIR`,
`MOOT_CONTRACT_TEST_AUTH_ROOT_HEX` and `MOOT_CONTRACT_TEST_HTTP_PORT`
(`runContractHost` in `Sources/mootx01-daemon-contract-host/runContractHost.swift`) only in
a debug build. A release build of the host refuses at start, exit 1, before
reading any variable (`ContractHostRoot.resolve` in
`Sources/mootx01-daemon-contract-host/ContractHostRoot.swift`). The debug host writes its own
descriptor with the bound port, and composes through the same
`makeCommunityDispatch` over a transient record, and builds its HTTP server
through `makeResidentServer` over an empty host roster (§ 5.8). The production
resident reads
the environment only for `APP_SANDBOX_CONTAINER_ID`
(`CommunityResidentMain+EstateHost.swift:65`) and the resident tuning values
`AriaResident.httpMaxBodyBytes`, `brainTickMs` and `monitoringPollMs`
(`CommunityResidentMain+ModelRuntime.swift:34-36`), none of which bypasses custody. The
`race` shell mode exercises real eligibility with file-backed fake authorities
under a proof context, and the production Keychain authority refuses any proof
context (§ 5.6 step 0).

### § 5.11: Edition switch

The edition is decided when the binary is built, never by a setting:

- Swift: the Pro/Enterprise modules (`MootDaemonFederation`,
  `MootProductDock`, `MootFoundationModelsKit`) are compiled in or not.
  `mootx01-daemon` adds the `federation-sync` capability and the sync
  application service when `MootDaemonFederation` imports, and the
  `product-dock` capability and `ProductDock.shared` as first-party tool host
  when `MootProductDock` imports (`Sources/mootx01-daemon/main.swift:28-67`).
  Every descriptor-producing path (resident, race) makes the same capability
  claim. The required-model repository follows
  `canImport(MootFoundationModelsKit)` (`RequiredModels+Edition.swift:15-36`).
- Rust: `build.rs` sets `MOOTX01_BUILD_EDITION` to `enterprise` when the
  Enterprise-only Apple package is present in the source tree, else
  `community`; it selects the required-model repository
  (`rust/src/commands/required_models/edition.rs:16`). `MOOTX01_REPO` overrides the
  repository at run time in both ports.

### § 5.12: Federation and sync (Pro/Enterprise only)

`DaemonSyncService.enable` wraps the daemon's raw storage in
`SensitivityFilteredStorage` at the requested ceiling first and hands only the
filtered (or composed-from-filtered) handle to `engine.enable`; raw storage is
never passed to an engine, so integrity-hook writes on rows above the ceiling
never reach the outbox. A failed enable disables the engine before rethrowing
(`Sources/MootDaemonFederation/DaemonSyncService+Lifecycle.swift:41-75`).
`DaemonFederationService` applies the same filter at `.elevated` to the session
engine and to every probe engine (`DaemonFederationService+Session.swift:68-75`, the probe engines in `DaemonFederationService+EstateIdentity.swift:35-36`,
`+PeerRegistration.swift:48-49` and `+PairedPeers.swift:35-36`, `:72-73`). `endSession` closes the LAN relay channel first, then disables the
engine, so queued outbox entries are retained for the next session rather than
delivered after the user ended it (`DaemonFederationService+Session.swift:122-146`).

### § 5.13: Daemon shell modes

`DaemonShellMain.runCollecting` (`DaemonShellMain+Dispatch.swift:8`) accepts exactly
`self-report`, `census`, `resident`, `race --context <uuid> [--hold-ms <n>]`
and `owner-status`; anything else is usage (64). `self-report` prints the
canonical provider self-report. `census` is a read-only file-level census of
legacy default-estate candidates and the canonical location that prints class
labels, digests and a disposition, never a raw path, and creates nothing.
`resident` delegates to the injected loop or refuses with exit 4. `race`
takes a context name, never a path, caps `--hold-ms` at 60000 and never
touches the production Keychain. `owner-status` verifies the published
descriptor, version vector and preference with the installation root and
reports `healthy`, `absent`, `unauthenticated` or `incompatible`; every error
path reports `absent` or `unauthenticated`. `mootx01-daemon` hands every
argument to `DaemonShellMain.run` (`main.swift:69-73`); it has no model mode.

### § 5.14: Estate deletion

`mootx01 db delete <name> [-y|--yes]` disposes of a registered estate's identity
key when its UUID can be read, then removes its entries, install key, emptied
directory and catalog record. It is irreversible, and it is gated on the owner's
authentication, not on the operating-system administrator. Both ports run the same
checks in the same order, and nothing is touched before the last one passes:

1. The name must be registered (`rust/src/commands/db/delete.rs:29-31`;
   `Sources/mootx01/Commands/DbDeleteCommand+refuseUndeletable.swift:13-15`).
2. The name must not be `default`; that estate goes only with
   `uninstall --purge` (`db/delete.rs:32-34`; `DbDeleteCommand+refuseUndeletable.swift:16-18`).
3. The name must not be the active estate; `db open <other>` comes first
   (`db/delete.rs:35-37`; `DbDeleteCommand+refuseUndeletable.swift:19-21`).

   Steps 1 to 3 each refuse with one line, and that line is the whole message in
   both ports: Swift's ArgumentParser prints it after `Error: ` with no usage text,
   Rust prints it bare; both exit 1. The three lines are:

       no estate named '<name>' is registered. Run `mootx01 db list`.
       cannot delete 'default' (use uninstall --purge).
       '<name>' is the active estate; run `mootx01 db open <other>` first.

   The registered and active checks come from GeniusLocusKit's catalog remove check (Swift
   `EstateCatalog.checkRemove(name:)`, Rust `check_remove(&self, name: &str)`), called once, before
   step 1, so the catalog's own remove can give no refusal after data is gone (ADR 0310). `db delete`
   does not work out registered or active itself. The check's `unknownName` prints the step 1 line,
   and its `cannotRemoveActive` prints the step 3 line. The `default` check (step 2) runs as now,
   between them.

   Step 3a: the name must not be the only registered estate. The check's
   `cannotRemoveLastRegistered` prints GeniusLocusKit's text alone and exits 1, before the mount
   check, owner authentication and confirmation:

       cannot remove '<name>': it is the only registered estate

   Swift's ArgumentParser prints it after `Error: ` with no usage text, and Rust prints it bare.
   Status: the catalog remove check and step 3a are not built yet. `db delete` still runs its own
   checks, and the names may change when GeniusLocusKit builds the check.

4. The name must not be mounted (`rust/src/commands/db/delete.rs:38-40`;
   `Sources/mootx01/Commands/DbDeleteCommand+refuseUndeletable.swift:22-24`). The refusal is exactly this line, and is printed
   before owner authentication and confirmation, so a mounted estate never prompts
   for a password:

       '<name>' is mounted; run `mootx01 db unmount <name>` first.

   That line is the whole message in both ports: Swift's ArgumentParser prints it
   after `Error: ` with no usage text, Rust prints it bare; both exit 1. The active
   check (step 3) runs first, so the active estate keeps its own text.
5. Owner authentication (below) (`db/delete.rs:45-57`; `DbDeleteCommand+performDelete.swift:97-110`).
6. The typed confirmation, `yes` in any case, unless `--yes` was given
   (`db/delete.rs:58-69`; `DbDeleteCommand+performDelete.swift:112-117`). Anything else prints
   `Aborted.` and exits 0 with the estate intact, unless Rust cannot write the
   abort report (below).
7. The estate's directory is checked before anything is listed or removed.
   An existing path must be a real directory. The check lstats the directory
   path with any trailing separator dropped, so a link spelled `link/` is still
   seen as a link. A symbolic link, including a dangling
   link, is refused with exactly this message, where `<dir>` is that path:

       cannot delete estate '<name>': '<dir>' is a symbolic link, not an estate directory; nothing was removed and the link is left in place

   Any other non-directory there is refused with exactly:

       cannot delete estate '<name>': '<dir>' is not a directory; nothing was removed

   That line is the whole message in both ports: Swift's ArgumentParser prints
   it after `Error: `, Rust prints it bare; both exit 1. Either refusal removes
   nothing, the link or file stays, and the catalog record stays. Every
   inspection error refuses in both ports, a missing directory included (R-216),
   with exactly this message. `<dir>` is the path the check ran `lstat` on, in
   each port's lexical form: Rust takes the path's components, so trailing
   separators and `.` segments drop, and Swift takes `standardizedFileURL.path`.
   The listing, the entry removals, the re-list and the marker read in step 8 all
   use that same standardized directory, the one the guard checked. Swift lists
   and removes under `record.directory.standardizedFileURL` and reads the marker at
   `record.pidURL.standardizedFileURL`. Rust passes the same `components()` path to
   the guard, the marker read, the listing and the removals
   (`db/delete.rs:83-85`; `DbDeleteCommand+performDelete.swift:122-125`).
   `<cause>` is each port's own display of the OS error (Rust's `io::Error`
   display, Swift's `strerror`):

       cannot delete estate '<name>': could not inspect '<dir>': <cause>; nothing was removed

   On that refusal the key, any backup record and the catalog record stay.
   GeniusLocusKit's `verify_files_stay_inside` (`verifyFilesStayInside`) runs next
   and refuses a linked directory too; it stays behind the CLI check as the backstop
   (`db/delete.rs:86`; `DbDeleteCommand+performDelete.swift:126`).
8. No live resident may serve the estate. This check is last. It reads `estate.pid`
   in the checked directory, and when that marker names a live resident the delete
   refuses with exactly this line, where `<pid>` is that process's id, and exits 1:

       cannot delete estate '<name>': mootx01 process <pid> is serving it; stop that process and rerun; nothing was removed

   Nothing is removed: the key, any backup record, the catalog record and the
   identity key stay. A resident still serving after `db unmount` (§ 5.17) writes
   the same marker, so the check refuses it too. A marker names a live resident
   only when its pid is a live mootx01 process other than the running one, and its
   start token matches the recorded token
   (`rust/src/core/resident_marker/methods.rs:55-64`, `ResidentMarker::names_live_resident`;
   `ServeCommand+LiveResident.swift:33-36`, `ServeCommand.liveResident(pidURL:)`). A stale
   marker, with a dead pid, no start token or a token mismatch, is not a refusal.
   The marker is removed with the other entries. The helper `serve::live_resident`
   is at `rust/src/commands/serve/live_resident.rs:12-14`. Rust's check is at `db/delete.rs:87-97`
   and reads `directory.join(EstateCatalogNames::PID)`; Swift's is at
   `DbDeleteCommand+performDelete.swift:127-129` and reads `record.pidURL.standardizedFileURL`.

   After the eight checks and before anything is removed, both ports read the estate's
   UUID through GeniusLocusKit with a non-federating open (R-217 items 4-6; R-219
   item 7). The read makes no contact with the identity-key store, so it never mints
   an identity key. An absent or empty database file is refused by the read before
   any storage open, so nothing is provisioned. The read closes the estate before
   returning its UUID. When the UUID is readable, the delete then disposes of its
   identity key through GeniusLocusKit's one identity-key disposal surface. This
   step goes first so a rerun after a failed disposal can still read the UUID from
   the intact database. The identity key protects no data, so whatever remains
   stays readable after its disposal (R-33). An identity-key disposal error fails
   the delete with no estate entries, db key, directory or catalog record removed.

   Swift calls `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)` to delete
   the Keychain item with service `com.mootx01.estate.identity` and account the estate
   UUID. A missing Keychain item is not an error. Its disposal refusal is exactly:

       could not remove Keychain key for estate '<name>': <errors>. The catalog record is kept; rerun `mootx01 db delete <name>` to finish the removal.

   Rust calls `EstateCoordinator::dispose_estate_identity_key(estate_id, identity_folder)`
   to delete `<estate UUID>.key` in the per-user identity folder: `identity` under the
   configuration directory, named by MootProductIdentity `IDENTITY_FOLDER`. A missing
   key file is not an error. Its disposal refusal is exactly:

       could not remove identity key file for estate '<name>': <errors>. The catalog record is kept; rerun `mootx01 db delete <name>` to finish the removal.

   Swift's ArgumentParser prints its refusal after `Error: ` with no usage text;
   Rust prints its refusal bare. Both exit 1. `<errors>` is the disposal error's
   display in that port.

   An unreadable UUID does not block the delete. It skips identity-key disposal
   and writes one warning to stderr. Swift prints exactly:

       warning: could not read the identity of estate '<name>': <cause>; its signing key, if it has one, is left in the Keychain

   Rust prints exactly:

       warning: could not read the identity of estate '<name>': <cause>; its signing key, if it has one, is left in '<dir>'

   `<cause>` is the read error's display, and `<dir>` is Rust's identity folder.
   The delete continues and ends with `Estate '<name>' deleted.` after the remaining
   removal steps succeed. If either port cannot write the warning, it refuses
   before any entry, db key, directory or catalog record is removed, with exactly:

       could not report that the identity of estate '<name>' could not be read: <cause>

   Swift throws `DbFailure`; ArgumentParser prints it after `Error: ` with
   no usage text. Rust prints the refusal bare. Both exit 1 and leave the estate
   intact; Swift does not ignore SIGPIPE, so a stderr pipe closed by its reader
   ends the Swift process by that signal first, estate likewise intact. `<cause>`
   is each port's display of the write error: Rust's `io::Error`, Swift's
   `strerror` for the `errno` captured when `fputs` returns `EOF`.

   After the identity-key step, both ports run R-216's order: the estate's entries,
   then its db key and any backup record, then the emptied directory, then its
   catalog record (R-33: files first, then the db key, and a key outlives nothing it
   protects). The emptied directory stays until the db key is gone, so a rerun
   after a db-key removal failure finds it and finishes. `db create`'s cleanup for
   a minted key runs the same directory check, with the refusal unframed (no
   `cannot delete estate` prefix); its order is in the `db create` cleanup paragraph
   below this list.

   Rust's `remove_estate_files_then_key` removes every entry in the estate's
   directory except `db.key`; a link is unlinked, never followed. Db-key removal
   follows through PersistenceKit's re-export of EstateEncryption's `remove_install_key`
   (`packages/libs/EstateEncryption/rust/src/remove_install_key.rs:64`). That call re-lists the
   directory first and refuses while anything but `db.key` remains (R-45), with the
   re-list text given below; that refusal removes no db key. Once the re-list is clean,
   the call removes the key file, then its backup record and staging files, before
   the helper removes the empty estate directory. The db key and backup record stay on
   a directory refusal or a failure removing non-key entries, both before the db-key
   step. Later failures are phase-specific: a backup-unlink failure can follow
   removal of `db.key`, and a root-removal failure can follow removal of both the
   db key and backup record. No later failure is promised to retain a db key or backup
   record already removed.

   After identity-key disposal or the unreadable-UUID warning, Swift removes the
   estate's entries, then re-lists the directory (below), then disposes of the
   Keychain db key, then removes the emptied directory, then removes the catalog
   record. A db-key disposal error uses the same Keychain refusal text as an
   identity-key disposal error:

       could not remove Keychain key for estate '<name>': <errors>. The catalog record is kept; rerun `mootx01 db delete <name>` to finish the removal.

   Swift's ArgumentParser prints this after `Error: ` with no usage text and
   exits 1, matching Rust's exit 1. The rerun authenticates the owner again,
   finds the emptied directory, warns that its UUID is unreadable, disposes of
   the db key, and removes the directory and the record.

   The re-list (R-33) runs in both ports after the estate's entries are removed and
   before the db key is disposed of. It refuses when the directory still holds an entry
   that is not the db key: any entry in Swift, whose db key is a Keychain item, and any
   entry other than `db.key` in Rust. The refusal leaves the db key, the backup record
   and that entry in place; the entries removed before the re-list stay removed.
   Both ports use one text. `db delete` prints it in full as:

       cannot delete estate '<name>': the estate's files are removed, but its key could not be removed: install key at <path> was not removed: its directory still holds <entry>. Nothing was changed. Remove the estate's files first, then remove the key.

   `<path>` is the path the key is keyed by. In Rust that is `<dir>/db.key`. In
   Swift it is the estate's database file path, which the Keychain item is keyed
   by. `<entry>` is the entry with the lowest raw name bytes. A name that is not
   UTF-8 is converted lossily for display in both ports: Rust uses `to_string_lossy`,
   and Swift uses `String(decoding:as:)` with `UTF8`. `Nothing was changed` refers
   to the re-list alone.

   A directory not found when the re-list opens it is treated as empty in both
   ports (Rust `NotFound`, Swift `ENOENT`); this does not relax the earlier directory
   guard. Any other listing failure refuses before db-key disposal, keeping the db key,
   any backup record and the catalog record, with this text under the same framing:

       cannot delete estate '<name>': the estate's files are removed, but its key could not be removed: install key at <dir> is unavailable: list the key directory: <cause>

   Here `<dir>` is the estate directory in both ports, and `<cause>` is each port's
   own display of the OS error, as for the directory guard: Rust's `io::Error`
   display, Swift's `strerror`. Entries removed before the re-list stay removed.

   Both ports keep the catalog record until the estate's files, db key and any
   backup record are gone. For helper failures, once the failure's cause is
   resolved, a second `db delete` authenticates again and finishes the removal.
   Directory refusals are excluded from this partial-removal retry contract:
   they remove nothing. The post-helper `catalog.remove` edge stays as written
   (R-216) and holds in both ports: if it fails after the directory has been
   removed, the directory is already gone, and a rerun refuses at `could not
   inspect` rather than completing the catalog removal. That is a catalog failure,
   not a helper failure.

   A directory that is really gone is refused, on a first delete or on the rerun
   after a `catalog.remove` failure, and removes nothing. To remove its record,
   the owner creates an empty directory at `<dir>` and reruns
   `mootx01 db delete <name>`. That rerun finds the empty directory, disposes of
   the key, removes the directory, and removes the record, and that is a
   deliberate act: the rerun disposes of the key, so any of the estate's
   encrypted files left elsewhere can no longer be decrypted.

   Both ports print exactly `Estate '<name>' deleted.` on success, after the
   catalog record is removed.

   **Rust-only report-write failures.** Rust's `delete` writes the success and
   abort lines through `report: &mut dyn Write`. If writing the success report
   fails after the catalog record is removed, Rust prints this error on stderr
   and exits 1; the estate is already deleted:

       estate '<name>' was deleted, but its report could not be written: <e>

   If writing the abort report fails, Rust prints this error on stderr and exits
   1; the estate is untouched:

       could not report that deletion of estate '<name>' was aborted: <e>

   `<e>` is the write error's display. Swift reports through `print`, which has
   no error-return path.

   Neither port has a success line for an absent directory: an absent directory
   is refused, as above. The port difference that 2.59.6 stated for an absent
   directory is withdrawn (R-216).

   Rust's check and removal order are at `rust/src/commands/db/delete.rs:16-114`. The
   registered, default, active and mounted checks are at `:29-40`, owner
   authentication at `:45-57`, confirmation at `:58-69`, the guard call at
   `:83-85`, `verify_files_stay_inside` at `:86`, the live-resident check at
   `:87-97`, the UUID read and identity-key disposal at `:98-107`,
   `remove_estate_files_then_key` at `:108-109`, `catalog.remove` at `:110` and
   the success line at `:111-113`. The UUID reader `read_estate_id_for_delete` is
   at `db/read_estate_id_for_delete.rs:7-37`. The guard `refuse_unless_estate_directory` is at
   `db/refuse_unless_estate_directory.rs:8-23`; `remove_estate_files_then_key` is at `db/remove_estate_files_then_key.rs:18-53`; the
   create-cleanup test seams are at `db/create_cleanup_hooks.rs` and `db/create_cleanup_hooks/`. Swift's guard
   `refuseUnlessEstateDirectory` is at `EstateDirectoryRemoval.swift:18-32`, called at `DbDeleteCommand+performDelete.swift:122-125`
   and rethrown as `DbRefusal`. `performDelete` is at `DbDeleteCommand+performDelete.swift:75-173`:
   the catalog refusals at `:94` (`refuseUndeletable`, `DbDeleteCommand+refuseUndeletable.swift:12-26`), the authentication and confirmation at `:97-117`, the guard at `:122-125`,
   `verifyFilesStayInside` at `:126`, the live-resident check at `:127-129`, the UUID
   read through `readEstateID` (`:660-695`, called at `:614`), identity-key disposal
   at `:623-629`, entries through `removeEstateEntries` (`:731-750`, called at
   `:634`, standardizing at `:735`), the re-list through `refuseUnlessKeyDirectoryIsEmpty`
   (`:756-788`, called at `:635`, standardizing at `:757`), the db key through
   `disposeKey` (`:641-645`), the emptied directory through `removeEmptyEstateDirectory`
   (`:792-798`, called at `:648`), then the catalog record at `:652` and the success
   line at `:653`. The error types are `EstateDirectoryRemovalFailure` (`:801-804`),
   `EstateDirectoryRefusal` (`:807-810`), `DbRefusal` (`:815-822`) and
   `DbFailure` (`:827-834`).

**Path-name precondition (R-233).** `db delete` and the minted-key cleanup in `db create`
check the estate directory and then remove it by path name, in both ports. A user who can
write the estate directory's parent, or any directory above it, can replace the directory
with a link between the check and the removal, and the removal then runs through that link.
That is the residual, and neither port checks for it. The precondition is therefore that no
user other than the owner may write the estate directory's parent or any directory above it.
The default estates directory is under the owner's home directory. An estate directory placed
where another user can write its parent is outside this contract.

**Writers without a marker (R-242).** Some writers leave no marker: a stdio `serve`, a
one-shot command, or a resident that starts after the live-resident check (step 8) has
run. If such a writer creates a file in the estate directory after the re-list, the key
is still disposed of, the removal of the emptied directory fails, and the catalog record
is kept. That file can no longer be read, because its key is gone. A rerun after the
writer exits finishes the removal by name. The precondition is therefore that every
process using the estate is stopped before the estate is deleted. Neither port checks
for a writer without a marker.

**`db create` cleanup (both ports, parity with Rust).** A `db create` that fails
after it made the estate directory runs cleanup. Cleanup is parity, not a guarantee
for every key origin and every failure phase: it removes what the key origin allows,
and both ports take the same branch for the same origin.

- **Minted key** (the provider returned origin `minted`, so this create made the
  key). In both ports, cleanup runs `db delete`'s db-key removal order: the directory
  guard, then the estate's entries, then the re-list, then the db key, then the emptied
  directory. Create does not open an estate with federation and has no identity key
  to dispose of (R-219). The guard refuses every inspection error, a missing directory included,
  and a refused guard removes nothing. The refusal is the `db delete` guard text
  without the `cannot delete estate '<name>': ` framing, reported after `Cleanup did
  not finish: ` (R-216). A re-list that finds an entry refuses with the same text as
  `db delete`, under the create framing:

      could not prepare estate '<name>': <error>. Cleanup did not finish: the estate's files are removed, but its key could not be removed: install key at <path> was not removed: its directory still holds <entry>. Nothing was changed. Remove the estate's files first, then remove the key.

  The key, any backup record and that entry stay. The same raw-byte selection and
  lossy display of `<entry>` apply. A directory not found when the re-list opens it
  is treated as empty (Rust `NotFound`, Swift `ENOENT`). Any other listing failure
  keeps the key and any backup record and uses the same failure text under the
  create framing:

      could not prepare estate '<name>': <error>. Cleanup did not finish: the estate's files are removed, but its key could not be removed: install key at <dir> is unavailable: list the key directory: <cause>

  `<dir>` is the estate directory in both ports, and `<cause>` is each port's own
  OS-error display (Rust's `io::Error` display, Swift's `strerror`), as above. The
  sub-bullets below give each port's anchors.
  - Swift (`performCreate`, `failClosed` at `DbCreateCommand+performCreate.swift:83-106`) runs the
    shared guard `refuseUnlessEstateDirectory` (`EstateDirectoryRemoval.swift:18-32`), then
    `removeEstateEntries`, then the re-list `refuseUnlessKeyDirectoryIsEmpty`
    (`EstateDirectoryRemoval.swift:63-95`), then `disposeKey` for the Keychain key, then
    `removeEmptyEstateDirectory`; that sequence is at `DbCreateCommand+performCreate.swift:87-92`. A
    failed guard, entry removal or re-list skips disposal and the directory. A
    disposer error is reported as incomplete cleanup, and the directory is kept. The
    minted origin is recorded at `DbCreateCommand+performCreate.swift:112`, before the writer runs.
  - Rust (`create`, `fail_closed` at `db/create.rs:73-99`) runs
    `remove_estate_files_then_key` (`db/remove_estate_files_then_key.rs:18-53`), in this order: the directory
    guard; every non-`db.key` entry, where a failure to inspect or remove an entry
    stops the run; `db.key` through `remove_install_key`, which re-lists the directory
    first and refuses while anything but `db.key` remains, then removes the key file
    and then the backup record and staging files; then the empty directory. A
    refusal, or a failure inspecting or removing a non-key entry, keeps the key and
    backup record. A backup-unlink failure can occur after `db.key` has been
    removed. A root-removal failure can occur after the key and backup record have
    been removed. The minted origin is recorded at `db/create.rs:111`.
- **Any other origin, or a provider that throws.** Neither port runs the directory
  check, and neither explicitly disposes of the Swift Keychain key or the Rust backup
  record. Swift removes the directory (`DbCreateCommand+performCreate.swift:95`). Rust removes it with
  its contents (`remove_dir_all`, `db/create.rs:81`), so a restored local key file in the directory can be
  removed with them; the restored key's backup record is kept. Non-minted
  backups are retained. A throwing provider never records an origin, so it takes
  this branch.

A cleanup that completes ends with the original error and `Nothing was created.`
That phrase refers to the estate directory, and to the key for a minted origin that
was disposed of with it. It does not say that a non-minted key or backup record is
unchanged. A cleanup that does not finish ends with the original error,
`Cleanup did not finish:`, and the remaining detail: a refused path, an entry that
could not be inspected or removed, an entry that the re-list finds, a key or
backup-record failure, or the empty
directory.
`Nothing was created` never appears in that case.

The default estate, the active estate and a mounted estate are refused before any
prompt, so a refused name never asks for a password.

**`--yes` skips only step 6.** No flag, environment variable or non-interactive
mode skips step 5.

**Authentication per port.**

- Rust (every OS): the owner's secret-tier password. `verify_owner`
  (`rust/src/core/unlock_authority/verify_owner.rs:25-43`) reads the install's tier
  passwords (§ 5.15), prompts once on the controlling terminal with echo off,
  and compares against the stored salted hash. The password is the same one
  `mootx01 unlock secret` takes, and it comes from the terminal only, never
  from stdin. The command refuses, and removes
  nothing, in these cases: the install has no secret-tier password (the
  message names `mootx01 db set-password secret`); the password is wrong; the
  password file is corrupt or unreadable (a corrupt file is never read as "no
  password"); the password cannot be read, including when no controlling
  terminal is available: the refusal names the terminal, and no prompt is
  printed first.
- Swift (macOS): LocalAuthentication approval at tier `secret`
  (`performDelete`, `DbDeleteCommand+performDelete.swift:75`, through the
  `UnlockAuthority` protocol, `Sources/mootx01/UnlockAuthority.swift:40`;
  production uses `LocalAuthenticationAuthority`). A cancel or an error prints
  a message and exits 1, and nothing is touched. The secret tier is used
  because the estate holds rows of every tier.
- Swift (other platforms): `db delete` runs the four checks of steps 1 to 4 first,
  through `refuseUndeletable` (`DbDeleteCommand+refuseUndeletable.swift:12-26`, called at `DbCommand.swift:207`), and then
  refuses for lack of owner authentication (`DbCommand.swift:208`). A typed
  confirmation alone is not offered as a substitute. The catalog is read, and created
  on first use as in Rust; no estate file or key is touched. The refusal is
  `DbRefusal`: ArgumentParser prints its text after `Error: ` with no usage text, and
  the exit is 1, as for the other `db delete` refusals above.

**Security boundary.** The gate stops a person who does not hold the owner's
account: someone at an unlocked terminal without the secret-tier password
(Rust), or without the owner's approval of the system prompt (Swift). The
Rust password comes from the controlling terminal and never from stdin, so
piped input cannot stand in for it; with no terminal the command refuses
(§ 5.15). On the
Rust port it holds only once a secret-tier password is set: while the secret
tier is sealed, `db delete` refuses, but `db set-password secret` asks for no
current password (§ 5.15), so anyone at the owner's account can set one and
then delete. The same holds for `unlock` on a sealed tier. It does
not stop a process running as the owner. That process can already delete the
estate directory directly, and on the Rust port it can also delete or replace
the password file, which removes the gate. The password has no recovery path
(ADR-025): a forgotten password is replaced by deleting the file and setting a
new one, which is itself an owner-account action. The boundary is the same
user account, not the machine.

### § 5.15: Tier passwords (Rust)

The Rust port authenticates the sensitivity tiers with two passwords, one for
`restricted` and one for `secret`. They are set, changed and consumed as
follows (ADR-025).

**Scope.** The passwords belong to the install, not to an estate. They live in
`<configuration directory>/sensitivity_hashes.json`
(`rust/src/core/sensitivity_hashes/hashes_path.rs:10`, `hashes_path`). Registering or
deleting an estate never writes or removes the file (`db delete` only reads
it); `db create` writes it only when it
prompted for a tier password (below). Every estate on the install shares the
two passwords.

**File.** JSON with `version` 1 and, for each tier that has a password, a salt
and a PBKDF2 hash (260 000 iterations, `PRODUCTION_PBKDF2_ITERATIONS`,
`sensitivity_hashes/constants.rs:25`). Each tier is optional; a file holding all four
legacy keys loads with both tiers set. A write goes to a staging file that is
always freshly and exclusively created owner-only (a stale file or a symlink at
the staging path is removed first, never written through), `create_owner_only`
(S-558, S-559): on Linux and macOS with mode 0600 and `O_NOFOLLOW`; on Windows with an
access list given at creation that names the user the process runs as as owner
and only entry, inheritance off, never applied afterwards. A staging file that
cannot be made owner-only fails the save with that error, and no plain create
takes its place. The staging file is renamed into place, keeping its list, so a
reader sees the old file or the new file, never a partial one (`save`,
`:272-287`). An unknown version, a half
pair, bad hex or a wrong length is a corrupt file; the commands below refuse a
corrupt file and never overwrite it.

**Sealed state.** A tier with no password is sealed: `unlock` for that tier
refuses with a message naming `mootx01 db set-password <tier>`
(`rust/src/commands/unlock/run_unlock.rs:44`), and `db delete` refuses (§ 5.14). A sealed tier
stays sealed until its password is set. No default password exists.

**Setter.** `mootx01 db set-password <restricted|secret>`
(`rust/src/commands/db/set_password.rs:7-33`, parsed at `rust/src/cli/parse_db.rs:100`):

- When the tier already has a password, the command asks for the current one
  first; a wrong current password changes nothing.
- It then asks for the new password twice. An empty entry or two entries that
  differ change nothing.
- It changes only the named tier; the other tier is preserved.
- A corrupt password file is refused and left as it is.
- `private` is not accepted here; the tier names are `restricted` and
  `secret` (`unlock` keeps `private` as an alias for `restricted`).

**Create-time prompting.** `mootx01 db create <name> [--no-encrypt]
[--no-sensitive-tiers]` settles the tier passwords before it creates
the estate (`settle_tiers`, `db/settle_tiers.rs:6-51`; mode chosen in `run`,
`db/run.rs:3-43`):

| Condition | Behaviour |
|---|---|
| `--no-sensitive-tiers` | Sets nothing, does not read the password file, creates the estate, prints a notice that each tier with no password stays sealed until `mootx01 db set-password restricted\|secret`. |
| stdin is a terminal, a tier has no password | Prompts on the controlling terminal, twice, for each such tier, one after the other, and saves the file once the estate exists, before it is registered. A refused entry (empty, mismatch, unreadable) or a corrupt file creates nothing. If registration then fails, the estate is removed but the saved passwords stay: they belong to the install. |
| stdin is a terminal, both tiers set | No prompt. |
| stdin is not a terminal, no flag | Creates the estate with the tiers still sealed and prints a notice naming the sealed tiers and `db set-password`. No password is read, from stdin or from the terminal. |

The create-time flag and the setter are the only places a Rust password is
set. `install` does not set them.

**Terminal.** Every tier-password read (`db set-password`, the create-time
prompts, `db delete`, `unlock`) takes the password from the controlling terminal
and never from stdin: `/dev/tty` on Unix, `CONIN$` on Windows
(`read_password_line`, `unlock_authority/read_password_line.rs:33`). Echo is off on both. With no
terminal the read refuses before any prompt is printed, with an error that says
the password is read only from a terminal, so piped input is never consumed as a
password. A terminal whose echo cannot be switched off is refused rather than
read with echo on.

Two limitations are accepted. No signal or console-control handler is installed,
so a process killed mid-read (Ctrl-C) leaves echo off on that terminal until it
is reset (`stty echo`, or a new console on Windows). On Windows the password
bytes arrive in the console's input code page; a non-ASCII password that is not
valid UTF-8 there is refused, so a tier password set and verified under
different input code pages does not match.

### § 5.16: Empty or absent estate file

EstateEncryption classifies a zero-length regular file at the estate path, with
nothing in its `-wal` or `-journal`, as `empty` (R-38). It holds no data and
SQLite opens it as a fresh database, so this package treats it as a new
estate, the same as an absent file, in both ports:

- **`install --no-encrypt`** records the plaintext choice in the manifest, as
  for an absent file (`InstallCommand.swift:97-109`; `install.rs:188`), unless the
  manifest records `off`, which it keeps (below, An estate recorded `off`).
- **`install`** (encrypted default) keeps an `off` declaration (below, An estate
  recorded `off`); otherwise it clears a stale plaintext declaration from
  the manifest, as for an absent file, so the new estate is created encrypted
  (`InstallCommand.swift:144-156`; `install.rs:225-258`). Both ports provide a
  registered estate's key **before** writing the encrypted manifest: Rust uses
  `provide_install_key`; Swift uses `EstateOpenPosture.provideKeyWithOrigin(for:)`
  on macOS only. Off macOS Swift provides no key and still records the manifest's
  posture. A transient estate receives no key in either port. A failed provision
  leaves the plaintext declaration unchanged, attempts no encrypted-manifest write,
  and fails install. Only after provision succeeds (or no key is required) does
  install write the encrypted manifest (`install/replace_stale_plaintext_declaration_with_refresh.rs:7-34`;
  `InstallCommand.clearStalePlaintextDeclaration`, `InstallCommand+StalePlaintextDeclaration.swift:31-55`).
  When Rust restores the key from an existing backup, it prints an R-79 line on
  stderr before that write (§ 5.19).
- **`upgrade`**'s manifest refresh keeps the manifest's declared posture for an
  empty or absent file: plaintext only when the manifest already declares
  plaintext, encrypted otherwise. A ciphertext file records encrypted. A
  plaintext file records plaintext. One declared posture is not kept: the
  **plaintext declaration repair** runs first, inside the same refresh, after
  the fold of a legacy `no-encrypt` marker. It fires for a registered SQLite
  estate when all of these hold: the database file is absent (a zero-length
  file is not absent and keeps its declared posture, as above); no legacy
  `no-encrypt` marker exists; and the manifest, read through the catalog,
  declares plaintext with a format stamp below 1.19. Before format 1.19 the
  upgrade stamped plaintext on an absent file it could not classify, so such a
  declaration records no owner choice. The repair removes `estate.json` through
  the catalog's owner call on the record the upgrade inspected (GeniusLocusKit
  `EstateCatalog.removeManifest(of:)`; Rust `EstateCatalog::remove_manifest(&record)`)
  and needs no key. The catalog removes only that record's declaration: when the name is
  registered at another directory or with another backend, it refuses with
  `recordMismatch` (Rust `RecordMismatch`), which fails the step like any failed
  removal. The refresh then runs
  as for any absent file with no declaration: it provides the key and writes an
  encrypted 1.19 manifest, whose `created` date is the date of that write. A
  plaintext declaration stamped 1.19 or later, which is what
  `install --no-encrypt` writes, is left alone, as is any declaration over a
  database file, zero-length or with content. If the removal fails, that run of
  the estate steps fails closed: it prints a line naming the estate and its
  directory, writes nothing later in that run for that estate (no manifest
  refresh, no key or backup write, no later estate step), and the invocation that
  ran it (`--backfill-only`, `--converge-only`, the already-up-to-date hold, or a
  convergence) exits non-zero. A normal upgrade converges in the installed binary
  (`--converge-only`); when that child runs and exits non-zero for any reason, this
  one included, the upgrade fails with the `child-convergence` failure (§ 5.3) and
  does not run the estate steps again in its own image. Only a child that could not
  be launched falls back to converging in the current image (§ 5.3). It does not promise that `estate.json`
  is unchanged: a removal that ran but cannot be confirmed (below) may already
  have changed it. An owner call that reports success is not taken as proof.
  The catalog call reloads the catalog and refuses a mismatched record; as
  defence that does not rest on that refusal, after it returns the upgrade
  lstats this estate's own
  `estate.json` path, and only "no such file" counts as removed. A file or a link
  left there, a dangling link included, fails the repair with the reason
  `the plaintext declaration is still present after its removal`. An lstat that
  fails any other way cannot confirm the removal, and fails it with the reason
  `the plaintext declaration's removal could not be confirmed: <error>`, where
  `<error>` is the system error text and number in the form
  `Permission denied (os error 13)`. Either way the upgrade fails closed as for a
  failed removal, with the same line,
  `  ✗ stale plaintext declaration not repaired for estate '<name>' at <directory>: <reason>`;
  both ports print the same bytes. For a registered SQLite estate whose file is empty or
  absent, the key is provided before an encrypted manifest is written. A failed
  provision writes no manifest: an existing manifest stays as found, and after
  a repair the estate keeps no manifest, so the first open mints or loads the
  key and creates ciphertext, or refuses; it never creates plaintext. A failed
  provision does not change the upgrade's exit status (§ 5.19). Existing
  plaintext files are not converted by this step; the upgrade's encryption offer
  covers them (`UpgradeCommand.manifestPosture`, `UpgradeCommand+manifestPosture.swift:18`;
  `UpgradeCommand.needsPlaintextDeclarationRepair(estate:fileState:)`, `UpgradeCommand+needsPlaintextDeclarationRepair.swift:19-26`;
  `UpgradeCommand.refreshManifest(estate:now:provideKey:removeManifest:)`, `UpgradeCommand+ManifestRefreshOutcome.swift:30` .. `UpgradeCommand+refreshManifest.swift:78`,
  repair `UpgradeCommand+refreshManifest.swift:2-28`, post-removal lstat `UpgradeCommand+refreshManifest.swift:18-27`;
  `UpgradeCommand.removeDeclarationThroughCatalog(_:)`, `UpgradeCommand+removeDeclarationThroughCatalog.swift:10`;
  `plaintext_declaration_needs_repair`,
  `apps/mootx01/rust/src/commands/upgrade/plaintext_declaration_needs_repair.rs`; `manifest_posture`,
  `upgrade/manifest_posture.rs`; `remove_declaration_through_catalog`, `upgrade/remove_declaration_through_catalog.rs`;
  `refresh_manifest_with`, `upgrade/refresh_manifest_with.rs`, repair `:29`;
  `declaration_removed`).
- **`codex-memory doctor`** prints `Estate at rest: empty (opens as a new
  estate)` (`CodexMemoryDoctorCommand.postureText`,
  `CodexMemoryDoctorCommand.swift:77`; `posture_text`, `codex_memory/posture_text.rs`).

The upgrade's encryption offer applies only to a plaintext file whose manifest does
not record `off`, so it never offers to encrypt an empty one; a refused `estate.json`
gets no offer (`UpgradeCommand.encryptionOfferApplies`,
`UpgradeCommand+encryptionOfferApplies.swift:13`; `encryption_offer_applies`,
`upgrade/encryption_offer_applies.rs`).

**An estate recorded `off` (ADR 0287).** A registered estate whose manifest's
`encryption` is `off` was opened with encryption Off by its owner's choice
(GENIUSLOCUSKIT_SPEC § ESTATE_OPEN_POSTURE, Encryption off). In both ports:
- The manifest refresh keeps `off` whatever the file state, and writes `off`
  for an estate opened Off. It never records `encrypted` or `plaintext` for
  one, and it calls no key provider for it.
- The encryption offer is not made for it, and nothing provides, restores or
  loads a key for it.
- Retiring a legacy `no-encrypt` marker over an `off` declaration removes the
  marker and writes no manifest (`UpgradeCommand.retireLegacyEncryptionOptOut`,
  `UpgradeCommand+retireLegacyEncryptionOptOut.swift:18`;
  `upgrade/retire_legacy_encryption_opt_out.rs`).
- `install` and `install --no-encrypt` keep an `off` declaration over an absent
  or empty file, call no key provider, and print
  `Estate encryption: OFF (recorded in estate.json); the new estate will be created UNENCRYPTED.`
  in both ports. Install creates no database file: the next open creates it
  unencrypted. A refused `estate.json` fails the install: Swift throws the
  catalog's `unreadableEstateManifest`, Rust prints `mootx01: <refusal>` and exits
  FAILURE (`InstallCommand.defaultEstatePosture`,
  `InstallCommand+defaultEstatePosture.swift:16`; `default_estate_posture`,
  `install/default_estate_posture.rs`).
- `serve`, `drain`, `dream`, `db` and `upgrade` open it, and each of its
  shards, with `EstateEncryptionConfig` Off. A creation prints the off form of
  the creation notice (§ 5.9), `serve` included.

The key provision and the absent-as-empty posture of the `upgrade` bullet above
apply to the file-backed (SQLite) backend only. A PostgreSQL or other non-file
registered estate has its local `estate.sqlite` file classified in the same way:
an empty, ciphertext or plaintext file maps as the bullet states, and an absent
file records plaintext, unless its manifest records `off`, which keeps `off`. For a non-file estate the step neither calls the key
provider, resolves a key backup, provides a key, nor opens a connection. Invariant
I-11 (§ 4) governs the posture this step records: parts 1 and 2 for a SQLite estate,
part 3 for a non-file estate.

An empty file with its `<estate>.pre-encryption` aside beside it is not a new
estate: the pre-encryption orphan guard refuses it (§ 5.20).

**Stale-declaration failure: exit and provision guidance (F-3, F-5).** A failed
key provision or encrypted-manifest write in this branch exits **1 in both ports**.
Rust prints the failure and returns `exit::FAILURE` (`install.rs:253-258`;
`rust/src/exit.rs:7`). Swift's `clearStalePlaintextDeclaration` throws
`StalePlaintextDeclarationError` (`InstallCommand+StalePlaintextDeclaration.swift:31-55`), a plain `Error`
(`InstallCommand+StalePlaintextDeclarationError.swift:15`), through the uncaught call in `run()` (`InstallCommand.swift:154-155`) to
`Mootx01.main` (`MootEntry.swift:59`). ArgumentParser therefore uses `EXIT_FAILURE`
(1), not the usage-error exit 64. The `ValidationError` at
`InstallCommand.swift:110-115` belongs to the separate failure to record
`--no-encrypt`, not this stale-declaration branch.

On a key-provision failure only, Rust's `recovery_guidance`
(`install/stale_plaintext_declaration_error.rs:13-14`) appends:

```
. Pass --no-encrypt if plaintext was intended.
```

If the underlying detail already ends in a period, the suffix starts with a space
instead of another period. Swift's provision error
(`InstallCommand+StalePlaintextDeclarationError.swift:27`):

```
could not provide a key while clearing a stale --no-encrypt choice in the estate manifest: {detail}. Pass --no-encrypt if plaintext was intended.
```

Neither port gives manual-removal guidance after a manifest-write failure whose
provided key was kept.

**Failed stale-declaration manifest write (R-200, K-229).** Install fails, but
nothing is discarded: the provided key and its backup record stay (Swift: the
Keychain item stays), even when this call minted the key. R-33 is unchanged;
`db create`'s minted-key disposal during create cleanup does not carry over to
install. A retry loads the retained key and mints none. Both ports use the same
manifest-failure text after their command-specific prefix; `{error}` is the
underlying manifest error (`install/stale_plaintext_declaration_error_display.rs:9-12`; `InstallCommand+StalePlaintextDeclarationError.swift:28-31`):

```
{error}. The encrypted manifest was not written; the estate's key was kept, and running `mootx01 install` again does not make another.
```

When no key was provided, the text makes no key-kept claim. This applies to
Swift off macOS, and to a transient estate in either port:

```
{error}. The estate was not switched to encrypted; no key was provided, and running `mootx01 install` again retries.
```

**Gate levels.** Rust's binary-level restore gate is
`install_with_an_unusable_key_beside_the_estate_restores_the_key` in
`apps/mootx01/rust/tests/encryption_pending_notice/restored_key_install.rs:61`. It drives install's
stale-declaration path and checks the in-place repair of a wrong-length key
(§ 5.19), not an unreadable key. Section 5.19 names the unreadable-key refusal
gates, their readable-differing control, and their EstateEncryption R-237 dependency.
The order and R-200 gates are function-level at `replace_stale_plaintext_declaration` (with
`replace_stale_plaintext_declaration_with_refresh` injecting a manifest failure),
in `apps/mootx01/rust/src/commands/install.rs`:

- `stale_plaintext_declaration_gets_its_key_before_the_encrypted_manifest`
- `a_failed_key_provision_refuses_the_encrypted_manifest_write`
- `a_failed_manifest_write_keeps_the_key_and_the_retry_mints_none` (same key bytes
  and unchanged backup record on retry)
- `a_failed_transient_manifest_write_does_not_claim_a_key_was_kept`

Swift's twins, `stalePlaintextDeclarationGetsItsKeyBeforeTheEncryptedManifest`,
`aFailedKeyProvisionRefusesTheEncryptedManifestWrite`, and
`aFailedManifestWriteKeepsTheKeyAndTheRetryMintsNone`, in
`apps/mootx01/Tests/Mootx01CLITests/InstallStaleDeclarationKeyOrderTests.swift` (the manifest-write-failure test is in `InstallStaleDeclarationKeyOrderTests+ManifestWriteFailure.swift`),
drive the `InstallCommand.clearStalePlaintextDeclaration` seam with a stub
provider. They prove the order and no disposal, including reuse without a new
mint on retry, **not Keychain persistence**. The same suite checks a transient
estate and the no-provider manifest-failure text. Its F-2 source pin (`InstallStaleDeclarationKeyProviderSourceTests.swift:33`) also holds
the macOS `run()` provider to `EstateOpenPosture.provideKeyWithOrigin(for:)`
and the clear call to `provideKey: provider` (`InstallCommand.swift:147-155`);
stub-provider behaviour tests alone do not verify that production wiring.

### § 5.17: Mounted estates

A resident serves the default estate and, when asked, other registered estates
beside it. Each mount has its own host, its own `estate.pid` and its own open. Three
inputs decide the mounts: the install catalog's mounted list (kept in
`estatecatalog.json` in the configuration directory), the `serve --mount` names of one
serve, and the recorded mounts that the serve applies. `db mount` and `db unmount`
change only the catalog. `serve` only reads it: it never changes the mounted list, and
an existing catalog file is byte-identical before and after a serve. A machine with no
catalog gets the default one on first run, as every command's catalog open does
(`EstateCatalog::open`).

**The mounted list.** The active estate is always mounted and comes first. The stored
names follow in mount order. Mounting an estate that is already mounted changes
nothing. The active estate cannot be unmounted.

**`db mount <name>`** (Rust `commands/db/mount.rs`, `mount`). The checks run in this order,
and the first failure is the result:

1. No name: exit 64 (parser).
2. A `<dir>/<name>` selector: exit 1, stderr "`db mount` takes a registered name;
   register '<value>' first with `mootx01 db register`."
3. A name the catalog does not register: exit 1, stderr "no estate named '<name>' is
   registered. Run `mootx01 db list`."
4. Already mounted, the active estate included: exit 0, stdout "Estate '<name>' is
   already mounted." The catalog is not written.
5. The manifest is missing: exit 1, stderr "no estate at <directory>: its estate.json
   is missing", the text `db register` prints.
6. Otherwise the name is added and the catalog saved: exit 0, stdout "Mounted estate
   '<name>'. A running resident serves it from its next start."

**`db unmount <name>`** (Rust `commands/db/unmount.rs`, `unmount`):

1. No name: exit 64 (parser).
2. A `<dir>/<name>` selector: exit 1, stderr "`db unmount` takes a registered name:
   '<value>'."
3. A name the catalog does not register: exit 1, the text of `db mount` step 3.
4. The active estate: exit 1, stderr "'<name>' is the active estate and is always
   mounted; make another estate active with `mootx01 db open` first."
5. Not mounted: exit 0, stdout "Estate '<name>' is not mounted."
6. Otherwise the name is removed and the catalog saved: exit 0, stdout "Unmounted
   estate '<name>'. A running resident stops serving it at its next start."

`db delete` refuses a mounted estate before any prompt, with the text in § 5.14 step 4,
so the unmount comes first. Unmounting does not stop a resident that is already
serving the estate. Until that process stops, `db delete` refuses it with the
live-resident text in § 5.14 step 8, so the delete proceeds only once the resident is
gone.

**`db list`** marks each registered estate. The active estate keeps " (active)". Any
other mounted estate takes " (mounted)". The rest have no marker. The row shape and
the R-32 notice under a row (§ 5.9) are unchanged.

**`status`** (Rust `commands/status.rs`) prints a "Recorded mounts:" section after the
active-estate block, when the catalog loads. It has one line per mounted name:
`  <name> (active)` for the first and `  <name>` for the rest. With no catalog the
section is omitted.

**`serve --mount <name>`** repeats. A `--mount` with no value is a usage error, exit
64. So is a `--http` value that is neither a port nor `auto` when `--mount` is given:
it prints the argument parser's line, "Error: '--http' expects a port number or 'auto',
got '<value>'.", and this check comes before the frozen refusal. Refusals 1 to 3 are whole-serve refusals, not skipped mounts. They run in
this order, before the port hunt and before any estate opens. Each prints one stderr
line and exits 1:

1. The posture is frozen (`--frozen` or `MOOTX01_FROZEN=1`) and at least one `--mount`
   is given: "mootx01 serve fatal: --mount cannot be combined with --frozen /
   MOOTX01_FROZEN=1 — a frozen serve mounts only the default estate." This precedes
   the frozen `--in-memory` refusal and the frozen and HTTP refusal of § 5.4 (the
   in-memory one at `serve.rs:164-166`, the HTTP one at `serve.rs:461-468`). So
   `serve --frozen --in-memory --mount x` prints this line, not the `--in-memory`
   line. Rust refusals 1 and 2 are at `serve.rs:156-163`; Swift's are at
   `ServeCommand.swift:91-94` and `:105-109`. Refusal 3 is at `ServeCommand.swift:119-124`
   and `serve.rs:189-197`.
2. There is no HTTP transport (neither `--http` nor a non-empty `MOOTX01_HTTP_PORT`):
   "mootx01 serve fatal: --mount needs the resident daemon (--http /
   MOOTX01_HTTP_PORT); a stdio serve opens only the default estate."
3. Each value, in argv order, is checked against the install catalog, whatever `--db`
   names. A `<dir>/<name>` selector gives "mootx01 serve fatal: `--mount` takes a
   registered name: '<value>'." An unregistered name gives "mootx01 serve fatal: no
   estate named '<name>' is registered. Run `mootx01 db list`."

**The `--mount` value is parsed first.** Each `--mount` value is parsed as an estate selector before
the mount set, the provenance and the record lookup are built, and each of them uses the parsed name:
a trailing separator is dropped, so `--mount lab/` is `lab`. Swift `ServeMounts.mountName`
(`ServeMounts+Checks.swift:54-56`), applied in `plan` (`ServeMounts+Plan.swift:66`). Rust `check_mount_name` returns the parsed
name (`serve/check_mount_name.rs:21-32`), which is kept in `given` (`serve.rs:189-197`).

**The mount set.** The estates one serve mounts are a pure function of the install
catalog's active name and mounted list, the served estate's name, whether the serve is
on the active estate, whether it is HTTP, frozen or `--in-memory`, and the `--mount`
names. Rust `serve_mount_names` (`commands/serve/serve_mount_names.rs:12`) and Swift `ServeMounts.names`
(`Sources/mootx01/Commands/ServeMounts.swift:88`) compute it. The rules:

- Recorded mounts (the mounted list without the active estate) apply only to an HTTP,
  non-frozen, non-`--in-memory` serve of the active estate: one whose `--db` selects the
  install catalog's active record. That is no `--db`, the active name, or a `<dir>/<name>`
  path that selects the active estate's registered record (MOOTX01_CLI_INTERFACE § 2.3). A
  `--db` that selects another registered estate or attaches a transient estate does not
  apply them. Rust `serves_active_estate` (`commands/serves_active_estate.rs`), Swift
  `ServeMounts.servesActiveEstate` (`ServeMounts+ServesActiveEstate.swift`).
- The `--mount` names follow, in argv order. A name is kept at its first occurrence,
  and the served estate's own name is dropped. Both drops are silent: a repeated name or the
  served estate's name is not a skipped mount and prints nothing.
- A stdio or frozen serve mounts nothing, and recorded mounts are ignored without a
  notice.
- `--mount` is allowed with `--in-memory` over HTTP. The named estates mount, and
  recorded mounts do not apply.

When an HTTP, non-frozen serve names recorded mounts that it does not apply (`--db`
selects another estate or a transient path, or `--in-memory` is set), it prints one stderr line:
"mootx01 serve: recorded mounts not applied: serving '<served name>', not the active
estate". The wording is fixed. Under `--in-memory` with no `--db`, the served estate is
the active one, so "not the active estate" does not describe that case.

**The served estate first (R-301).** The served (default) estate opens first, and it must open.
A failure of its own steps (its posture, its raw open, its format stamp, its single-writer check,
its open and wiring) exits 1 with its own `mootx01 serve fatal:` text, and nothing is served. A
mount never changes that: each mount is decided only by its own checks, and only for itself.

**Skipped mounts (R-301; S-216).** Each mount is decided one by one, in set order, by its own
checks. Before anything opens, a mount is checked for its manifest (`no estate at <directory>`) and
for a live resident (`a live resident already serves it`, § 5.3), and its posture, after the served estate's
posture resolves (`estate encryption posture unavailable: <error>`). Its open
then checks its format stamp and the kit refuses an estate the serve already holds. A mount that
fails any of these is skipped:

- it is not mounted, and nothing is written for it: no create, no prepare, no manifest refresh, no
  `estate.pid`. The exceptions are SQLite connection setup (§ 5.3) and failed first-run opens,
  whose files have the cleanup limits below (including Rust's missing cleanup, § 10.1 D-19).
  § 10.1 D-22 records a duplicate's pre-open write; that deviation remains open;
- it is reported with one stderr line, and the same text is written as a warning-level platform-log
  entry (below);
- the serve carries on with the served estate and every mount that did open. A skipped mount does
  not stop the serve, close another mount or change the exit status. A serve that skipped mounts
  exits 0 on a normal stop.

The order of the stderr lines is not part of this contract (S-216 R4a). Refusals 1 to 3 stay whole-serve
refusals (above). Both ports reach the pre-encryption orphan guard (§ 5.20).

**The skip line.** Both ports print one line, verbatim on stderr:
`mootx01 serve: mount '<name>' skipped: <typed message><ending>`. The typed messages are
`no estate named '<name>' is registered`, `no estate at <directory>`, `a live resident already serves
it`, `estate encryption posture unavailable: <error>`, the open's own text (a format refusal, another
open error) and the duplicate text below. Every set name has an applied recorded origin or a parsed argument that re-parses to it; Rust enforces this unreachable-None invariant at `serve.rs:288-296`.
The ending names the command that clears the problem, by where the mount came from:

- `; run \`mootx01 db unmount <name>\`.` for a recorded mount this serve applies;
- `; remove \`--mount <name>\` from the command.` for a mount named only by `--mount`;
- `; run \`mootx01 db unmount <name>\` and remove \`--mount <name>\` from the command.` for a mount that
  is both;
- a period and no command for a recorded name the catalog no longer registers, in both ports; Rust also uses no command for an orphaned mount.
  Rust adds a period only when missing, preserving the orphan guard's already-complete recovery sentence. Swift reports an orphan as a posture error with the applicable hint (`ServeMounts+Prepare.swift:26-39`).

A recorded mount counts as recorded only when this serve applies the recorded mounts (Rust
`applied_recorded_names`; Swift `ServeMounts.plan`, `appliedRecorded`). A serve that does not apply
them (`--db` selecting another estate or a transient path, or `--in-memory`) has a mount in its set only because
`--mount` names it, so its clearing command is removing that argument, even when the name is also on
the mounted list. Swift: `ServeMounts.SkipHint` (`ServeMounts+SkipHint.swift:21`) and `skippedLine`
(`:204`). Rust: `MountRecovery` and `mount_recovery` (`serve/mount_recovery_type.rs:7-24`, `serve/mount_recovery.rs:11-19`) and `skipped_mount_line`
(`serve/skipped_mount_line.rs:16`).

**Duplicate estates (serve once).** An estate is served once, and a repeat is a skipped mount. S-216 R1 requires a refused duplicate to write nothing; the open deviation is § 10.1 D-22.

- A mount in other files whose estate UUID the kit already holds (the default's, or an earlier
  mount's: a byte copy) is refused at its open. Both ports name the estate the same way: `estate <uuid> is already served; an estate is
  served once`, the UUID lower-case and hyphenated. Swift: `ServeMounts.openFailureReason`
  (`ServeMounts+SkipReport.swift:99-105`). Rust: AriaMcpKit's `describe_admission_refusal`
  (`packages/kits/AriaMcpKit/rust/src/estate_registry/describe_admission_refusal.rs:11-18`). Rust's line carries the open's
  own prefix before it (`aria-mcp: cannot open SQLite estate at "<path>": `), which Swift's line does
  not carry. That difference is § 10.1 D-19.
- Both ports skip, before its open, a mount whose directory (resolved through symbolic links) or
  whose database file (by resolved path, or by device and inode) is already served (the served
  estate's, or an earlier mount's that opened), with the same texts: `the estate directory <dir> is
  already served; an estate is served once` and `the estate file <file> is already served; an estate
  is served once`. The directory is checked first, and each text names the mount's own path as its
  record names it. A database file that does not exist yet has no identity, so its own open decides.
  A mount whose open failed is not held, so a later mount naming its files gets its own open. Rust:
  AriaMcpKit's `run_mounted_with` (`packages/kits/AriaMcpKit/rust/src/runtime/run_mounted_with.rs:234-242`). Swift:
  `ServeMounts.openAll` (`ServeMounts+OpenAll.swift:55-64`) through `ServeMounts.HeldEstates`
  (`ServeMounts+HeldEstates.swift:18`). Swift makes these checks before its open, so the open's own
  header read never happens for a skipped mount. The posture pass (`preparePostures`) has already read
  each mount's header before the served estate or any mount is open. A byte copy under another path is
  still refused by the kit's UUID check (above).

**Provenance and the runtime's lines.** Resident-admission skips, plus Rust's mount-open failures
and directory and file repeats, print from the provider. Swift's mount-open failures and its directory
and file repeats print in the CLI. Each
mount carries its applied origin to the runtime: recorded, given by `--mount` at its 1-based position
among the `--mount` arguments (the first raw argument that resolves to the name), or both. Swift:
`ServeMounts.runtimeProvenance` (`ServeMounts+Checks.swift:66-73`) into `EstateMount`. Rust: `mount_provenance`
(`serve/mount_provenance.rs:10-29`) into `EstateMountSpec.provenance`. The runtime names a command-line mount as
`#<position> <argument>`, with a connection password masked; a recorded mount is named by its recorded name. A mount both recorded and given is named by the recorded name, with the numbered argument in the removal hint (`runtime/mount_skip_line.rs:17-32`; `MountSkip.swift:34-60`). The CLI's pre-checks name it by its parsed name. Each port's provider prints that stderr line itself and hands the same line to the
serve's reporter: Swift `MountSkip` (`packages/kits/AriaMcpKit/Sources/AriaResident/MountSkip.swift:6-61`),
Rust `mount_skip_line` (`packages/kits/AriaMcpKit/rust/src/runtime/mount_skip_line.rs:17-32`). The reporter writes only
the platform-log copy, so stderr carries the line once.

**The platform-log copy (S-223 Q3, S-275).** A skipped mount's line is also written at warning level: to
syslog on Linux and the Application Event Log on Windows (Rust `core/platform_log.rs`, `:131`, `:228`;
other targets write nothing), and as a Swift OSLog warning with subsystem `com.mootx01.kit` and category
`mootx01.Serve` (`ServeMounts+SkipReport.swift:19-23`). Both ports redact known paths first, then apply the word
pass. Only Swift also carries the verbatim stderr line in a private field; Rust logs only the redacted copy.
The known paths are the database path and directory, each with its symlink-resolved spelling when that
differs (Swift `privatePaths(of:)`, `ServeMounts+Texts.swift:83-91`; Rust `known_private_paths`, `serve/known_private_paths.rs:15-27`).
The field pass collects the nonempty literal paths and their complete quoted, escaped Debug forms,
deduplicates all forms together, then replaces them longest first with unquoted `[private-path]` before
the unchanged word pass. A Debug field's delimiters and escape sequences go with the field (S-275),
including embedded quotes, control-character escapes and backslashes. Literal Display-path replacement
is unchanged. Rust collects each actual `Path` Debug form before its lossy Display spelling, so the
original non-UTF-8 path rendering is retained for redaction rather than reconstructed from lossy text.
Swift uses `String.debugDescription` (`publicLogText`, `Core/PlatformLog/ServeMounts+PublicLogText.swift:25-41`); Rust's field pass is
`redact_private_metadata_with_paths` (`core/platform_log.rs:71-81`). A runtime skip uses every planned
mount's paths (Swift `ServeCommand.swift:687-689`; Rust `RUNTIME_MOUNT_PRIVATE_PATHS`, `serve.rs:605`).
Stderr and Swift's private verbatim copy are unchanged.

Producer-fragment example, both ports: `cannot open SQLite estate at "/tmp/Client \"X\" Secret Merger/lab/estate.sqlite": …` → `cannot open SQLite estate at [private-path]: …` (S-275; the quoted field, including delimiters and escapes, is replaced whole).

The word pass is the same in both ports. A whitespace-separated word becomes `[private-path]` when
(a) it contains `/` or `\`; (b) with leading and trailing ASCII punctuation trimmed it equals `db.key`,
ASCII case-insensitively; or (c) with only its leading ASCII punctuation trimmed it starts with an ASCII
letter followed by `:`. A redacted word loses its punctuation; a kept word keeps it, with control
characters replaced by `_`; words are joined by one space. Rust: `redact_private_metadata` and
`is_path_shaped` (`core/platform_log.rs:54-94`). Swift: `redactPrivateMetadata` and `redactedWord`
(`Core/PlatformLog/ServeMounts+RedactPrivateMetadata.swift:26-82`). The shared vectors are Swift `MultiEstateMountSkipReportTests.redactionVectors`
and `publicTextVectors` (`apps/mootx01/Tests/Mootx01CLITests/MultiEstateMountSkipReportTests.swift:91`, `:111`),
and Rust `REDACTION_VECTORS` and `PUBLIC_TEXT_VECTORS` (`core/platform_log.rs:315`, `:334`).

**Opening.** Each mount opens in set order, after the served estate is open, through the served
estate's per-estate steps: the posture resolve (before the port hunt, § 5.3); the new-estate test,
read before the storage opens, and for a new estate its `NewEstateDatabase` token, minted
right before the raw open (`ServeMounts+OpenStorageAndWire.swift:38-39`); the raw SQLite open; for an existing estate, the format-stamp check,
which refuses a stamp that is not current before any DDL, ledger, stamp, manifest, conversion,
normalization, key-mint, `estate.pid` or other estate write (Swift `ServeCommand.requireCurrentEstateFormat`,
`ServeCommand+RequireCurrentEstateFormat.swift:36`, called from `ServeMounts.openStorageAndWire`, `ServeMounts+OpenStorageAndWire.swift:23`; Rust
AriaMcpKit's `classify_sqlite_estate`, `estate_registry/classify_sqlite_estate.rs:60-62`); then the open and substore wiring
(Swift `ServeCommand.openAndWire`, `ServeCommand.swift:810`; Rust AriaMcpKit's open). A failure at any
of these skips that mount (above). A mount whose file is filled after its new-estate test mints no
token and is skipped with `ServeCommand.FirstRunDatabaseNotNew` before its raw open (§ 5.4). The Rust mounts' migration prepare is not removed by this contract: R-287 item 3 sequences it
separately. A mount does not repeat the process-wide installs: the encoder settings, the model resolver,
the recall settings host, the runtime accounting and the residency ledger come from the served estate alone.

**Files a failed first run leaves (A-07).** A mount whose database is absent before its open is a first
run, and its open creates the database. In Swift, `openAndWire` reports the create to `open` right after
`Estate.create` returns (`ServeCommand.swift:826-827`). If the open then fails, `removeFilesCreated`
(`ServeMounts+FileIdentity.swift:59`) removes the database and each sidecar (`-wal`, `-shm`) that was absent before
the open, but only when the file at the database path is still the one that create made: that identity is
compared once, right before the removals. A file that existed before the open is never removed, and the
removals run after the storage closes. A removal that fails prints `mootx01 serve: estate '<name>': a file
its failed open created was not removed: <errors>`, and the mount is still skipped. Not covered: a create
that itself throws leaves the database its storage open made, and a replacement that lands between the
identity compare and the unlink is not seen. Rust: AriaMcpKit's `open_mount` leaves the files its open
created when admission or the manifest refresh fails (`packages/kits/AriaMcpKit/rust/src/estate_registry/estate_registry_mount.rs:67`,
`:86-89`); that removal is AriaMcpKit's (§ 10.1 D-19). The default estate is not under this rule: its
failure exits 1 and leaves its files.

**Close failures.** When an estate's open fails after the kit admitted it, `openAndWire` closes the estate
(`ServeCommand.swift:838-843`). If that close fails too, the serve prints `mootx01 serve: estate '<name>'
did not close after its open failed: <error>` and still reports the open's own error. Both the served
estate and each mount open through `openAndWire` (`ServeCommand.swift:468`; `ServeMounts+OpenStorageAndWire.swift:58`).

**Both ports skip a failed mount.** A mount whose open fails is skipped and reported in both ports, and
the serve does not stop. No mount's open failure ends the serve, and no repeat is a fatal refusal. The ports still differ in the typed text of the open's own error (Swift's
`EstateFormatRefusal` and kit text; Rust's AriaMcpKit text), and in the duplicate prefix (above);
both make the same pre-open repeat checks. On Windows, where only Rust runs, a hard-link repeat is not
detected: stable Rust exposes no file index there, so the file check compares the canonical path alone
(AriaMcpKit `EstateFileKey`, `runtime/estate_file_key.rs:5-14`, `runtime/estate_file_key_impl.rs:9-30`). These differences are recorded in § 10.1 D-19.

**Gates.** The skip contract is pinned by these tests. Swift unit, in `MultiEstateMountSkipReportTests`
(`apps/mootx01/Tests/Mootx01CLITests/MultiEstateMountSkipReportTests.swift`):
`runtimeDuplicateReasonsUseCanonicalText` (:46), `runtimeMountProvenancePreservesAppliedOriginAndOriginalPosition`
(:62), `runtimeMountProvenanceIsNoneWithoutAnOrigin` (:75) and `renderedKnownPathsAreRedactedBeforeTheWordPass`
(:140). Swift integration, in `MultiEstateMountSkipReportTests`
(`apps/mootx01/Tests/Integration/Mootx01CLIIntegrationTests/MultiEstateMountSkipReportTests.swift`):
`runtimeSkipReporterWritesOnlyOneRedactedWarning` (:28) and
`runtimeSkipReporterRedactsRenderedPathsWithoutChangingPrivateText` (:121). The rendered-path tests use
`ServeCommand.EstateFormatRefusal` itself and require whole-field, unquoted replacement (S-275).
Rust, in `apps/mootx01/rust/src/commands/serve.rs`: `runtime_mount_provenance_preserves_applied_origin_and_original_position`
(:1463), `runtime_mount_provenance_is_none_without_an_origin` (:1487), `runtime_skip_reporter_writes_only_one_redacted_warning`
(:1741), `runtime_skip_reporter_redacts_path_debug_with_one_warning` (:1770),
`known_private_paths_collects_actual_non_utf8_path_debug` (:1822, Unix only) and
`no_command_adds_only_a_missing_period` (:1544). Rust's logger also pins escaped Path Debug and literal
forms in `platform_log_known_paths_redact_debug_escaped_renderings` (`core/platform_log.rs:413`).
Rust has no twin of `runtimeDuplicateReasonsUseCanonicalText`: its canonical text comes from AriaMcpKit,
and no CLI test pins it (§ 10.1 D-19). The existing regression gates are Swift `MultiEstateMountSkipTests`,
`MultiEstateMountCloseFailureTests` and `MultiEstateMountFailedOpenCleanupTests`; the repeat checks before
the open are pinned by Swift unit `HeldDatabaseTests`, Swift integration
`MultiEstateMountHeldDatabaseTests`, `ServeMountsHeldDatabaseIntegrationTests` and
`ServeMountsHeldLockIntegrationTests`, and Rust AriaMcpKit
`a_failing_mount_and_a_repeated_directory_are_skipped_and_the_rest_is_served`,
`a_mount_through_a_symlink_onto_a_served_directory_is_skipped_and_the_rest_is_served` and
`a_mount_whose_estate_file_is_a_served_estates_file_is_skipped_and_the_rest_is_served`
(`packages/kits/AriaMcpKit/rust/tests/serve_mount_skip_tests/failing_and_repeated_directory.rs:62`, `serve_mount_skip_tests/repeated_through_links.rs:30`, `:65`; the last two
Unix only); and Rust
`apps/mootx01/rust/tests/multi_estate_mount/c4_serve_skipped_mounts.rs` and `serve_posture_and_in_memory.rs:19`. The mount posture pass before any mount opens is pinned in both ports: Swift integration `MultiEstateMountPostureOrderTests`, Rust integration `serve_mounts_held` (`a_later_mounts_posture_is_resolved_before_the_first_mount_opens`). No end-to-end serve with a stale mount and a good mount, and
no serve whose default estate fails, is claimed as run.

**Host start and stop.** A host that fails to start is named on stderr, and the runner continues:
`mootx01: estate <id> did not start: <message>` in Rust (`packages/kits/AriaMcpKit/rust/src/runtime/run_mounted_with.rs:513`),
and `AriaResident estate host: estate <uuid> did not start: <error>` in Swift
(`packages/kits/AriaMcpKit/Sources/AriaResident/AriaResident+RunResidentDaemon.swift:143-144`). A failed start invokes that
host's stop. The default host is caller-owned: its stop neither closes the estate nor removes the caller's
marker. A mount host attempts to close its host-owned estate; only a successful close or an already-closed
estate permits removal of a marker that host wrote. A close failure can therefore retain the marker, and
marker removal can itself fail (Swift `EstateHost+Stop.swift:53-88`; Rust `estate_host/estate_host_stop.rs:39-102`).
At shutdown, Swift stops mount hosts concurrently, waits for them, then stops the default host
(`AriaResident+Hosts.swift:28-35`). Rust stops hosts sequentially in reverse start order: mounts, then the
default (`runtime/run_mounted_with.rs:522-530`). These host-start paths are distinct from the default-estate open failures above.

### § 5.18: Community LAN listener (plain HTTP, trusted LAN only)

The community daemon's `moot_community_lan_start` endpoint (`CommunityLANCoordinator.start()`,
`Sources/MootCommunityDaemon/CommunityLANCoordinator.swift`) opens a TCP listener that serves
the capture ledger's LAN-eligible records (`GET /records`, `GET /records/{id}`). The listener
is **plain HTTP**. It has no TLS, so the bearer token and every record it serves cross the
network unencrypted. The only protection on the wire is the bearer token, minted at
`lan_start` and compared in constant time; a wrong or missing token is a 401, and an expired
token a 401 with `lan-credential-expired`.

The listener starts only **behind its authority grant**: `lan_start` without the grant is
denied with `lan-authority-missing`, the default policy is off, and serving state is never
restored after a restart (a fresh `lan_start` is required). The shipped daemon builds
`CommunityLANCoordinator` without the authority, bound to `127.0.0.1` on port 0
(`CommunityResidentMain`), so `lan_start` is denied with `lan-authority-missing` and no
shipped composition serves the LAN listener yet. A composition that grants the authority
binds the address and LAN port it passes; bound to `0.0.0.0`, the listener is reachable by
every host on the network the machine is attached to.

It is therefore for a **trusted LAN only**. Do not grant the authority on a network whose
other hosts are not trusted, and do not expose the port beyond the LAN. TLS for this listener
is not shipped; it is queued as a feature (ruling R-98) and this section changes when it
lands. The listener is Swift only: the Rust port has no LAN listener (S-538; R-95,
R-98). The Rust daemon still answers the five LAN endpoints as production Swift does:
status answers `stopped`, `lan_start` answers `denied{lan-authority-missing}`, and policy
and refresh count `capture-ledger.json` in Swift's `LANLedgerEntry` format. Rust has no
capture writer; the counts are those of `capture-ledger.json` as it stands in the layout
folder, 0 when the file is absent or does not decode: one invalid entry makes both counts 0.

The listener serves up to 16 connections at once, each on its own thread; one accepted past that is answered 503 `{"error":"busy"}` with `Retry-After: 1` and closed unread. A request must arrive whole within 15 seconds of the accept (`CommunityLANCoordinator.ioDeadlineSeconds`), and its answer must be written whole within 15 seconds of the route producing it; past either deadline the connection is shut down and closed, so a client that stops sending or reading loses only its own connection. `lan_stop` waits for the connections in flight, so it returns within about 30 seconds plus their route time.

### § 5.19: Restored install key notice (R-79)

When `db create` or `install` restores the estate key from an existing key backup
record, it writes one fixed line to stderr. The line depends on the outcome: each
outcome has its own line, and each line is the text in its block followed by one
newline.

`RecreatedFromBackup`: `db.key` was missing and the backup record was good, so
`db.key` was written from the backup.

```
Restored the estate key from an existing key backup.
```

`RestoredFromBackup` on successful provision: `db.key` was present but the wrong
length, and the backup record was good. The shared provision path,
`provide_install_key` (`commands/db/provide_install_key.rs:13-41`), replaces that wrong-length `db.key`
in place with the backed-up key through PersistenceKit's re-export of
`repair_install_key`. The repair is atomic, writes mode `0600`, and refuses a valid
differing key; it does not mint a key or discard the backup record.

```
db.key was unusable. It was replaced with the estate key from the key backup.
```

An unreadable regular `db.key` is **refused, not repaired** (ruling R-237).
EstateEncryption's repair returns `InstallKeyUnavailable` at the key path, with
`the key file cannot be read: <os>`, and writes nothing. mootx01 does no pre-read:
it reports that refusal before any manifest write, leaving `db.key` and its backup
record as found. This outcome returns no successful provision origin and prints
no restored-key notice.

A failed repair, including that unreadable-key refusal, refuses provision before
any manifest write. Its error names `db.key`, prints no key bytes, and retains
the underlying repair error as `{e}` (`commands/db/provide_install_key.rs:17-19`):

```
db.key could not be replaced with the key from the key backup. If db.key cannot be read, make it readable by its owner; otherwise move db.key aside. Then run the command again. Cause: {e}
```

The notices are defined at `commands/db/key_notices.rs:7-14`. Neither line names a filesystem
path or prints key bytes; the second line names `db.key` by its file name only. The
backup location is not printed, and the key never reaches a terminal or a log.

- **Stream.** stderr in both commands. Stdout keeps its success lines.
- **`db create`.** Only for an encrypted estate. When it recreates the key from the
  backup record (`RecreatedFromBackup`), it prints
  "Restored the estate key from an existing key backup." The line is written after
  the estate is registered, so a create that fails and unwinds writes nothing.
  `db create` cannot reach the unusable-key outcome, because it creates a new estate
  directory and refuses one that already exists (`db/create.rs:45-47`). The wrong-length-key
  repair lives in the shared `provide_install_key` path, reached by install's stale
  declaration and by upgrade, not by create. Its restore gate is the binary-level
  install test named in § 5.16, plus the `provide_install_key` unit tests
  `provide_repairs_an_unusable_key_from_its_unchanged_backup` and
  `provide_refuses_a_failed_repair_without_exposing_the_key_or_changing_files` in
  `apps/mootx01/rust/src/commands/db/tests/provide_install_key.rs`; there is no `db create` gate for this outcome.
- **`install`.** Only on the stale-plaintext declaration path (§ 5.16), and only when
  the key that path provides comes from the backup record, under either outcome. The
  line is written after the key is provided (including a successful repair) and before
  the manifest is refreshed. A failed repair writes no restored-key notice.
- **Outcomes that print a line.** Both successful restore outcomes, each with its own
  line. `RestoredFromBackup` replaces a wrong-length `db.key` in place with the
  backed-up key through `repair_install_key` in `provide_install_key`; an unreadable
  file is refused instead (R-237). `RecreatedFromBackup` writes a missing `db.key`
  from the backup. Both successful outcomes use the backup record already on file,
  so both are reported.
- **Outcomes that print nothing.** A key loaded from `db.key` (`KeyFile`), and a key
  minted by the call, which writes a new backup record and restores nothing. A
  plaintext `db create` (`--no-encrypt`) provides no key and prints nothing.
- **`upgrade` prints no restored-key notice.** Its key provision for the encryption
  offer and its manifest refresh of an empty or absent estate use the same
  `provide_install_key` path (`apps/mootx01/rust/src/commands/upgrade/offer_estate_encryption_if_needed.rs:66`, the offer
  in `offer_estate_encryption_if_needed`; `upgrade/refresh_manifest_with.rs:65`, the refresh
  in `refresh_manifest_with`). They repair a wrong-length `db.key` in
  place silently. An unreadable `db.key` is refused by EstateEncryption's repair
  (R-237), and upgrade reports that refusal. A failed repair refuses the refresh's
  manifest write or the encryption offer through the existing
  `estate manifest not refreshed: no install key for ...` or
  `Could not provision an encryption key (...).` line. Neither is a step failure: the
  refresh writes no manifest and the upgrade goes on (S-193 item 3, S-138), and the offer
  leaves the estate untouched. R-79 scopes the notice to `db create` and `install`.
- **Refusal gates (R-237).** The Rust unit gate
  `provide_refuses_unreadable_key_file` (`apps/mootx01/rust/src/commands/db/tests/provide_install_key.rs:100-139`)
  and binary-level stale-declaration gate
  `install_refuses_an_unreadable_key_beside_a_stale_declaration`
  (`apps/mootx01/rust/tests/encryption_pending_notice/install_refusals.rs:14-71`) require refusal
  without changing the key file or backup record; the binary gate also requires
  exit 1 and an unchanged plaintext declaration. Their green result depends on
  EstateEncryption's R-237 repair change: without it, repair replaces the unreadable
  file and these two gates fail. The binary-level readable-differing control,
  `install_refuses_a_readable_differing_key_beside_a_stale_declaration`
  (`encryption_pending_notice/install_refusals.rs:77-104`), already refuses through load and does
  not depend on that repair change.
- **Swift CLI (R-211).** This section specifies Rust's product file-key custody. The
  Swift CLI keeps its product install key in the Keychain on macOS (help at
  `DbCommand.swift:72` and `InstallCommand.swift:55`; off-macOS branch at
  `DbCommand.swift:83-87` and `InstallCommand.swift:147-153`). It has no `db.key` or
  file backup record, no Part 1 repair counterpart, and no R-79 restore-notice trigger.
  There is therefore no Swift counterpart test for these Rust refusal gates.
  Swift's file-key custody is harness-only (`MOOTX01_HARNESS_KEYFILE`), and Swift
  PersistenceKit re-exports none of that family; this change adds no Swift re-export.
  The stale-declaration key-before-manifest order and the retained-Keychain-item
  failure contract do apply on macOS (§ 5.16, K-229, R-200).
  The same key-before-Encrypted-manifest rule governs `upgrade`'s manifest refresh of an
  empty or absent registered SQLite estate, in both ports. Swift
  `UpgradeCommand.refreshManifest(estate:now:provideKey:removeManifest:)`
  (`UpgradeCommand+needsPlaintextDeclarationRepair.swift:24 .. UpgradeCommand+refreshManifest.swift:49`; outcome `ManifestRefreshOutcome`, `UpgradeCommand+ManifestRefreshOutcome.swift:7-28`: `refreshed`,
  `unchanged`, `declarationRepairFailed(String)`, `declarationRemovalFailed(any Error)`,
  `keyProvisionFailed(any Error)`, `writeFailed(any Error)`) takes the
  key provider and the manifest remover as parameters; the remover has no default. It first runs
  the plaintext declaration repair (§ 5.16): when `needsPlaintextDeclarationRepair(estate:fileState:)`
  (`:2843-2850`) holds, it calls the remover (`:2901-2927`), and a remover that throws ends the
  refresh with `.declarationRemovalFailed`, carrying the remover's error as thrown: no key is
  requested and no manifest is written after it. A
  remover that returns is followed by an lstat of this estate's own `estate.manifestURL`
  (`:2917-2926`): a file or link still there gives
  `.declarationRepairFailed("the plaintext declaration is still present after its removal")`, and
  an lstat failure other than `ENOENT` gives
  `.declarationRepairFailed("the plaintext declaration's removal could not be confirmed: <strerror> (os error <n>)")`,
  the text Rust's `io::Error` prints for the same errno; either ends the refresh as a throwing
  remover does. A failed repair promises that nothing later in that run of the estate steps is
  written for the estate, not that `estate.json` is as found: a removal that ran but cannot be
  confirmed may already have changed it. It
  then calls the provider before the manifest write, when the refreshed posture is encrypted, the
  estate is registered and its file is empty or absent. Ciphertext, transient and non-file
  estates request no key. A failed provision refuses the write and prints
  `estate manifest not refreshed: no install key for ...`. It writes no manifest, so an existing
  manifest stays as found and a manifest the repair removed stays absent.
  The provider is the task-local `UpgradeCommand.keyProvider` (`UpgradeCommand+keyProvider.swift:12-18`),
  whose default is `EstateOpenPosture.provideKeyWithOrigin(for:)` (Keychain) on macOS and nil
  elsewhere. The parameterless `run()` (`UpgradeCommand+keyProvider.swift:21-23`) passes `Self.keyProvider` to the single
  execution body `run(provideKey:)` (`UpgradeCommand+run.swift:10`). The seam exists so a test can bind a counting
  stub around the real `run()` and prove it forwards custody without reaching the Keychain.
  Every route reaches the refresh through the one step dispatcher,
  `performEstateStep(_:route:estate:home:provideKey:now:)` (`UpgradeCommand.swift:134-170`; the
  refresh case is `UpgradeCommand.swift:143`), and every route's list begins with the schema step, the matrix
  records upgrade, the legacy opt-out fold and the manifest refresh, in that order (§ 5.3).
  The refresh step is an estate step like any other: its failure stops the sequence at that
  step, so no later step of that run reaches that estate, and the invocation exits non-zero
  with the `refresh-manifest` step failure (§ 5.3; a normal upgrade whose `--converge-only`
  child runs and exits non-zero fails with the `child-convergence` failure and does not run
  the steps again in its own image). A failure of an earlier step (a refused schema version,
  an unavailable estate key, a failed migration or repair, a failed matrix records upgrade)
  stops the sequence before the refresh; such a stop can follow schema work already done, so
  no stop promises that nothing was written.
  Three route phases dispatch the steps: the `--backfill-only` phase (`:616-622`, its dispatch
  `:621`), the already-up-to-date phase (`:732-742`, its dispatch `:741`) and `runConvergence`
  (its dispatch `:3231`). `runConvergence` is entered from `--converge-only`
  (`:582`) and from the re-exec fallback (`:830`).
  The private wrapper `refreshManifest(estate:provideKey:now:)` (`UpgradeCommand+refreshManifest.swift:78-96`)
  passes the provider through, supplies the production remover
  `removeDeclarationThroughCatalog` (`UpgradeCommand+removeDeclarationThroughCatalog.swift:10`, `EstateCatalog.load().removeManifest(of:)`),
  prints the outcome and throws on a step
  failure; it returns nothing. A failed repair prints a line that names the estate and its
  directory and fails the step: a removal that threw rethrows the remover's error unchanged
  (S-134), and one the lstat could not confirm throws
  `StepRefusal.declarationRepairFailed(<reason>)` (S-212, fail closed, `estate.json` written no
  further). A failed manifest write prints `  ✗ estate manifest not refreshed: <error>` and
  rethrows the owner's error, failing the step. A failed key provision is not a step failure
  (S-193 item 3, S-138): it prints
  `  ✗ estate manifest not refreshed: no install key for <dir>: <error>`, writes no manifest
  and returns, so the sequence goes on and the exit status is unchanged. Off macOS the
  provider is nil and the posture is recorded
  without a key, as `db create` does (`DbCommand.swift:83-87`).
  Swift gates, in `apps/mootx01/Tests/Mootx01CLITests/UpgradeRefreshManifestKeyOrderTests.swift`
  (`:38`, `:60`, `:87`, `:112`): `anEmptyRegisteredEstateGetsItsKeyBeforeTheEncryptedManifest`,
  `aFailedKeyProvisionRefusesTheEncryptedManifestWrite`,
  `aCiphertextEstateRefreshLeavesItsKeyAndBackupRecordAsFound` and
  `aTransientEmptyEstateRefreshProvidesNoKey`. The absent-file Swift gates are
  `upgradeAbsentProvidesKeyBeforeManifest` (`UpgradeRefreshManifestKeyOrderTests+AbsentEstate.swift:14`), `upgradeAbsentRefusalLeavesManifestUntouched`
  (`UpgradeRefreshManifestKeyOrderTests+AbsentEstate.swift:27`), `upgradeAbsentTransientProvidesNoKey` (`UpgradeRefreshManifestKeyOrderTests+AbsentEstate.swift:48`) and
  `nonFileManifestPostureSkipsKeyProvider` (`UpgradeRefreshManifestKeyOrderTests+AbsentEstate.swift:59`, four file states: empty, ciphertext,
  plaintext and absent, each with and without a plaintext declaration), in the same file.
  The declaration-repair Swift gates at the seam, in `UpgradeRefreshManifestKeyOrderTests+DeclarationRepair.swift`, `+RepairFailsClosed.swift` and `+RepairPopulation.swift`, inject the remover:
  `aStalePlaintextDeclarationIsRemovedThenKeyedAndWrittenEncrypted` (`UpgradeRefreshManifestKeyOrderTests+DeclarationRepair.swift:17`),
  `aFailedDeclarationRemovalFailsClosed` (`UpgradeRefreshManifestKeyOrderTests+DeclarationRepair.swift:42`; the manifest bytes are unchanged and no key is
  requested), `aRemovalBoundToAnotherDirectoryFailsWithRecordMismatch` (`UpgradeRefreshManifestKeyOrderTests+DeclarationRepair.swift:68`; the production
  remover on a record whose name the catalog registers at another directory: the outcome is
  `.declarationRemovalFailed` carrying `recordMismatch`, both manifests' bytes are unchanged
  and no key is requested),
  `aRemovalThatLeavesTheDeclarationFailsClosed` (`UpgradeRefreshManifestKeyOrderTests+RepairFailsClosed.swift:17`; a remover that returns
  without deleting; the outcome is exactly
  `.declarationRepairFailed("the plaintext declaration is still present after its removal")`,
  the manifest bytes are unchanged and no key is requested),
  `aDanglingLinkLeftAtTheManifestPathFailsClosed` (`UpgradeRefreshManifestKeyOrderTests+RepairFailsClosed.swift:44`; a remover that deletes the manifest and
  leaves a dangling link there; the same still-present outcome, no key requested, the link still
  in place and nothing written through it), `anUnconfirmableRemovalFailsClosed` (`UpgradeRefreshManifestKeyOrderTests+RepairFailsClosed.swift:76`; a
  remover that leaves the estate directory mode 0000, so the lstat fails with a permission error;
  the outcome is exactly `.declarationRepairFailed("the plaintext declaration's removal could not
  be confirmed: Permission denied (os error 13)")`, or the still-present outcome when run as root,
  the manifest bytes are unchanged and no key is requested; these two are the Swift twins of
  `declaration_repair_fails_closed_on_a_link_or_an_unconfirmed_removal`),
  `aDatabaseFileExcludesTheDeclarationRepair` (`UpgradeRefreshManifestKeyOrderTests+RepairPopulation.swift:19`; empty, plaintext and
  ciphertext files) and `theDeclarationRepairSkipsEstatesOutsideItsPopulation` (`UpgradeRefreshManifestKeyOrderTests+RepairPopulation.swift:46`).
  The inverted-posture Swift gate is
  `upgradeAbsentKeepsDeclaredPosture` (`apps/mootx01/Tests/Mootx01CLITests/EmptyEstateFileStateTests.swift:18`).
  The four first-listed gates have Rust twins in
  `commands::upgrade::manifest_posture_tests` (`apps/mootx01/rust/src/commands/upgrade/manifest_posture_tests/key_provision.rs:6`,
  `:30`, `:57`, `:99`; the last is `a_transient_empty_estate_refresh_provides_no_key`).
  The inverted-posture Rust gate is `upgrade_absent_posture_defaults_to_encrypted_unless_declared_plaintext`
  (`manifest_posture_tests/posture.rs:16`). The absent-file Rust gates are `upgrade_absent_registered_estate_gets_key_before_manifest`
  (`manifest_posture_tests/upgrade_absent.rs:4`), `upgrade_absent_failed_provision_leaves_manifest_untouched` (`:20`),
  `upgrade_absent_failed_provision_preserves_existing_encrypted_manifest_bytes` (`:35`; a
  refused provision leaves an existing encrypted manifest's bytes unchanged) and
  `upgrade_absent_non_sqlite_never_resolves_a_key` (`:3494`; four file states, each with
  and without a plaintext declaration), in the same module. The declaration-repair Rust gates
  in the same module are `plaintext_declaration_needs_repair_truth_table`,
  `declaration_repair_removes_then_refreshes_to_encrypted_with_a_key`,
  `declaration_repair_failure_writes_nothing_and_returns_false`,
  `a_removal_bound_to_another_directory_fails_with_record_mismatch` (`:3230`; the production
  remover on a record whose name the catalog registers at another directory: the step fails with
  the owner's `RecordMismatch`, both manifests' bytes are unchanged and no key is made),
  `declaration_repair_that_leaves_the_declaration_in_place_writes_nothing_and_returns_false`
  (a remover that returns Ok without deleting),
  `declaration_repair_fails_closed_on_a_link_or_an_unconfirmed_removal` (a dangling link
  left at the manifest path, and an lstat that fails with a permission error),
  `declaration_repair_does_not_fire_over_a_database_file` and
  `declaration_repair_does_not_fire_outside_its_population`. The gate names still say
  "returns false"; each asserts the step's failure result. The post-removal check
  itself is `declaration_removed`, which `refresh_manifest_with` runs after a
  remover that returns Ok (`:3759`). The actual-entry
  gates are Swift `apps/mootx01/Tests/Mootx01CLITests/UpgradeAbsentEstateTests.swift`
  (`upgradeAbsentEncryptedEntryThenFirstOpenIsCiphertext`;
  `upgradeAbsentPlaintextEntryKeepsPlaintext` (`UpgradeAbsentEstateTests+DeclarationRepair.swift:79`), an explicit 1.19 plaintext declaration
  whose bytes the upgrade leaves unchanged;
  `upgradeAbsentPostgreSQLEntryKeepsPostureAndNeverProvidesKey`) and Rust
  `apps/mootx01/rust/tests/encryption_pending_notice/upgrade_absent_gates.rs`, `upgrade_absent_*` (`:85`, `:93`,
  `:102`; the plaintext case declares explicit 1.19 bytes). The declaration-repair actual-entry
  gates are, in the Swift file, `upgradeV118PlaintextDeclarationRepairsToEncryptedCiphertext`,
  `upgradeV118PlaintextWithRefusedKeyLeavesNoDeclaration` (the upgrade half
  only, because the Swift first open reaches the Keychain and has no custody seam),
  `upgradeV118PlaintextWithLegacyMarkerStaysPlaintext`,
  `upgradeV118PlaintextWithPlaintextDatabaseStaysPlaintext`,
  `upgradeV118PlaintextWithZeroLengthDatabaseStaysPlaintext` and
  `upgradeV118PlaintextWithFailedRemovalFailsClosed`; and, in the Rust file,
  `upgrade_v118_plaintext_declaration_without_database_upgrades_to_encrypted` (`:351`),
  `upgrade_v118_plaintext_declaration_with_failed_key_provision_leaves_no_plaintext` (`:401`;
  upgrade and first open), `upgrade_v118_plaintext_with_legacy_marker_stays_plaintext` (`:472`),
  `upgrade_v118_plaintext_with_nonempty_database_stays_plaintext` (`:493`),
  `upgrade_v118_plaintext_with_zero_length_database_stays_plaintext` (`:511`) and
  `upgrade_v118_plaintext_declaration_with_unremovable_manifest_fails_closed` (`:541`; an
  unwritable estate directory makes the real removal fail, and the upgrade exits non-zero with a
  line naming the estate and its directory) and
  `upgrade_converge_only_with_unremovable_manifest_fails_closed` (`:612`; the same fixture on
  `upgrade --converge-only`, whose estate steps run in `run_convergence`: non-zero exit, the
  shared failure line on stdout, the declaration bytes unchanged, no key and no database file).
  The Swift twins of that route gate, in
  `apps/mootx01/Tests/Mootx01CLITests/UpgradeForwardingRouteTests.swift`, drive the real
  parameterless `run()` on a v1.18 plaintext declaration over no database file in a read-only
  estate directory: `convergeOnlyFailedDeclarationRemovalFailsClosed` (`:79`, `--converge-only`)
  and `alreadyUpToDateFailedDeclarationRemovalFailsClosed` (`:98`, the already-up-to-date hold);
  each requires the route to fail closed with the declaration bytes unchanged. The custody-forwarding gates for the production
  entry are, in `UpgradeAbsentEstateTests.swift`,
  `parameterlessRunForwardsKeyCustodyToTheExecutionBody`, which binds `keyProvider` to a
  counting stub and calls the parameterless `run()` on an absent encrypted registered estate,
  asserting the stub was called once, the manifest stays encrypted and no key file or database
  appears; and `macOSProductionKeyProviderDefaultIsNotNil` (`UpgradeProductionKeyProviderDefaultTests.swift:22`), which reads `keyProvider`
  outside any binding and asserts the production default is non-nil without calling it (a call
  would open the real Keychain). The `--backfill-only` route's refresh (`UpgradeCommand.swift:391`)
  is pinned by that parameterless `run()` gate. The other three routes have behavioural gates of
  their own, in `apps/mootx01/Tests/Mootx01CLITests/UpgradeForwardingRouteTests.swift`:
  `convergeOnlyForwardsKeyCustody` (`:39`, `--converge-only`),
  `alreadyUpToDateForwardsKeyCustody` (`:56`, the already-up-to-date hold) and
  `reExecFallbackForwardsKeyCustody` (`UpgradeForwardingRouteTests+ReExec.swift:38`, the re-exec fallback). Each drives the real
  parameterless `run()` with `keyProvider` bound to a counting stub on an absent encrypted
  registered SQLite estate with no `db.key`, and asserts one provider call and an encrypted
  manifest. The routes bind four module-internal test seams, each nil in production:
  `homeDirectoryOverride`, `releaseDownloaderOverride`, `installStepsFactory` (read by
  `installSteps`) and `codexPluginRunnerOverride` (`UpgradeCommand+TestSeams.swift:5`, read by
  `codexPluginRunner()`, `UpgradeCommand+TestSeams.swift:12-14`). The re-exec gate binds a stub Codex runner through the
  fourth seam, so no `codex` process starts, and asserts the stub recorded exactly one
  `plugin list --json` call on the scratch home. A `provideKey: nil` at the `--converge-only` call into `runConvergence` (`:582`), at
  the up-to-date phase's dispatch (`:741`) or at the re-exec call into `runConvergence`
  (`:830`) turns that route's gate red. A `nil` at the dispatch inside `runConvergence`
  (`:3231`) turns both the converge-only and the re-exec gates red. The four-step opening of
  every route list, the single dispatcher case for the refresh and the three dispatch sites
  that forward the key custody are pinned by the source test
  `everyRouteBeginsWithSchemaMatrixRetireRefresh`
  (`apps/mootx01/Tests/MootInstallerCoreTests/UpgradeCommandSourceTests+RouteOrder.swift`). A dropped provider has this consequence on macOS for an absent or empty estate
  file: an encrypted manifest without a Keychain key, which the next open refuses
  (`EncryptedManifestWithoutKey`), so availability is lost and the estate is not written in
  plaintext. What only a source read can show is that
  the macOS default calls `EstateOpenPosture.provideKeyWithOrigin(for:)` and not another non-nil
  closure, and that the off-macOS default is nil; nothing at run time pins those two facts. The Rust gate that a
  transient absent estate is given no key is
  `commands::upgrade::manifest_posture_tests::key_provision::upgrade_absent_transient_provides_no_key`.
  The Rust absent-postgres real-entry gate is
  `upgrade_absent_postgres_real_entry_does_not_provision_or_connect`
  (`apps/mootx01/rust/src/commands/upgrade_postgres_tests.rs:204`).
  The Rust refresh is `refresh_manifest_with` (`upgrade/refresh_manifest_with.rs`; repair `:29`;
  provision `:65`). It takes the manifest remover and the backup resolver as required
  parameters, runs the declaration repair first (`plaintext_declaration_needs_repair`), confirms a remover's Ok with `declaration_removed`, an lstat of
  this record's manifest path that counts only NotFound as removed, and returns a
  `StepResult` (`Result<(), StepCause>`), not a `bool`. It fails the step when the removal
  failed (the remover's cause, kept as returned) or could not be confirmed (a refusal for a
  declaration still present; an owner cause holding the lstat's `io::Error`, prefixed
  `the plaintext declaration's removal could not be confirmed: `), after printing a line that
  names the estate and its directory, and when the manifest write fails, after printing
  `  ✗ estate manifest not refreshed: <error>` (an owner cause, S-134). A refused key
  provision prints `  ✗ estate manifest not refreshed: no install key for <dir>: <error>`,
  writes no manifest and returns `Ok` (S-193 item 3, S-138), so it is not a step failure and
  the exit status is unchanged. `refresh_manifest` supplies the production remover
  `remove_declaration_through_catalog` (`EstateCatalog::load()`, then
  `remove_manifest(record)`) and the platform-default backup location.
  It is reached only through the step dispatcher `execute_estate_step` (`:662-691`, the refresh
  arm `:667`), on the estate-only route (hold `:364-367`) and the convergence route
  (`run_convergence`, `:592-608`); a failed refresh stops the route at that step (§ 5.3), so no
  later step of that run reaches that estate and the invocation exits non-zero. After a
  `--converge-only` child that ran and exited non-zero (`converge_after_install` and
  `after_reexec`, `upgrade/reexec_convergence.rs:11`, `upgrade/after_reexec.rs:6`), the normal upgrade fails with the
  `child-convergence` failure and does not run `run_convergence` again, as Swift does (§ 5.3);
  only a child that could not be launched falls back to `run_convergence` in the current image.

### § 5.20: Pre-encryption orphan refusal (R-93)

The guard refuses an estate whose canonical file is absent, a dangling link, or
zero-length while `<estate>.pre-encryption` exists. That aside is the recovery file
of a swap that did not finish (ESTATEENCRYPTION_SPEC § 4.1). The guard is
`EstateEncryptionMigrator.checkPreEncryptionOrphan(at:)` in Swift
(`packages/libs/EstateEncryption/Sources/EstateEncryption/Detection/EstateEncryptionMigrator+CheckPreEncryptionOrphan.swift:52`)
and `check_pre_encryption_orphan(path)` in Rust
(`packages/libs/EstateEncryption/rust/src/check_pre_encryption_orphan.rs:38-62`, re-exported by PersistenceKit).

**What the guard checks.** Both ports make the same two probes:

- The canonical path is probed with `stat`, which follows a link. The guard goes on
  to the aside only when that probe finds nothing (the file is missing, or it is a
  link whose target is missing), or finds a zero-length regular file, directly or
  through a link. Any other result passes, a non-empty file included.
- The aside is probed with `lstat`, which does not follow a link. Only an absent
  aside passes. Any entry there refuses, a dangling link included.

Its refusal is `MigrationError.preEncryptionOrphan(recovery:)` in Swift and
`MigrationError::PreEncryptionOrphan { recovery }` in Rust, where `recovery` is the
aside path. Both ports carry the same one-line text, with `<recovery>` replaced by
the aside path (Swift `MigrationError+Description.swift:60-68`; Rust `Display`,
`migration_error/display.rs:77-83`):

```
the estate file is missing and <recovery> holds the estate as it was before encryption. MOOTx01 will not create a new estate in its place. Nothing was written. Rename <recovery> back to the estate's own name, without the .pre-encryption suffix, then start again.
```

The zero-length case has no wording of its own: a zero-length canonical file beside
an aside is refused with this same text, which says the estate file is missing.

**Guarded entry points.** In Rust the guard runs before any estate create in these
commands: every Rust entry point below calls it at the cited site. The Swift commands
reach it through the shared open path; Current state lists the routes, and the one
divergence, Swift `db create`, which refuses an orphaned name before it reaches the guard.

- `db create` (guard at `db/create.rs:33`), `install` (`install.rs:110`, and a second time at
  `install.rs:178`, below) and `upgrade` (`upgrade.rs:273`, before any step, `--check`
  included).
- `serve` (`serve.rs:705`, in `runtime_estate_for_record`; guard at `serve.rs:720-721`). The served
  estate and each mount reach it (`serve.rs:340`, `serve.rs:358`).
- `preference`, `facts`, `jev-judge` and `recall-effort`. These reach the guard through
  `estate_path` (`preference/estate_path.rs:13-38`), which runs it at `preference/estate_path.rs:21`, after the
  catalog record is known and before `EstateOpenPosture::resolve_with_key_origin` (`preference/estate_path.rs:23`).
  `provision_database` (`db/provision_database.rs:17`) does not check again. Its callers run the guard
  first: `create` does, and `estate_path` does before it calls `provision_if_missing`
  (`preference/estate_path.rs:45-56`), which provisions an absent or zero-length estate through
  `provision_database`.

**Required behaviour.** Once a guarded entry point calls the guard:

- A refusal stops the command before any estate create, except that an orphaned mount is skipped while serve continues (§ 5.17). The refused estate creates no estate file or
  manifest, and it renames and removes nothing. The check is read-only
  (ESTATEENCRYPTION_SPEC § 4.1, step 4). One write can still happen before the refusal,
  and Current state lists it: the catalog file. The second `install` site (`install.rs:178`)
  is the exception: it runs after `handle_existing_database`, so a `--replace-db` that
  already trashed the estate has done so before the refusal. Nothing further is written.

**The install replace and the aside.** `install --replace-db` moves the estate's files to
the Trash so that a fresh estate can be created in the same directory. The pre-encryption
aside, `<estate>.pre-encryption`, and its `-wal` and `-shm` siblings are part of that
estate, so the replace includes them (`replaceable_estate_files`, `install/replaceable_estate_files.rs`). The names
are the ones the swap gives them (`swap_files_in_place`, through `swap_files_in_place_with`, `EstateEncryption/rust/src/swap_files_in_place_with.rs:15,22`):
the database file name with `.pre-encryption` appended, then the sidecar suffix. A replace
that left the aside behind would leave the orphan this section refuses, and the next open
would refuse the estate the user had just replaced. The second `install` site covers an
orphan that a replace leaves anyway, such as a dangling aside link, which the replace's
`exists()` filter skips. Only `--replace-db` reaches that site, and no test run can take it
without moving the developer's estate to the Trash. Its coverage is by inspection.
- A refusal other than a skipped mount exits with the operational-failure code `1`, `exit::FAILURE`
  (`apps/mootx01/rust/src/exit.rs:7`; MOOTX01_CLI_INTERFACE § 4.1). No exit code is
  added for the refusal.
- The user recovers by renaming `<estate>.pre-encryption` back to `<estate>` and
  running the command again. The guard does not rename the aside.
- The check and the create are separate calls, so an aside or a canonical entry that
  changes between them is not seen. Neither ESTATEENCRYPTION_SPEC § 4.1 nor § 12
  records this window.

**Current state.** Both ports run the guard. Rust calls it from every entry point
above, at the sites cited there. The Rust library opens run it as well: GeniusLocusKit's
`EstateOpenPosture::resolve_file_with_key_origin`
(`packages/kits/GeniusLocusKit/rust/src/estate_open_posture/resolve_file.rs:68`), and PersistenceKit's
`refuse_pre_encryption_orphan` (`packages/kits/PersistenceKit/rust/src/encryption/refuse_pre_encryption_orphan.rs:16-18`),
which `decide_file_key` calls for an absent or empty file and again for a file that
classifies as ciphertext (`encryption/decide_file_key.rs:69`, `:80`), and which the SQLite opens call
(`packages/kits/PersistenceKit/rust/src/sqlite/sqlite_storage_new.rs:153`, `sqlite/impl_storage_for_sqlite_storage.rs:577`, `sqlite/sqlite_shard.rs:44`, `sqlite/admission/refuse_before_open.rs:17`).

Swift runs it at two shared points, and every Swift command reaches one of them before
it creates or opens the estate file:

- GeniusLocusKit's `EstateOpenPosture.refusePreEncryptionOrphan`
  (`packages/kits/GeniusLocusKit/Sources/GeniusLocusKit/EstateOpenPosture+FileGuards.swift:46-52`),
  called by `resolveWithKeyOrigin(databaseURL:registered:manifest:)`
  (`EstateOpenPosture+resolveWithKeyOriginForFileCustody.swift:33`, declared at `:26`; where Security or PersistenceKitSQLite cannot be imported, `EstateOpenPosture+resolveWithKeyOriginForFile.swift:52`, declared at `:42`) and by the private
  `provideDeclaredKeyWithOrigin` (`EstateOpenPosture+provideDeclaredKeyWithOrigin.swift`, declared at `:26`; guard at `:32`). The public
  `provideKeyWithOrigin(databaseURL:manifest:)` (`EstateOpenPosture+provideKeyWithOrigin.swift:58`) and `provideKeyWithOrigin(for:)` (`:29`)
  reach that provider where Security and PersistenceKitSQLite can be imported; elsewhere they run the guard themselves (`:64`, `:33`) and throw `unsupportedPlatform`. Both guard calls run before any key call: no key is probed, read or created
  first. In `resolveWithKeyOrigin` the R-55 other-links check (`EstateOpenPosture+resolveWithKeyOriginForFileCustody.swift:30-32`)
  runs before it, so a zero-length file with other links beside an aside gets the
  other-links refusal, not the guard text. Rust's `resolve_file_with_key_origin` has the same
  order (`estate_open_posture/resolve_file.rs:61-63`, guard at `:68`). It maps the
  guard's error to `EstateOpenPosture.Error.preEncryptionOrphan`, whose description is the
  guard text. The record forms judge the record's own manifest under the record's name:
  `resolveWithKeyOrigin(for:)` (`EstateOpenPosture+resolveWithKeyOrigin.swift:40`) reads it eagerly through
  `manifestEncryption` and decides from it; `provideKeyWithOrigin(for:)` reads it before custody for
  its off check only, and a refusal surfaces only at mint, after the guard and the existing-key
  lookups (GENIUSLOCUSKIT_SPEC, Encryption off and Port reach). A command that holds a catalog record
  reads its encryption and key through `resolveWithKeyOrigin(for:)`, never through
  `existingKey(databaseURL:)`, which judges the directory's manifest and refuses a record renamed
  without moving its directory: `db delete`'s estate-id read and `install`'s reuse step take the
  record form after their absent and empty checks (ADR 0299).
  `serve`, `preference` and `facts` (the shared open, `withOpenEstate.swift:39`),
  `upgrade`, `reindex`, `dream`, `drain` and the community daemon's estate host reach the guard through
  `resolveWithKeyOrigin(for:)`; `upgrade`'s key provision reaches it through
  `provideKeyWithOrigin(for:)`.
- PersistenceKit's `SQLiteConnection.refusePreEncryptionOrphan(at:)`
  (in `packages/kits/PersistenceKit/Sources/PersistenceKitSQLite/SQLiteConnection.swift`),
  run by every SQLite open: the connection's init and reopen, `SQLiteStorage`, `SQLiteShard`
  and the geometry store. It rethrows the refusal as `StorageError.backendError`, carrying
  the guard text.

**Registered-first refusal (`db create`, `db register`).** After catalog selection, both
commands read the value through the owner's registered lookup (`registeredRecord(selecting:)`,
Rust `registered_record_selecting`). A value that matches a registered record is refused
with "an estate named '<matched name>' is already registered", which names the matched
record, not the typed value. The exit code and stream are those of the existing duplicate
refusal. In `db create` the refusal comes before the directory check and before any
manifest, key, backup, provisioning, password or registration step. In `db register` it
comes before the manifest is checked or read. Initial catalog creation and adoption are
outside this no-subsequent-effects claim. The read-only orphan guard keeps its place in
each port (§ 10.1 D-18): Rust `db create` runs it after the registered lookup but before the
duplicate refusal, so an orphaned match shows the recovery text; Swift reaches no guard
before its refusal, and `db register` runs no guard in either port. An unmatched bare name
creates or registers as before, and an unmatched path still needs `--no-encrypt` to create,
which creates plaintext by the owner's choice.

Swift `db create` does not show the orphan recovery text. `DbCreateCommand.performCreate` refuses a registered
match with "an estate named '<name>' is already registered" (`DbCreateCommand+performCreate.swift:45`) and an
existing estate directory with "'<dir>' already exists" (`DbCreateCommand+performCreate.swift:63`), then
creates the directory (`DbCreateCommand+performCreate.swift:71`). An orphaned estate's aside lives inside its
estate directory, so an orphaned estate, named or reached by the path that names its
directory, always meets one of those two refusals first. Only
then, on the encrypted path on macOS, does the provider (`DbCommand.swift:80-82`) call
`provideKeyWithOrigin(for:)` (`DbCommand.swift:81`), which runs the guard on the directory
this create has just made, where no aside can be. With `--no-encrypt`, or off macOS, no key
is provided and the guard is not called. Rust runs the guard (`db/create.rs:33`) after registered
lookup (`db/create.rs:20`) but before the duplicate refusal (`:35`) and directory check (`:45`), so it shows the recovery
text. § 10.1 D-18 records the divergence. Neither port creates anything over the aside.

Swift `install` opens the estate database only on a reuse, through
`ReusedEstateAdoption.adopt` (`InstallCommand+ExistingDatabase.swift:57`, `:802`), which refuses a
zero-length estate beside an aside. Its stale-plaintext replacement on macOS reaches
the guard through `provideKeyWithOrigin(for:)` (`InstallCommand.swift:144-155`,
§ 5.16); a guard refusal fails provision before the manifest write. A replace and the
other install paths, including `--no-encrypt` and off macOS, only classify the file
with `EstateOpenPosture.fileState` (`EstateOpenPosture+FileState.swift:32`), which does not
look for the aside; the first open,
by `serve`, reaches the guard. The maintainer tooling's estate-surgery tool calls
the guard too.

The Rust trace, per command. Each row gives the guard site, the refusal as the command
prints it, and what the command writes before the guard runs:

| Command | Guard | Refusal on stderr, exit 1 | Writes before the guard |
|---|---|---|---|
| `db create` | `db/create.rs:33` | the `MigrationError` text (`packages/libs/EstateEncryption/rust/src/migration_error/display.rs:77-83`), bare | catalog file, if absent (`db/create.rs:19`) |
| `install`, first site | `install.rs:110` | `mootx01: <text>` (`install.rs:110-113`) | catalog file, if absent (`install.rs:103`) |
| `install`, posture site | `install.rs:178` | `mootx01: <text>` (`install.rs:178-181`) | settings seed (`install.rs:136`); reuse or replace in `handle_existing_database` (`install/handle_existing_database.rs:21`), where a replace trashes the estate's files and the aside with them. A reuse runs `adopt_reused_estate` (`adopt_reused_estate.rs:15`; Swift `ReusedEstateAdoption.adopt`, `ReusedEstateAdoption.swift:26`). An absent database is not opened here, and a zero-length one runs only the pre-encryption orphan guard (below). Any other database is admitted before anything is written, by GeniusLocusKit's online admission (Rust `admit_migration_chain`; Swift `GLKMigrationCatalog.admit(storage:offlineUpgrade: false)`), which passes only a current format stamp at the current storage layout. Install never migrates an estate. An unstamped, older or newer stamp, or an older or absent layout, ends the reuse with the admission's refusal text alone, printed as `  ✗ Could not adopt the existing estate: <text>`, which ends with the `run mootx01 upgrade` advice. A refused reuse writes nothing, never stamps 1.0, and leaves the moot-mgr history store and the active estate unchanged. A current estate is then activated and opened, in both ports, with no repair and no layout call (install's own code calls no kit upgrade routine and mints no `SchemaUpgradeAdmission`; the schema-migrations targets are linked into the one `mootx01` binary for its `upgrade` command, ADR 0203 and ADR 0206, and a current estate needs no step); a failure there prints `  ✗ Could not adopt the existing estate: cannot upgrade reused estate <path>: <error>`. An older estate is upgraded only by `mootx01 upgrade`, which install offers with the consent prompt (Upgrade steps under ADR 0203). Status: on develop the reuse repairs and lays out before any admission, passes an unstamped estate, and its open converts a long-name `_storagekit_audit` layout; the ADR 0203 conversion removes all three. The open opens the estate through PersistenceKit's SQLite storage with an empty declaration (`adopt_reused_estate.rs:33-41`): PersistenceKit keys the file, converts nothing, and a ciphertext estate with no key available fails the open. Any failure is shown as `  ✗ Could not adopt the existing estate: <text>` (`install/handle_existing_database.rs:70`) and aborts the reuse before the moot-mgr history store is trashed or the active estate changes. The storage open goes through `persistence_kit::sqlite_open_v2`, the R-261 recorded-initialisation gate: when SQLite's recorded first initialisation failed, the refusal text is passed through unchanged (the `StorageError::SqliteInitializeFailed` Display, `packages/kits/PersistenceKit/rust/src/error.rs:183-187`, by `format_reuse_open_error`, `adopt_reused_estate.rs:47-52`); any other storage error reads `cannot inspect reused estate <path>: <error>`, and a schema-open failure `cannot upgrade reused estate <path>: <error>` (`adopt_reused_estate.rs:41`). A zero-length estate is never opened or written: it runs only the pre-encryption orphan guard, so one beside an aside is refused as `  ✗ Could not adopt the existing estate: cannot inspect reused estate <path>: <text>` (`adopt_reused_estate.rs:29-31`). The first site refuses that state earlier, so the reuse refusal is reached only by an aside that appears after it |
| `upgrade` | `upgrade.rs:273` | `mootx01 upgrade: <text>` (`upgrade.rs:273-275`) | catalog file, if absent (`upgrade.rs:259`) |
| `serve` | `serve.rs:705` (`runtime_estate_for_record`; guard at `serve.rs:720-721`) | The served estate's refusal is fatal: `mootx01 serve fatal: estate encryption posture unavailable: <text>` (`serve.rs:343`). A mount's refusal is skipped and reported with no recovery hint: `mootx01 serve: mount '<name>' skipped: <text>.` (`serve.rs:362-364`, § 5.17); a period already ending `<text>` is not doubled | catalog file, if absent (`serve.rs:203`); `report_estate_fatal` on the served estate's refusal (`serve.rs:344-345`) |
| `preference`, `facts`, `jev-judge`, `recall-effort`, `candidate-pick` | `preference/estate_path.rs:21` (Swift `withOpenEstate`) | the open's refusal text, no prefix (`preference/run.rs:48-51`, `facts.rs:31-34`, `recall_settings/run.rs:21-24`, `jev_judge/run.rs:32-35`) | catalog file, if absent (`preference/estate_path.rs:14`); database, if absent or zero-length. On a plaintext creation stderr prints once, before the open: `mootx01 <command>: created estate '<name>' UNENCRYPTED at <dir>. Run `mootx01 upgrade` at any time to encrypt it.` A creation of an estate recorded `off` prints `mootx01 <command>: created estate '<name>' UNENCRYPTED at <dir>.`, with no upgrade sentence (§ 5.9). Status: the zero-length creation and the notice come with mootx01's `mx-corpus-migrate-in-upgrade`; on develop only an absent database is created |

`EstateCatalog::open` creates the catalog file when it is absent
(`packages/kits/GeniusLocusKit/rust/src/estate_catalog/open.rs:16-22`, `create_and_load.rs:21-28`). On
Windows, the same open first runs base-directory adoption, which can move legacy items
into the configuration directory (`apps/mootx01/rust/src/core/estate_adoption/adopt_before_catalog_open.rs:30-44`).

**The `preference` family.** `estate_path` runs the guard before `EstateOpenPosture::resolve_with_key_origin`
(`preference/estate_path.rs:21`, `preference/estate_path.rs:23`). An orphan is refused there, so the resolve does
not reach the step that loads or mints the install key. The refusal is the same with HOME
set and with HOME unset.

### § 5.21: launchd isolation

launchd keys a job by `gui/<uid>/<label>`, not by the HOME a process is given. A scratch
home therefore isolates nothing: a `bootout` of a scratch plist boots out the operator's
live job. Every `/bin/launchctl` call that `MootInstallerCore` makes goes through one
function, `LaunchAgent.runLaunchctl(_:homeDirectory:)`. It is the only place that starts a
process for launchctl.

**Permission.** `launchctlPermitted(homeDirectory:environment:)` is true only when both homes
resolve to the real home:

- the home the operation acts on (`homeDirectory`), and
- the process `HOME`, read from `environment`. The parameter defaults to the live process
  environment, so production callers pass only `homeDirectory`.

The real home is the password-database home of the calling uid (`getpwuid(getuid())`,
`pw_dir`). Paths are compared after `realpath(3)`, so a symlink is followed and `.`, `..`
and trailing slashes do not change the answer. An unset or empty `HOME` is read as the real
home. A uid with no password entry is refused.

The second leg exists because `FileManager.homeDirectoryForCurrentUser` ignores `HOME` and
honours `CFFIXED_USER_HOME` instead. A command can act on the real home while the process
runs under a substituted `HOME`, and that combination is refused.

**Refusal.** A refused call starts no process and does not consult the test executor.
`runLaunchctl` returns code `-2` (`launchctlRefusedCode`). That is distinct from `-1`, which
means `/bin/launchctl` could not be started. The detail names both homes and carries the
marker `launchd unavailable here`.

| Entry point | Result when refused |
|---|---|
| `install`, `installDaemon`, `restart`, `activateDaemonBundleEnabled` | `.launchctlFailed` with the refusal detail; no launchctl call |
| `startDaemon` | `false` |
| `stopDaemon` | `false`: nothing was stopped |
| `isDaemonRunning` | `false` |
| `uninstall`, `uninstallDaemon`, `uninstallDaemonBundle` | no `bootout`; the plist file is still deleted |
| `EstateEncryptionMigrator.DaemonControl.launchd(homeDirectory:)` | running, stop failed, start failed; no call |

`bootstrapJob` checks permission before its first call. A refusal therefore returns at once,
and the verify loop does not sleep.

**Test seam.** `LaunchAgent.$launchctlExecutor` is a package task-local. A test binds it with
`withValue` to observe calls without spawning them. It is not an environment variable, so a
subprocess cannot set it. No shipped code binds it. `runLaunchctl` reads it and, when it is
nil, starts /bin/launchctl. A subprocess CLI test runs with it nil and is held to the home
guard alone.

**Behaviour under the real home.** When `HOME` and the operated-on home are the real home,
the launchctl argument vectors are the same as before. Two changes are deliberate:

- `mootx01 enable` and `mootx01 disable` restart the daemon through `startDaemon`. That path
  runs the teardown wait, `bootstrap`, verification and `kickstart -k`. It replaces two raw
  `Process` spawns with a fixed one-second pause. On failure the command prints
  `✗ daemon restart failed` and exits `1`.
- A process whose `HOME` differs from the password-database home is now refused launchctl
  in production too. This is fail-closed by design.

**Maintainer tooling.** The maintainer tooling's estate-surgery tool does not go through
`runLaunchctl`. It carries its own guard, of the same shape:

- its process runner refuses to start `/bin/launchctl` in a test host, that is, in a
  process with a loaded `.xctest` image;
- every one of its launchd daemon-control calls is refused unless both the home it
  operates on and the process `HOME`, after `realpath(3)`, equal the real home from the
  password database (`getpwuid`). An unset or empty `HOME` is read as the real home, and a
  uid with no password entry is refused. A refusal carries the marker
  `launchd unavailable here`.

A test that injects its own recording runner is not refused by the test-host check, and
it starts no process. The Rust port issues no launchctl call.

### § 5.22: Option syntax

Both binaries, `mootx01` and `mootai`, read declared long options the same way
in Swift and Rust (R-218, including its 2026-10-22 correction; K-273).
Swift uses swift-argument-parser 1.8.2's default parsing, unchanged; Rust
follows it. These rules concern declared long options, not ArgumentParser's
own `--help` / `--version`, short options with `=`, or the tails below.

- `--name value` and `--name=value` give the same value. In the attached
  form, the value is everything after the first `=`: `--name=a=b` gives `a=b`.
- An empty attached value is ignored. `--name=` reads as a bare `--name`:
  it takes the next token as its value, subject to the same rules, or reports
  the missing-value error. To pass an empty value, use a separate empty token,
  `--name ""`.
- A separate dash-leading token is not a value and produces the option's
  missing-value usage error, including when that token is `--`. The exceptions
  are a lone `-` and a separate empty token `""`, both of which are values.
  The attached form accepts a dash-leading value: `--name=-x` gives `-x`.
- A flag that takes no value refuses a non-empty attached value, such as
  `--flag=x`, as a usage error. `--flag=` reads as the bare flag. This applies
  to `--json`, `--stress` and `--hold`, for example.

Rust `mootx01` reads declared options through `read_long_option`
(`rust/src/cli/expect_help_or_end.rs:14 .. cli/read_long_option.rs:29`), before matching positional arguments. Rust
`mootai` uses `option_value` (`rust/src/bin/mootai/options.rs:16 .. bin/mootai/option_value.rs:4`) from `parse`
(`bin/mootai/parse.rs`, serve) and `parse_bench_on` (`bin/mootai/parse_bench_on.rs`, bench).

**Preference positionals.** `preference get` and `preference set` recognise
`--db value` / `--db=value` and `--help` / `-h` in any position before a
flag-position `--`, including before the key or between the key and value,
as ArgumentParser does. Declared options are read before assigning tokens
to positionals, which fill key then value in order. The terminator itself
supplies neither: `preference get --` is a missing-key usage error. After
it, every token is positional, including `--db=work` and `--help`. Before
it, an unknown dash-leading token is an unexpected-argument usage error;
a lone `-` and an empty token remain positionals. Extra positionals are
usage errors. Missing keys/values keep the Rust diagnostics
`Error: 'preference get <key>' requires a value.` and
`Error: 'preference set <key> <on|off>' requires a value.`; help still gives
`HelpFor("preference")`. The implementation is `parse_preference`
(`rust/src/cli/parse_preference.rs:33-91`); Swift's declarations are
`PreferenceGetCommand.swift:18` through `PreferenceSetCommand.swift:31`, unchanged.

**Tails retain their grammar.** Tokens after a flag-position `--` are not
read as declared options. Neither are the unclaimed tokens in the Swift
`.allUnrecognized` tails of `query` (`QueryCommand.swift:65`), `botlink call`
(`BotLinkCommand.swift:93`) and `facts floor` (`FactsFloorCommand.swift:19`), or
the `.postTerminator` tails of `mootai serve` and `mootai bench`
(`Sources/MootAIProgram/MootAICommand+Serve.swift:19`, `MootAICommand+Bench.swift:46`). Declared options
before a terminator, such as `query <verb> --db=<dir>`, follow the rules above;
the option grammar does not extend to tool or engine arguments.

- `query` drops the first `--` separator from its tool-argument tokens;
  every later token is a tool argument, including `--db` and `--json`
  (`QueryCommand.swift:78-82`; `rust/src/cli/parse_jev_judge.rs:18 .. cli/parse_query.rs:27`).
- `botlink call` keeps the `--` itself and every later token in its tail,
  verbatim. Thus `botlink call <verb> -- --db=x` has tail tokens
  `["--", "--db=x"]`, not a declared `db` option
  (`BotLinkCommand.swift:93-95`; `rust/src/cli/parse_botlink.rs:86 .. cli/parse_botlink_call.rs:40`).
- `facts floor` takes at most one value; its tail does not turn a second
  value into an option. For example, `facts floor -- --db=x` is refused:
  Swift keeps both tokens and refuses at `run` (`FactsFloorCommand.swift:26-27`),
  Rust refuses at parse (`rust/src/cli/parse_models.rs:29 .. cli/parse_facts.rs:23`). Both exit 64.

**Stress rewrite.** In both ports `mootai bench`'s stress-child rewrite reads
flag-position tokens as the parser does, splitting at the first `=`.
`--stress` and `--stress=` become `--hold`; `--hold` and `--hold=` are kept.
`--gpu-first=<nonempty>` drops that token alone; `--gpu-first` and
`--gpu-first=` drop the token and the next token. Other value options
(`--model`, `--kind`, `--inputs`, `--repeat`, and Rust's `--threads` and
`--parent`) with an absent or empty attached value copy the next token
verbatim; a nonempty attached value copies nothing more. Tokens in value
position remain values. A flag-position `--` and everything after it remain
unchanged; Rust still inserts a Windows `--parent` before that delimiter
(or at the end if there is none)
(`Sources/MootAIProgram/MootAIBenchProcess.swift:69`;
`rust/src/bin/mootai/stress_arguments.rs:7-25` `stress_arguments`).

**Diagnostics.** Each port keeps its own error text and existing exit codes.
In particular, a `mootx01` usage error exits 64 (§ 5.2); this option-syntax
contract does not standardize diagnostic text between ports.

**Twin tests.** Paths below are under `apps/mootx01/`. The `mootx01` twins
are Swift `Tests/Mootx01CLITests/OptionSyntaxTests.swift` and Rust
`rust/src/cli/`'s unit tests:

| Swift test | Rust test |
|---|---|
| `theEqualsFormAndTheSeparateFormGiveTheSameValue` | `the_equals_form_and_the_separate_form_give_the_same_value` |
| `aDashLeadingSeparateValueIsRefusedAndTheEqualsFormTakesIt` | `a_dash_leading_separate_value_is_refused_and_the_equals_form_takes_it` |
| `anEmptyEqualsReadsAsTheBareOption` | `an_empty_equals_reads_as_the_bare_option` |
| `aSeparateEmptyTokenAndALoneDashAreValues` | `a_separate_empty_token_and_a_lone_dash_are_values` |
| `aFlagRefusesAnAttachedValue` | `a_flag_refuses_an_attached_value` |
| `everythingAfterTheTerminatorIsATailToken` | `everything_after_the_terminator_is_a_tail_token` |
| `theEqualsFormIsSplitBeforeAPositional` | `the_equals_form_is_split_before_a_positional` |
| `preferenceGetReadsAttachedDbBeforeKey` | `preference_get_reads_attached_db_before_key` |
| `preferenceGetReadsSeparateDbBeforeKey` | `preference_get_reads_separate_db_before_key` |
| `preferenceSetReadsDbBeforePositionals` | `preference_set_reads_db_before_positionals` |
| `preferenceTerminatorDoesNotSupplyAMissingPositional` | `preference_terminator_does_not_supply_a_missing_positional` |
| `preferenceTerminatorLeavesLaterTokensPositional` | `preference_terminator_leaves_later_tokens_positional` |
| `preferenceHelpIsRecognisedBetweenPositionals` | `preference_help_is_recognised_between_positionals` |
| `preferenceUnknownOptionsAreNotPositionals` | `preference_unknown_options_are_not_positionals` |
| `preferenceOptionValuesFollowR218BeforePositionals` | `preference_option_values_follow_r218_before_positionals` |

The `mootai` twins are Swift
`Tests/MootFactExtractorActivationTests/MootAIBenchProcessTests.swift` and
Rust `rust/src/bin/mootai/`'s unit tests:

| Swift test | Rust test |
|---|---|
| `theMootaiEqualsFormAndTheSeparateFormGiveTheSameValue` | `the_mootai_equals_form_and_the_separate_form_give_the_same_value` |
| `aDashLeadingSeparateMootaiValueIsRefused` | `a_dash_leading_separate_mootai_value_is_refused` |
| `anEmptyMootaiEqualsReadsAsTheBareOption` | `an_empty_mootai_equals_reads_as_the_bare_option` |
| `aMootaiFlagRefusesAnAttachedValue` | `a_mootai_flag_refuses_an_attached_value` |
| `theStressChildDistinguishesFlagPositionsFromValues` | `the_stress_child_distinguishes_flag_positions_from_values` |
| `theStressRewriteParsesAsTheHoldOfTheSameBench` | `the_stress_rewrite_parses_as_the_hold_of_the_same_bench` |

The shared fixture `apps/mootx01/Tests/Fixtures/query_tool_arguments.json`
also pins `query`'s `--db=<dir>` acceptance and refusal of a dash-leading
separate `--db` value (§ 7.2). K-273 is not a D-item; D-16 remains the
separate `mootai --threads` surface gap, not an option-syntax difference.

### § 5.23: Manager lane (moot-mgr's guarded loopback port)

The resident daemon serves moot-mgr on its own password-guarded loopback port,
the manager lane (R-358; MOOT_MGR_SPEC § 17.1). The code is under
`Sources/MootCommunityDaemon/ManagerLane/`; the wire, the port file and the
public types are in INTERFACE § 5.6 and § 7.

**Apart from 4242.** The lane is a listener of its own, apart from 4242's
public lane and its first-party lane. 4242 is unchanged: its
`GET /api/lattice` and `GET /api/admin/estates` stay open and read-only
(S-522 item 5), and the first-party lane keeps its wider access.

**What it serves** (`ManagerLaneScope`; MOOT_MGR_SPEC § 17.1):

- `tools/call` of every community endpoint except
  `moot_community_capture_choices` and `moot_community_capture`;
- `tools/call` of six stable-provider operations: `moot_memory_search`,
  `moot_lens_contradiction`, `moot_fact_search`, `moot_review_tunnel`,
  `moot_review_fact` and `moot_connection_proposals`;
- `ping` and the hosted-estates method `mootx01/host/hosted-estates`;
- `GET /api/lattice` and `GET /api/admin/estates`, as HTTP GET.

Any other call is refused before it is dispatched, `initialize`, `tools/list`,
a `tools/call` with no name and `mootx01/manager/open-setup-window` included.
No setup window opens over the lane itself (S-522 item 2). The two GET routes
and the hosted-estates method answer from the daemon's estate kit and host
roster, the first rostered host as the default estate and no registered
estates; with an empty roster the GET routes answer 404 and the method its
"Hosted estates unavailable" error. A hosted-estates call with no `id` is a notification and gets
no reply (the lane answers 202 with no body); a call with an `id`, `null` included, and
params present is -32602 (S-595). In a community-only daemon 4242's two GET
routes answer 404 (no tooling), so the lane's answers to them differ from
4242's.

**One session, held at the no-grant policy.** Admitted JSON-RPC calls go
through AriaMcpKit's manager session (`ARIA_MCPDispatcher.managerLane(_:)`,
ARIA_MCP_INTERFACE § 13.4, "Manager lane surfaces"; Rust
`AuthenticatedLane::manager_session(&ManagerLaneCapability)`). The daemon mints it
once, when the lane starts, and holds it for the daemon run. Swift mints it with the
capability its first-party authenticator issues
(`FirstPartyAuthServer.managerLaneCapability()`, once per authenticator and only
when the installation root reads). Rust mints it with the one `ManagerLaneCapability`
the serve's hand-off issues per serve (AriaMcpKit `run_mounted_with`'s `on_dispatcher`,
the closure `commands/serve.rs` passes it), with no installation-root check. It reads at the no-grant policy, `.elevated` with any
exportability, whatever `mootx01 unlock private|secret` grant is live (R-363;
S-515 item 2). Community endpoints and provider operations go through the same
handlers the first-party lane uses, so both apps behave the same.

**The transfer family** recalls at a fixed `.secret` ceiling, whatever the
session's policy (`CommunityContractDispatch.dispatch`), only to count and
partition. Its file follows VaultKit's tier rules (VAULTKIT_SPEC I-3, I-4)
under the `.exportable` scope (`eligible-all`), so it holds only normal- and
elevated-tier exportable records, inside the lane's no-grant policy. Its
counts may include rows above that policy, as R-363 allows. One gap remains
(S-526 item 5): VaultKit's export rebuilds each note's tags and kind from the
drawer's facts without checking each fact's own access, so until VaultKit's fix
lands under its own order, the file can carry the tag and kind text of a
restricted or secret fact filed on an exported drawer. Over the lane its
answers carry no record text: counts, job ids, plan and scope tokens, receipts
of the form `import-<job id>-<count>` or `export-<job id>-<count>`, and fixed
literals. Its execute calls write files as they do for the Community app
(MOOT_MGR_SPEC § 17.2).

**A transfer job across a daemon restart.** A job that was running when the
daemon stopped is answered after restart as `waiting` with reason
`job-interrupted`: its work ended with the daemon and the daemon never runs it
again. Executing the same plan token returns that same job, so only a new plan
starts the transfer again.
Completed, failed and cancelled jobs answer as stored.

**Password and setup window** (S-522 items 1 and 2; S-527). Every connect is
a SCRAM-SHA-256 exchange (RFC 5802, RFC 7677): moot-mgr proves the password
and never sends it, and the daemon proves itself with its server signature
before moot-mgr uses the session or sends any call. The wire, the exchange and
its refusals are INTERFACE § 5.6's.

The owner opens a setup window in the signed app, over 4242's authenticated
first-party lane, through the lane method `mootx01/manager/open-setup-window`.
That method is AriaMcpKit's (ARIA_MCP_INTERFACE § 13.4, "Manager setup window
method"); the daemon's gate is its opener. The app shows the window's one-time
code. On the first connect moot-mgr draws a random 16-byte salt, derives
StoredKey and ServerKey from the new password, and sends the salt and both
keys with the window's code; the daemon stores them as its verifier. A reset
is the same step: the owner opens a new window while a verifier is stored, and
the next set that presents its code replaces the stored verifier. The old password keeps
working until a set succeeds. A set revokes every session token.

The setup window is the only way the lane itself sets or resets the verifier.
A process running as the same user can write the verifier file directly. That
same-user writer is the accepted residual attacker (S-522 item 3; S-525
item 2): mode 0600 stops other users, and R-332 rules out a Keychain MAC over
the file.

- **Window.** It lasts 300 seconds (`ManagerLaneSetupPolicy.windowSeconds`).
  Opening a window replaces any open one. A successful set closes it, so each
  window admits one set; the window is closed before the verifier is written,
  so two concurrent sets cannot both use it. The 5th wrong code presented to a
  window closes it (`maxWrongCodes`).
- **Code.** 10 characters (`codeLength`) from the 32-character Crockford base32
  alphabet `0123456789ABCDEFGHJKMNPQRSTVWXYZ` (no I, L, O or U), one random
  byte each as `byte % 32`, without bias because 32 divides 256: 50 bits. It is
  compared in constant time.
- **Setup verifier.** The daemon accepts a set only at the lane's iteration
  count, 600,000, with a 16-byte salt and two 32-byte keys. Any other form is
  refused (`verifierMalformed`), is not counted, and leaves the window open.
- **Password.** At least 12 characters. That rule is moot-mgr's: it refuses a
  shorter password before it derives the keys, because the daemon never sees
  the password.
- **Never logged or written.** The setup code is held in memory only and never
  echoed in a reply. Nothing logs a code, token, proof, key or nonce. Only the
  verifier is written.

**Verifier** (`ManagerLaneKDF`, `ManagerLaneSCRAM`,
`FileManagerLaneVerifierStore`).

- SCRAM-SHA-256 (`scram-sha-256`). SaltedPassword is PBKDF2-HMAC-SHA256 over
  the password's Unicode NFC form in UTF-8, 600,000 iterations
  (`productionIterations`, the OWASP 2023 figure), a 16-byte salt
  (`saltByteCount`) and 32 bytes (`keyByteCount`). The verifier records the
  algorithm, the iterations, the salt, StoredKey and ServerKey, each key 32
  bytes. A proof is checked by recovering ClientKey from it and comparing
  ClientKey's SHA-256 with StoredKey in constant time.
- The verifier is the JSON file `manager-lane-verifier.json` in the daemon's <!-- external -->
  state directory, `<configuration directory>/community-daemon`. It is written
  atomically: a uniquely named temporary file in the same directory, created
  with mode 0600, written, fsynced and renamed over the file.
- It is read with a 4 KiB cap (`FileManagerLaneVerifierStore.maximumFileBytes`).
  A file over the cap, or one that does not decode, answers 503 `unavailable`
  until the owner resets through the setup window; a set never reads the file.
- It lives in the daemon's own state, not in the Keychain: R-332 allows no new
  Keychain seams (S-522 item 3). It holds no password and no SaltedPassword, so
  reading it alone does not give the lane. It is still sensitive: ServerKey
  lets its reader sign as the daemon, and StoredKey with one observed exchange
  gives ClientKey.

**Session tokens.** A completed exchange returns a session token, which
moot-mgr presents on every later call. The daemon keeps only each token's
SHA-256, in memory. A token expires 30 minutes after its last use and 12 hours
after it was issued (`tokenIdleSeconds`, `tokenLifetimeSeconds`); the daemon
keeps at most 8 live tokens (`maximumLiveTokens`) and drops the oldest. A set
or a daemon restart revokes every token. A token check is never throttled and
never counted.

**What SCRAM leaves open** (S-527 item 3; for the pre-ship security review,
R-358).

- A listener that is not the daemon gets at most one client proof. It can
  attack that proof offline at 600,000 PBKDF2 rounds a guess, and it never
  gets the password.
- A listener that relays to the real daemon passes the proof and sees that
  session's token and traffic, but not the password. Loopback has no channel
  to bind the exchange to.
- A squatter that catches a setup call learns the code and the verifier. It
  can impersonate the daemon to moot-mgr, attack the password offline at the
  same cost, or set its own password while the window is open on the real
  daemon. In that last case moot-mgr's next proof against the real daemon
  fails, and the owner resets from the signed app.

**Failed-attempt throttle** (`ManagerLaneThrottle`). One throttle covers setup
codes and client proofs, on `setup`, `auth/start` and `auth/finish`.

- Counted as a failure: a wrong client proof, a set with no open window, and a
  wrong setup code.
- Not counted: everything else, including a malformed exchange or setup body,
  a setup verifier out of form, an unknown or lapsed exchange, no stored
  verifier, a missing or invalid token, an `unavailable` refusal (randomness or
  the verifier store failing), and any attempt refused during a lockout.
- The first 4 consecutive failures lock nothing. The 5th starts a 30-second
  lockout. Each further failure, possible only once a lockout has ended, starts
  one twice as long as the last, capped at 900 seconds: 30, 60, 120, 240, 480,
  900, 900, and so on.
- A success (a set, or a valid client proof) resets the count and the lockout
  length.
- A refused attempt during a lockout carries the seconds left, rounded up, at
  least 1 and at most 900 (HTTP `Retry-After`).
- Any local process that reaches the port can keep moot-mgr refused (429) for
  as long as it keeps sending wrong attempts. The signed Community app is not
  affected, because it reaches the daemon over 4242's first-party lane, which
  this throttle does not guard (S-526 item 1).
- On Windows and Linux there is no signed app: moot-mgr is the only client of
  the Community endpoints, so they are unreachable while a lockout lasts. The
  daemon's own port, the `mootx01` command line and MCP clients are unaffected
  (S-549 item 4).

**Listener** (`ManagerLaneListener`).

- It binds 127.0.0.1 on a port the OS assigns, not a fixed port (S-522 item 4),
  and publishes the port in `<configuration directory>/manager-lane.port`,
  where the Rust port's `daemon.port` lives (the Swift resident writes no
  `daemon.port`), written atomically with mode 0600 after the bind.
  moot-mgr reads it. A clean stop, or a listener failure, removes it.
- The daemon starts the lane once the host roster is known, before 4242's
  server serves, and stops it after that serve returns.
- At most 16 connections are served at once (`maximumConnections`). The next
  one accepted is answered 503 `busy` with `Retry-After: 1` and closed before
  any byte of it is read.
- A request must arrive whole, headers and body, within 15 seconds of the
  accept (`requestDeadlineSeconds`), and no read waits more than 10 seconds
  (`receiveTimeoutSeconds`). Headers cut off by either limit close the
  connection unanswered; a request that cannot be parsed is closed unanswered
  too: a CR or LF outside a CR LF pair, a header line that starts with SP or
  HTAB (obs-fold), a header name that is empty or holds a character outside
  the RFC 9110 token set (SP or HTAB right before the colon among them), a
  `Content-Length` that, after SP
  and HTAB are trimmed, is not 1*DIGIT (ASCII 0-9, no sign) within i64
  (empty, signed, an inner space, non-ASCII digits or padding such as U+00A0
  or U+3000, overflow), or a `Content-Length` repeated with a different value
  (compared numerically: `005` and `5` agree). The body is read only for a
  declared length above 0. Header names are matched
  ASCII-case-insensitively and not trimmed. Swift reads through
  `LoopbackHTTP` (`ManagerLaneListener+Serve.swift:64`), which refuses the
  same heads as Rust (`HTTPRequest.read` returns nil; Rust:
  `read_lane_request.rs` and `content_length.rs`). A body over 1 MiB (`maxBodyBytes`), or shorter than its
  `Content-Length`, is answered 413; a body cut off by the 15-second deadline
  is answered 413 to a socket already shut.
- Any request with an `Origin` header is refused: a browser always sends one
  and moot-mgr never does.
- After that, a request whose `Host` header is present and not loopback
  (`127.0.0.1`, `localhost` or `[::1]`, each with an optional port) is refused
  421, so a DNS-rebound name that resolves to 127.0.0.1 cannot reach the lane.
  The grammar is ServingLib's `isLoopbackHost` (SERVINGLIB_SPEC § 4 item 3).
- An accept error other than "no connection waiting" (descriptor exhaustion,
  for one) makes the loop wait 100 ms and accept again. An error on the
  listening socket itself ends the loop and removes the port file, so moot-mgr
  never reads a port nothing answers on. The daemon starts the lane once, so
  the lane then stays down until the daemon restarts, and one stderr line says
  so; 4242 keeps serving.
- If the capability is refused or the listener cannot start, the daemon
  writes one stderr line, `manager lane unavailable: <error>`, and keeps
  serving 4242 without the lane. The error is the refused capability's
  authentication error name (for example `rootUnavailable` or
  `alreadyIssued`) or, for the listener, the system call and its errno; it
  carries no root bytes, password or code.

**Rust port** (S-547, S-549, S-558; R-364). The Rust daemon runs the same lane,
with the scope, session, throttle, window, code, verifier and token rules above;
the wire, the files and their protection are in INTERFACE § 5.6, "Rust port". It
differs in these ways:

- **Opener.** The Rust daemon has no first-party lane and no signed app. Off the
  Mac the owner opens the window with `mootx01 manager-lane setup` (INTERFACE
  § 2.3). The command asks the daemon over its setup-control port, a second
  loopback listener the daemon starts only off the Mac, and the daemon opens a
  window only for a caller that proves it runs as the daemon's own OS user
  (S-547). The command writes the code to its controlling terminal, never to
  standard output; with no controlling terminal it refuses and no window opens
  (S-549 item 5). Reset is the same command.
- **Start and stop.** The resident HTTP serve of an on-disk estate starts the
  lane over the runtime's dispatcher, and off the Mac the setup-control port
  beside it. Both stop on the dispatcher's stop signal and when the serve
  returns. The Rust dispatcher always holds its default host, so the
  empty-roster answers above do not arise in Rust.
- **Start failure.** A lane that cannot start prints
  `manager lane unavailable: ManagerLaneFileError(call: "<call>", code: <errno>)`,
  Swift's bytes, and a setup-control port that cannot start prints its own line
  of the same form. The daemon keeps serving without them.
- **File protection** (S-558, S-559). On Linux the setup challenge, the verifier
  and the temporary file of each atomic write are created with mode 0600. On
  Windows each is created with an access list that names only the user the
  daemon runs as, given at creation with inheritance off. Where that list cannot
  be set (the call fails, or the volume keeps no access lists), nothing is
  written and the step refuses: no window opens and no verifier is stored. The
  list has two limits: SYSTEM and members of Administrators still reach the
  files through their privileges, as root does on Unix; and it protects the
  files, not the folder, so a folder that other accounts can write is outside
  it.

### § 5.24: Client permission tiers

When the installer writes the ARIA tool permissions into a Claude Code
settings file, each tool gets one entry under the direct prefix
(`mcp__mootx01__`) and one under the plugin prefix
(`mcp__plugin_mootx01_memory__`). The tiered default places each entry in a
tier, the same in both ports:

| Tier | Tools |
|---|---|
| `deny` | the destructive tools of AriaMcpKit's mutation inventory |
| `ask` | every other mutation tool, and any tool not yet classified |
| `allow` | the read tools, the additive writes, and five memory mutations: `moot_confirm_memory`, `moot_move_memory`, `moot_retire_fact`, `moot_update_memory` and `moot_withdraw_memory` |

The five memory mutations are `allow` because Claude Code checks an `ask` rule
ahead of any `allow` rule. A user's "don't ask again" for a tool held in `ask`
never takes effect, so the user would be asked on every call. A tier decides
only whether the client prompts before the call. Each operation's own checks
(ARIA_MCP_SPEC), such as the user-only accept and the lifecycle gate, still
apply.

`mootx01 upgrade` moves an entry already in `ask` onto its tool's current tier,
so an install that holds the five in `ask` has them in `allow` after the
upgrade. It never moves an entry in `allow` or `deny`, so a user's `deny`
stays. `mootx01 install` applies the same rule to an existing settings file
before it adds the entries still missing; with `--grant-permissions` (every
tool in `allow`) or `--no-permissions` (nothing written) it does not. The
entry shapes and the merge rules are in INSTALLER_INTERFACE
(`PermissionsWriter`).

### § 5.25: The stdio proxy

`mootx01 proxy` is the stdio-to-HTTP bridge of ARIA_MCP_SPEC § 6.4. It calls
ServingLib's bridge core (SERVINGLIB_SPEC § 4 item 5) and holds only the
command, its flags, its stderr lines and the adapters that join the core to the
process. Swift (`runProxy.swift:7-36`) checks that `--http` is a loopback HTTP
URL, waits for the daemon with ServingLib's `proxyWaitForDaemon`, then runs
`ProxyBridge` with `ServingProfile.mootx01`, at most 16 frames in flight. Its
adapters are a URLSession transport, a stdin source, a stdout sink, a stderr
sink and a task sleeper. The forwards use an ephemeral session with request
and resource timeouts of 3600 s (`ProxyCommand.forwardConfiguration`); the
wait probe uses its own ephemeral session with a 60 s request timeout, set
explicitly (`ProxyCommand.probeConfiguration`, `ProxyCommand.swift:14-28`).
Rust (`rust/src/commands/proxy/run.rs`) resolves the port and waits for the
daemon with serving-lib's `proxy_wait_for_daemon` and the mootx01 serving
profile, as Swift does: it POSTs `{}` every 500 ms for up to 240 tries, and a
probe reads for at most 60 s (`PROBE_READ_TIMEOUT`). On the tenth failed try
it writes `mootx01 proxy: daemon not
up yet at <endpoint> — waiting (large estates take ~30 s to start)`. If the
daemon never answers it writes `mootx01 proxy: daemon not responding at
<endpoint> after 2 min — is mootx01 running? (start with: mootx01 serve --http
4242)` and exits 1. `<endpoint>` is the URL as given, or
`http://127.0.0.1:<port>` when the port is resolved. It then calls
serving-lib's `run_bridge` with the mootx01 serving profile, a stdin frame
source, a daemon frame port and a stdout frame sink. A forward connects within
2 s and reads for up to 3600 s (`FORWARD_READ_TIMEOUT`,
`rust/src/core/daemon_client/post_frame.rs`). In both
ports every stderr line starts `mootx01 proxy: ` exactly once: each line's
producer writes the prefix, and the logger writes lines exactly as given.

The core's outputs, the same in both ports:

- One reply per request id, and `-32603` on each failure path ARIA_MCP_SPEC
  § 6.4 lists: an empty body is `proxy: empty response (HTTP <status>)`, and a
  non-2xx answer with a body is `proxy: HTTP <status>`, whatever the body. A
  notification gets no reply.
- A 202 is silent only for a notification. A 202 to a frame with an id is read
  as any other 2xx: an empty body is answered `-32603`
  `proxy: empty response (HTTP 202)`, and a body is relayed.
- A frame that the UTF-8 gate or the nesting scan refuses is still forwarded,
  and an error synthesized for it carries a null id. A frame that is not valid
  UTF-8 or not JSON is forwarded in both ports: the daemon answers it `-32700`
  with a null id, and the bridge relays that answer. The bridge's own `-32603`
  is only for its failure paths.
- A synthesized error echoes the request's id: a string as it was, with control
  characters escaped; an integer as its digits; an integer literal outside the
  signed 64-bit range as written; any other number as a C `%.17g` double, so
  `1.0` echoes as `1` and `1e20` as `1e+20`.
- A frame is everything up to its newline, less the carriage returns that end it,
  and a frame left empty is not forwarded (ARIA_MCP_INTERFACE § 2.4). A final
  stdin line with no newline is a frame by the same rules and is forwarded
  (ADR 0104). A frame of only spaces or tabs is not empty and is forwarded in
  both ports, a final one included.
- A frame over 4 MiB is dropped whole, through its newline, and logged, with no
  reply; a whitespace-only line over 4 MiB is logged the same way
  (SERVINGLIB_SPEC § 4 item 5).
- When stdin ends, the bridge waits for every call in flight to answer before
  the process exits, so each request still gets its one reply (ARIA_MCP_SPEC
  § 6.4). Rust does the same when a stdin read fails, then logs
  `stdin read error: <error>` and exits 1.

The manager lane's replies go through ServingLib's `JSONRPCResponse.encoded()`,
key order `jsonrpc`, `id`, `result` or `error`. Both ports write a manager-lane
reply as its encoded bytes, with a double in it written as C `%.17g`
(SERVINGLIB_SPEC § 4 item 1).

**Mcp-Session-Id.** Neither port sends an `Mcp-Session-Id` header: the bridge
is stateless per frame. A change that makes the proxy send one must add
recovery of the session across a daemon restart in the same change
(ARIA_MCP_SPEC § 6.4).

### § 5.26: Answer lines on stdin

Every prompt that reads a typed answer from stdin reads the line the same way in
both ports (ADR 0122):

- The line is read as UTF-8, and each byte that is not UTF-8 is read as U+FFFD.
  A line holding such a byte is read, not refused, and the prompt's own rule
  decides what it means.
- A read that fails is the end of input, even when it fails part way through a
  line: the bytes read before the failure are dropped, not taken as an answer.
  A last line cut short by the end of input, with no newline, is read as the
  line (ADR 0129).

Each prompt's own rule says what an answer, an empty line and the end of input
mean. The rule covers the agent picker's numbered prompt (INSTALLER_INTERFACE
§ AgentPicker), install's depth and existing-estate prompts, uninstall's data
prompts, the `db delete` and `upgrade` confirmations, and the prompts of
`enable`, `disable` and `codex-memory import-chronicle`. It does not cover a
password, which is read from the controlling terminal (§ 5.15), the stdio
proxy's frames (§ 5.25), or the Jev key.

Two answer rules hold in both ports wherever a prompt uses them (ADR 0123):

- A `[y/N]` prompt takes `y` or `yes`, in any case, with the whitespace around
  it trimmed, as yes. Anything else, an empty line and the end of input are no.
  A typed confirmation (`Type 'yes' to confirm`) is not a `[y/N]` prompt and
  keeps its own rule.
- The harness-memory ingest sweep asks once per project and offers
  `[y/N/all]`. `all`, in any case, ingests that project and every one after it
  without asking again.

## § 6: Error model (conceptual)

The CLI reports through exit codes (§ 5.2) with diagnostics on stderr;
`botlink` and the daemon shell reserve stdout for one JSON value. The provider
throws `DaemonProviderError` with a closed reason enum per gate (ineligible,
root unresolvable, hygiene, Keychain fatal, generation fault, publish
precondition, lease, grant, migration); logs carry only those classifications,
never a path, key, account or lease value. Federation and sync throw
`DaemonFederationError` and `DaemonSyncError`.

In `drain` and `dream`, a step that receives a closed estate (GeniusLocusKit B-2
`estateNotOpen`) as a typed error (GeniusLocusKit's, or AriaMcpKit's `DreamRunError`,
`ReindexSweepError` or `FactExtractionCycleError` carrying the same not-open case) reports it as
`mootx01 <command>: ✗ <step> failed: <cause> — run `mootx01 <command>` to retry`, not as a
generic warning; `drain` then skips its remaining estate steps and prints its closing line,
and `dream` exits 1 with no later step run in both ports. MOOTX01_CLI_INTERFACE.md gives each
step's line.

## § 7: Conformance requirements

### § 7.1: Validation

| Command | What it proves |
|---|---|
| `make test-one DIR=apps/mootx01` | the Swift package: CLI parsing, installer core, provider, community daemon, contract host, fact activation, federation, product dock |
| `make test-one DIR=apps/mootx01/rust` | the Rust crate: parser unit tests, version output, upgrade, platform log, fact source lifecycle |
| `make kgf-acceptance BUNDLE=<dir> MANIFEST=<models.json> [OUT=<dir>]` | the fact acceptance harness in both ports and the cross-port comparison |

`make test`, `make test-swift` and `make test-rust` run the unit lane, which
does not cover `apps/`; use the commands above or the product lanes
(`make test-product`, `test-product-swift`, `test-product-rust`).

### § 7.2: Cross-port parity fixtures

| Fixture | Pins | Swift reader | Rust reader |
|---|---|---|---|
| `apps/mootx01/Tests/Fixtures/query_tool_arguments.json` | `query` argv → verb, `--db`, `--json`, tool arguments, or refusal | `Tests/Mootx01CLITests/QueryArgumentsTests.swift` | `rust/src/commands/query/tests.rs:80-92` |
| `apps/mootx01/Tests/Fixtures/estate_open_steps.json` | the estate-open funnel's steps, in order (`windows_base_adoption`, `catalog_open`) | `Tests/MootInstallerCoreTests/EstateOpenTests.swift` | `rust/src/core/estate_open.rs` |
| `apps/mootx01/testdata/review-vectors/*.json` (9 vectors, including `non-ascii-grapheme-cluster-cut.json`) | review session ids and canonical JSON | `Tests/MootCommunityDaemonTests/CommunityReviewTests.swift` | `rust/src/review/` |
| `apps/mootx01/testdata/obsidian-vectors/*.json` (4 vectors) | Obsidian sync-status transitions and canonical JSON | `Tests/MootCommunityDaemonTests/CommunityObsidianTests.swift` | `rust/src/obsidian/` |
| `apps/mootx01/rust/src/core/gate_liveness_exit/provider_module_digest.txt` (1 value) | the gate-liveness last-exit `moduleDigest` (`ProviderSelfReport.moduleDigest()`) | `Tests/MootDaemonProviderTests/ProviderModuleDigestVectorTests.swift` | `rust/src/core/gate_liveness_exit/end.rs` |

A change to either port's behaviour on a fixture changes the fixture in the
same change, and both ports must pass it.

## § 8: Out of scope

The ARIA tools and their dispatch; the install, uninstall, upgrade and
model-package step lists; client configuration formats; the model worker
protocol; the Apple app's own takeover and federation session UI. Each is
specified in the document named in § 2.

`mootx01 serve` over stdio loads no matrix tier; only the resident (HTTP) host
rebuilds it (ARIA_MCP_SPEC § 11.7). Both ports.

## § 9: Open questions

- Whether the provider's handover, migration-grant and estate-migrator surface
  (§ 10.2) is to be wired into the daemon or retired.
- `status` lists the recorded mounts only. A mount named by `serve --mount` but not
  recorded with `db mount`, and the duty state of each mount, are not shown. The
  active estate always counts as mounted (§ 5.17).

## § 10: Known defects

### § 10.1: Contradictions and parity gaps

- **D-1 Rust help is not the Swift help.** The Rust root usage omits `drain`,
  `reindex`, `dream` and `codex-memory` (`rust/src/cli/help_for.rs:31 .. cli/root_usage.rs:25`), and
  `help codex-hook` is an unknown subcommand (`cli/parse_disable.rs:41 .. cli/help_for.rs:28`), while
  `cli.rs:3-5` and `rust/Cargo.toml:4-5` claim a help surface identical to the
  Swift binary's.
- **D-2 `install` flags differ.** Swift `--no-manager`
  (`InstallCommand.swift:43`) is Rust `--no-mgr` (`cli/parse_install.rs:70`); Swift
  `--no-place` (`InstallCommand.swift:40`) and `--subject-rider-off` (`InstallCommand.swift:58`)
  have no Rust twin.
- **D-3 `uninstall --location`** exists only in Rust (`cli/parse_uninstall.rs:9-19`).
- **D-4 `proxy` flag and default differ.** Swift `--http`, default
  `http://127.0.0.1:4242` (`ProxyCommand.swift:11-12`); Rust `--daemon-url`,
  default the `daemon.port` file (`cli/parse_botlink_rpc.rs:22 .. cli/parse_proxy.rs:7`,
  `rust/src/commands/proxy/daemon_port.rs` (`daemon_port`), called from `run.rs`).
- **D-5 `upgrade --version` and `MOOTX01_VERSION`** exist only in Swift
  (`UpgradeCommand.swift:218-221`, `:432`).
- **D-6 `enable` / `disable`.** The `codex-memory` feature, `--mode` and
  `--automatic-recall` exist only in Swift (`EnableCommand.swift:47-52`, `:62`,
  `:323`); Rust handles `harness-memory` and `memory-tool` only
  (`rust/src/commands/enable/run_enable.rs:4-25`, `enable/run_disable.rs:4-29`). `enable` and `disable` take `-y` and
  `--yes` in both ports (ADR 0125). Swift `codex-memory import-chronicle` takes `--yes` only
  (`CodexChronicleImportCommand.swift:17`); Rust also takes `-y` (`cli/parse.rs:94`).
- **D-7 Bad port values.** An invalid `--http` value makes Swift log and fall
  back to stdio (`ServeCommand.swift:964-967`) and Rust exit 64
  (`cli/parse_serve.rs:17-28`). An invalid `MOOTX01_HTTP_PORT` makes Swift fall back to
  stdio (`ServeCommand.swift:970-974`) and Rust exit 1 (`serve.rs:408-416`). With
  `--mount` it does not fall back: Swift runs the mount checks and the postures
  first (printing the R-32 notice for a plaintext mount), then prints the same
  line Rust prints and exits 1 (`ServeCommand.swift:185-189`,
  `invalidEnvironmentPortRefusal` at `ServeCommand+TransportRequests.swift:55`; `serve.rs:411-416`).
  With `--mount`, an invalid `--http` value is a usage error at the parser, exit 64,
  and never falls back to stdio (`ServeCommand.swift:82-85`; § 5.17).
  Both ports accept port 0 for `--http` and for `MOOTX01_HTTP_PORT`.
- **D-8 Busy explicit port.** Rust refuses a busy `--http <port>` before
  binding (`serve.rs:378-384`); Swift does not probe and leaves it to the bind.
- **D-9 Second-resident check deviates from I-1 / § 5.3.** The contract is
  one writer per estate, decided from the estate's marker (Swift,
  `ServeCommand.swift:408-423`). Rust refuses when the install-wide
  `daemon.port` names another answering daemon (`serve.rs:511-521`), which
  also refuses a resident for a different estate, and does not consult the
  estate marker for this decision.
- **D-10 `MOOTX01_RESIDENCY`: both ports pass the hint.**
  Both ports read the variable, parse it once and configure the process-wide
  `ResidentMemoryLedger` once at serve start, before any estate opens: Swift
  `ServeCommand.swift` `run` (`:309-315`) through `ServeResidency.parse` and
  `apply(to: .shared, ...)`, Rust `serve.rs` `run` (`:215-219`) through
  `ServeResidency::parse` and `apply(ResidentMemoryLedger::shared(), ...)`. The
  hint reaches every SQLite estate in both ports, registered, transient and
  mounted. Swift passes it to its `EstateConfiguration`. Rust passes it through
  `EstateOpening.residency_hint` (`serve/sqlite_estate_opening.rs`, called from
  `runtime_estate_for_record`, `serve.rs:684`), which AriaMcpKit carries into the
  estate configuration's residency hint. A PostgreSQL estate ignores the hint.
  Each port prints `mootx01 serve: estate '<name>' on PostgreSQL` for a PostgreSQL
  estate and, when the hint is `disk`, then
  `mootx01 serve: estate '<name>' on PostgreSQL ignores the disk residency hint`
  (Rust `serve.rs:686-690`). An `--in-memory` serve is RAM-held in both ports.
  Status: built for SQLite in both ports and for PostgreSQL in Rust; Swift serve
  has no PostgreSQL open yet, so it prints neither line (D-24).
- **D-11 Descriptor version fallback.** The resident's descriptor carries
  `"1.1.0"` when the executable has no bundle version
  (`CommunityResidentMain+runProduction.swift:86`), and the contract host hard-codes
  `"1.1.0"` (`runContractHost` in `Sources/mootx01-daemon-contract-host/runContractHost.swift`:
  the descriptor's `binaryVersion` and the server info `version`),
  while the product is 1.1.5.
- **D-12 Session revocation is a no-op.** `ProductionSessions.revokeAllSessions`
  does nothing (`ProductionSessions.swift:9-10`), so the revocation step
  of `rotateCredential` (§ 5.6) has no production effect.
- **D-13 Handover steps are empty.** `CommunityEstateHost.stopWrites`,
  `drain` and `checkpoint` do nothing (`CommunityEstateHost+Handover.swift:13-30`).

- **D-16 `mootai --threads`.** Rust `mootai` takes `--threads <n>` /
  `--threads=<n>` for both `serve` and `bench` (`rust/src/bin/mootai/parse.rs:14`,
  `bin/mootai/parse_bench_on.rs`; ONNX Runtime intra-op threads, default 75% of the cores at `bin/mootai/default_threads.rs:3-7`).
  The Swift command declares no such option
  (`Sources/MootAIProgram/MootAICommand.swift:19-51`, `MootAICommand+Hosting.swift:13`, `MootAICommand+NuExtract.swift:14`, `MootAICommand+Serve.swift:13`, `MootAICommand+Bench.swift:16`), so a command
  line using this Rust-only option fails in Swift. This is a surface gap, not
  an option-syntax difference; declared long options follow § 5.22 in both ports.
- **D-17 Rust installer does not register the Claude Code plugin marketplace.**
  Swift writes `.claude-plugin/marketplace.json` beside the plugin and merges a
  directory-source marketplace registration and enablement into the Claude
  settings file (`registerClaudeCodeMarketplace`,
  `Sources/MootInstallerCore/DepthInstaller+RegisterClaudeCodeMarketplace.swift:23`, called at
  `DepthInstaller+InstallPlugin.swift:77-80`). Rust has marketplace handling only for Codex
  (`rust/src/core/depth/apply_codex_plugin.rs:82-98`); its `claude-code` branch only refreshes
  the stranded plugin cache (`rust/src/core/depth/apply.rs:128-132`), so a Rust
  install leaves the plugin files in place but unregistered in Claude Code.
- **D-18 Swift gaps around the pre-encryption aside.** The refusal is wired in both ports
  (§ 5.20 Current state), with two Swift gaps.

  Swift `db create` refuses an orphaned estate, by name or by the path that names its
  directory, without the recovery text. It refuses with
  "already registered" (`DbCreateCommand+performCreate.swift:45`) or "'<dir>' already exists"
  (`DbCreateCommand+performCreate.swift:63`) before it creates the directory (`DbCreateCommand+performCreate.swift:71`) and before
  the provider calls `provideKeyWithOrigin` (`DbCommand.swift:81`, provider at `:80-82`), so
  the guard it reaches there only ever sees the new, empty directory; with `--no-encrypt` it
  is not reached. Rust runs the guard after registered lookup (`db/create.rs:20`) and before
  the duplicate refusal and directory check (`:33`, `:35`, `:45`), and prints the recovery text. Neither port writes over the aside; the Swift user is not told
  that the aside holds the estate.

  The Swift install replace does not trash the aside: Rust's
  `install --replace-db` trashes `<estate>.pre-encryption` and its sidecars with the
  estate (§ 5.20), and Swift's does not. `InstallCommand.handleExistingDatabase`
  (`apps/mootx01/Sources/mootx01/Commands/InstallCommand+ExistingDatabase.swift:33`) builds its list from
  `record.ownedFileURLs` and the legacy marker (`InstallCommand+ExistingDatabase.swift:55`) and passes it to
  `DataRetention.applyReplace` (`apps/mootx01/Sources/MootInstallerCore/DataRetention+Removal.swift:81`).
  Neither holds the aside, so a Swift `--replace-db` leaves `<estate>.pre-encryption`
  beside a trashed canonical file, and the next Swift open refuses the estate the user
  has just replaced. `apps/mootx01/Sources` has no pre-encryption handling.
- **D-19 Mount differences that remain between the ports.** Both ports skip and report failed mounts as in § 5.17. The no-write requirement has the open deviation D-22. These differences remain:
  1. *Where the runtime's skips print.* Rust's runtime skips (AriaMcpKit `run_mounted`, through
     `run_mounted_with`, `packages/kits/AriaMcpKit/rust/src/runtime/run_mounted_with.rs:221-251`) print their stderr line from the kit and
     hand the same report to the reporter installed by `install_mount_skip_reporter` (`runtime/install_mount_skip_reporter.rs:21`),
     which writes the platform-log copy and keeps the skipped mount's marker for the gate liveness exit (`report_runtime_skipped_mount`, `serve/report_runtime_skipped_mount.rs:12`). Swift's
     admission skips print from `AriaResident` (`AriaResident+RunResidentDaemon.swift:37-45`) and reach its reporter
     the same way; Swift's directory and file repeats and mount-open failures print through
     `ServeMounts.openAll` (`ServeMounts+OpenAll.swift:59-75`).
     The CLI's own checks print and report through one builder in each port (§ 5.17).
  2. *Duplicate text.* The canonical duplicate text is the same in both ports (§ 5.17), but Rust's skip
     line names `--mount dup` as `'#1 dup'` with hint ``remove `--mount #1 dup` from the command``; Swift names it `'dup'` with hint ``remove `--mount dup` from the command``. Rust also carries AriaMcpKit's open-error prefix before it (`aria-mcp: cannot open SQLite estate at
     "<path>": `, `estate_registry/open_sqlite_estate.rs:99`), and Swift's does not. Both ports skip a repeated directory or
     file before its open with the same texts (Rust `runtime/run_mounted_with.rs:234-242`, Swift `ServeMounts.HeldEstates`,
     `ServeMounts+HeldEstates.swift:18`). Both ports pin the canonical text: Swift
     `runtimeDuplicateReasonsUseCanonicalText`, Rust AriaMcpKit `serve_mount_skip_tests/repeated_default.rs:14`; no
     test in the Rust CLI pins it.
  3. *Format-refusal text.* Each port prints its own text for a stale mount: Swift `EstateFormatRefusal`
     (`ServeCommand+EstateFormatRefusal.swift:21-48`), Rust `admit_estate_stamp` (`admit_existing_sqlite_estate/admit_estate_stamp.rs:4`, through
     GeniusLocusKit's `admit_stamp`; called from `admit_existing_sqlite_estate_fn.rs:43` and
     `estate_registry/classify_postgres_estate.rs:24`; the text is the `MigrationChainError` it returns, after the open-error prefix
     `aria-mcp: cannot open SQLite estate at "<path>": ` (`admit_existing_sqlite_estate_fn.rs:20`). Status: built
     in AriaMcpKit's stamp-ladder change, not yet on develop).
  4. *A failed Rust mount's files.* Rust's `open_mount` leaves the files its open created when admission
     or the manifest refresh fails (`estate_registry/estate_registry_mount.rs:67`, `:86-89`). Swift attempts cleanup with
     the identity and removal limits of § 5.17 (A-07). Rust removal belongs to AriaMcpKit and is not yet added.
  5. *Markers after a Rust exit.* Rust writes `daemon.port` and the default estate's `estate.pid` before
     `run_mounted` (`serve.rs:523`, `:532-535`) and removes them only after it returns (`serve.rs:654-659`).
     `run_mounted` exits the process with status 1 on a frozen HTTP refusal, on a refused mount posture
     (`validate_mounts`, which the CLI's refusals 1 and 2 already prevent), and when the default estate's
     configuration fails (`ServerConfig::for_estate`; `runtime/run_mounted_with.rs:118-132`, `:156-167`). After those exits
     both files can remain. Report only: the exit status is 1 in both ports.
  6. *Orphan guard.* Both ports skip an orphaned mount. Rust prints the guard text without a recovery hint (`serve.rs:360-364`); Swift wraps it as a posture error and supplies its origin-based hint (`ServeMounts+Prepare.swift:26-39`).
  7. *Host start text.* The text of a host that fails to start differs between the ports (§ 5.17).
- **D-20 Catalog-open writes under a frozen open (open; owner GeniusLocusKit).** The catalog open before
  every serve (`EstateCatalog.open`, `ServeCommand.swift:133`) creates a missing catalog and, under
  `GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG`, runs legacy flat-layout adoption (`FlatLayoutMigration.run`),
  which can create directories, relocate keys and move a legacy flat estate's database, manifest and
  `estate.pid`. § 4 I-2 says a frozen serve writes nothing, so this is a named deviation. Owner
  GeniusLocusKit, `glk-flat-layout-off-open`, under R-287 F3.
- **D-21 The Swift frozen stdio serve creates `queue.sqlite` (open; owner mootx01).** A frozen stdio serve
  of a current on-disk estate mounts the persisted dreaming queue (`kit.mountDreamingQueue`,
  `ServeCommand.swift:702`), which creates `queue.sqlite` beside the estate. § 4 I-2 says a frozen serve
  writes nothing, so this is a named deviation. Owner mootx01, request `mootx01-frozen-no-queue-file`.
- **D-22 A duplicate estate's open can write before it is refused (G2; open; owner AriaMcpKit, with GeniusLocusKit and LocusKit).** A mount whose estate UUID is already held, in other files (a byte copy; a repeat of a served directory or database file is skipped before its open, § 5.17), is refused at admission (Swift `duplicateEstate`,
  reached in `openAndWire` at `ServeCommand.swift:829-830`), but the kit's open of the mount's database
  can run first and write it. In Rust the geometry normalization and the store
  open run before the admission refusal (`estate_registry/open_sqlite_estate.rs:73-83`, admission `:97-99`; the comment at `:68-72` says
  so). The S-216 R1 requirement is that the refused duplicate writes nothing; a read-only estate-id check before the open is needed. The chain is open:
  pk-open-classify-race, then Locus attach-only, then GLK duplicate-before-open, then admission. Skipping
  the duplicate does not undo a write that already happened.
- **D-23 A default Rust daemon build serves no Community endpoint (open; owner mootx01).** The Rust port implements community contract 1.4.0, except the `posture-mismatch` reason code (§ 5.8, Contract 1.4.0), with the Swift daemon's results: the contract in `community::contract`, the review session with its `skippedCount` in `community::review` (records above the caller's unlock, counted, never listed; R-363). The Rust daemon serves it only in builds with the `amk-community-hook` feature, which is off by default; so a default Rust build serves no Community endpoint.
- **D-24 Swift serve opens a PostgreSQL record as a SQLite file (open; owner mootx01).** The contract, in both
  ports: `serve` opens each estate it serves (the default and each mount) on its record's backend. A transient
  `--db` estate is a directory path, so it is always SQLite, in both ports. A PostgreSQL record is served on PostgreSQL through its connection string, admitted and wired as a SQLite
  estate is, with the two stderr lines of D-10, and with no Community tools (§ 5.8). A frozen serve refuses it
  before any connection (R-9). Rust does this (`runtime_estate_for_record`, `serve.rs:684-694`, through AriaMcpKit's
  PostgreSQL open). Swift builds a SQLite storage at the record's `databaseURL` for every backend
  (`ServeCommand.swift:375-386`, `openSQLiteStorage` at `:756-767`; mounts at
  `ServeMounts+OpenStorageAndWire.swift:40-41`). A Swift serve of a PostgreSQL record therefore opens or creates a
  SQLite file in the record's directory and serves that, not the PostgreSQL database. The fix gives Swift serve
  the PostgreSQL open that the Swift `aria-mcp` server already makes for a PostgreSQL record (ARIA_MCP_SERVER_SPEC
  § 6). Both callers reach one open in the lowest kit they share; the fix does not copy it into `mootx01` (ADR 0254).
  That kit is AriaMcpKit: the shared Swift PostgreSQL open lives in its `AriaResident` target, the twin of Rust's
  `estate_registry/open_postgres_estate.rs`, and `AriaResident` takes `PersistenceKitPostgreSQL` as a dependency of
  its main target. The Swift `aria-mcp` server calls it and keeps no copy; Swift `serve` calls it.
  The rest of the contract, in both ports (ADR 0281):
  - A mount's check skips `estate.json` for a PostgreSQL record, as the default serve does: the record, not a file
    in its directory, says where the estate is.
  - An estate stamped with an older format is refused with GeniusLocusKit's verdict, `migrationRequired` with cause
    `formatStamp` (GENIUSLOCUSKIT_INTERFACE `admitStamp` / `requireCurrent`). Serve reports that verdict as it is,
    on SQLite and PostgreSQL alike, and maps it to nothing else.
  - A refused open of either backend prints `mootx01 serve fatal: cannot open <backend> estate at <location>:
    <reason>`, `<backend>` being `SQLite` or `PostgreSQL`. A PostgreSQL location is redacted (PERSISTENCEKIT_SPEC,
    ADR 0246).

### § 10.2: Public surface with no production caller

Documented in the INTERFACE, constructed or called only by tests in this
repository: `DaemonProvider.rotateCredential` (`DaemonProvider+CredentialRotation.swift:27`),
`HandoverCoordinator`, `LeaseAuthority`, `MigrationGrantAuthority`,
`DefaultEstateMigrator`, `CommunitySourceEstateAccess` and
`DaemonFederationService` (the Apple app references the last by type). This is
recorded, not ruled: whether to wire or retire is § 9. A keyed open of
`CommunitySourceEstateAccess` refuses with `cipherInactive` when the cipher is not
active on the schema it checks, before any write, whichever way § 9 is ruled.
`DefaultEstateMigrator`'s escrow rules (`EscrowRules`) judge a candidate by its
posture. The file's first sixteen bytes give `plaintext`, `encrypted` or
`unreadable`. A candidate whose manifest records encryption `off` (read through
GeniusLocusKit's catalog with `EstateCatalog.readManifest`, never by parsing
`estate.json` here) is judged `off` when its file carries the plaintext magic.
An `off` candidate is admitted with `moveWithoutKey`: it is plaintext with no
pending upgrade (ADR 0279, ADR 0287), so it moves with no key and no escrow read,
and `KeyTransition.derive` gives no key transition for it. A candidate recorded
`off` whose file lacks the plaintext magic is judged `contradictsManifest` and
refused with `manifestContradictsFile`. A `plaintext` candidate is still refused
with `plaintextRequiresEncryptionUpgrade` until the encryption upgrade has
produced ciphertext (ADR 0309). `EscrowRules.judge` and `KeyTransition.derive`
have no production caller yet. Status: the `off` and `contradictsManifest`
postures are built in mootx01's change, not yet on develop; until it lands, an
`off` candidate is refused as `plaintext`.
Both opens first pass through the SQLite initialisation gate: `openExclusive()` and
`verifyReadOnlyOpen(destination:)` open through `SQLiteOpen.sqliteOpenV2`. When SQLite's
recorded first initialisation failed in this process, they throw
`StorageError.sqliteInitializeFailed(rc:)` unchanged, not wrapped in
`CommunityDaemonError`, before any key or write, opening nothing and keeping no handle.
Any other error thrown by `SQLiteOpen.sqliteOpenV2` arrives as
`StorageError.backendError(underlying:)`; a non-OK return code from the open is
handled locally as `CommunityDaemonError`.

### § 10.3: Stale code comments (defects of the code)

- `DaemonProvider+Activation.swift:62-65` says no production estate conformer exists;
  `CommunityEstateHost` is one.
- `DaemonShellMain.swift (`ExitCode`, :21)` and `MootInstallerCore/DaemonBundle.swift:41-44`
  describe `resident` as refusing with exit 4 until estate hosting lands; it
  is wired (`mootx01-daemon/main.swift:69-73`).
- `CommunityEstateHost+Handover.swift:15-18` says activation calls `stopWrites`
  before draining; activation never calls it.
- `ProviderPreference.swift:14-17` says the lease and grant keys are both
  zero-salt; the grant key is salted with the challenge digest. `:147` says
  the MAC covers five fields; it covers the domain and seven fields.
- `CommunityResidentMain.swift:15-50` lists seven startup steps (0 to 6) and omits the
  tool host, application service and model runtime steps.
- The header comment of `Sources/mootx01-daemon-contract-host/main.swift` says
  the composition uses a plaintext key provider; `runContractHost` uses a
  transient record.
- `ServeCommand.swift:9-13`, `Package.swift:7-12, 25-29` and `MootMain.swift:7-8`
  give a macOS floor of 15 or 26 and an incomplete non-macOS command list; the
  floor is 27 and the list is `MootMain.swift:95-119`.
- `apps/mootx01/Tests/Fixtures/query_tool_arguments.json` (its `_comment`) and
  `rust/Cargo.toml:22` cite a surface specification that is not in the
  published reference set.
- `GeniusLocusKit/EstateOpenPosture+FileGuards.swift:38-39` says the guard inspects the canonical
  file with `lstat`, so a symbolic link there is not refused. The guard probes the
  canonical path with `stat` and follows a link: a dangling link, or a link to a
  zero-length file, beside an aside is refused (§ 5.20).
- `PersistenceKit/rust/src/encryption/decide_file_key.rs:76` says the guard "passes at once on a non-empty
  file (one lstat)". The guard probes the canonical path with `stat`, through
  `fs::metadata` (`EstateEncryption/rust/src/check_pre_encryption_orphan.rs:48`), and follows a link (§ 5.20).

### § 10.4: Port differences outside the contract

- Tier passwords exist only in Rust. `db set-password` and
  `db create --no-sensitive-tiers` are Rust-only by design (ADR-025): the Swift
  port has no tier passwords, because it authenticates the owner through
  LocalAuthentication, so it has nothing to set. The contract that both ports
  share is the one in § 5.14: `db delete` needs the owner's authentication,
  `--yes` never skips it, and the checks run in the same order. Swift `db create`
  does not prompt for passwords.
- Report-write errors are Rust-only: `db delete` writes through a fallible
  `report: &mut dyn Write` sink, while Swift reports through nonthrowing `print`.
  Rust exits 1 if it cannot write the success or abort report (§ 5.14); the estate
  remains deleted after a failed success report and untouched after a failed
  abort report. This output-error handling differs, not the shared removal order
  or owner-authentication requirement.
