---
title: mootx01 CLI and Daemons Interface
version: 30.0.0
status: active
date: 2026-12-28
description: "Command and API surface of the mootx01 product package (apps/mootx01): the executables and features each port builds, the full mootx01 command registry with flags, environment and exit codes, implicit argv routing, version output, the daemon shell modes, and the public surface of MootDaemonProvider, MootCommunityDaemon, MootDaemonFederation and MootProductDock, with a Swift and Rust concordance."
spec_type: app
package: mootx01
languages: [swift, rust]
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOTX01_CLI_SPEC.md                # the behavioural contract this surface satisfies
  - docs/reference/INSTALLER_INTERFACE.md             # MootInstallerCore, MootEstateOpen and the install/uninstall/upgrade/enable/disable/db/models/preference contracts
  - docs/reference/MODELRUNTIMEKIT_SPEC.md            # MootAIProgram and the mootai child
  - docs/reference/FACTEXTRACTIONKIT_INTERFACE.md     # MootFactExtractorActivation
  - docs/reference/ARIA_MCP_INTERFACE.md              # the ARIA tools the server, query and botlink reach
  - docs/reference/FIRST_PARTY_PROVIDER_INTERFACE.md  # the first-party provider seam the resident composes
  - docs/reference/MOOTPRODUCTIDENTITY_INTERFACE.md   # every identity string, label and storage name used here
---

# mootx01 CLI and Daemons Interface

This document carries the package's documentation version: one number shared
by this INTERFACE and the companion `MOOTX01_CLI_SPEC.md`, which change
together. The number continues the documentation line of this application
(the installer documents ended at 2.39.1); the package manifests do not carry
it. The crate manifest carries the product version (1.1.5) and `Package.swift`
carries none. Behaviour is cited from the SPEC by section.

Written from the code of both ports. Line references are anchored to the files
named as of 2026-10-14. On 2026-10-22, the Rust `db.rs` and `install.rs` anchors
in § 2.2, § 10 and the 3.0.0 and 3.0.1 changelog entries, the `DbCommand.swift` anchors in
§ 2.2 and § 10, § 2.4's Swift service-environment citation (`InstallCommand.swift`)
and the Rust `upgrade.rs` anchors in § 10 were re-pinned. Active `cli.rs` and
`mootai.rs` references were also re-pinned to the working tree as of 2026-10-22
(including the preference option-order fix and the stress rewrite from
cli-option-syntax); the `cli.rs` and `mootai.rs` anchors quoted in earlier changelog
entries remain historical. The body anchors for `DbCommand.swift` and `db.rs`
are re-pinned to committed HEAD of db-create-cleanup-parity-2 on 2026-10-23; historical changelog
entries are unchanged. On 2026-10-26, the anchors in the § 2.4 `MOOTX01_VERSION` and
`MOOTX01_REPO` rows and in the § 10 matrix-records, grant re-issue and upgrade manifest refresh
key-order rows were re-pinned to the current code. On 2026-10-28, the `ServeCommand.swift` anchors in
the § 2.2 `db delete` row, the § 2.4 `MOOTX01_HTTP_PORT` and `MOOTX01_RESIDENCY` rows and the § 10
live-resident probe row were re-pinned to the current code after the serve format-stamp change (R-287 item 3),
and again, with the new § 10 mount format-stamp row, after the mount stamp pre-check.
On 2026-10-29 (4.0.0), the § 2.2 `upgrade` row and the § 2.4 `MOOTX01_VERSION` and
`MOOTX01_REPO` rows were re-pinned to the current code; the § 10 upgrade rows were not
(see the 4.0.0 changelog entry).

Two neighbours own surfaces this document only points at:

- `INSTALLER_INTERFACE.md` owns the `MootInstallerCore` and `MootEstateOpen`
  library signatures and the behaviour of `install`, `uninstall`, `upgrade`,
  `enable`, `disable`, `db`, `models` and `preference`. This document lists
  those commands' flags so the registry is complete; it does not restate their
  behaviour.
- `MODELRUNTIMEKIT_SPEC.md` (§ The mootai child) names `MootAIProgram` (the
  `mootai` program's code); `FACTEXTRACTIONKIT_INTERFACE.md` owns
  `MootFactExtractorActivation`.

## § 1: Package layout

### § 1.1: Swift (`apps/mootx01/Package.swift`)

Tools version 6.2, platform macOS 27. Products (`Package.swift:33-69`):

| Product | Kind | Target | Notes |
|---|---|---|---|
| `MootEstateOpen` | library | `Sources/MootEstateOpen` | the estate-open funnel and the `MOOTX01_RESIDENCY` parse (`ServeResidency`); see INSTALLER_INTERFACE |
| `MootInstallerCore` | library | `Sources/MootInstallerCore` | paths, client config, installer state machine; see INSTALLER_INTERFACE |
| `mootx01` | executable | `Sources/mootx01` | the CLI (§ 2) |
| `MootDaemonProvider` | library | `Sources/MootDaemonProvider` | the signed-provider substrate (§ 6) |
| `MootCommunityDaemon` | library | `Sources/MootCommunityDaemon` | the resident composition (§ 7) |
| `mootx01-daemon` | executable | `Sources/mootx01-daemon` | the thin daemon shell (§ 5) |
| `mootx01-daemon-contract-host` | executable | `Sources/mootx01-daemon-contract-host` | the headless contract-test host (§ 5.3) |
| `mootai` | executable | `Sources/mootai` | the model worker program: one file calling `MootAIProgram.MootAICommand`; every product process runs its hosted Core AI models and the NuExtract Tiny, when one is installed or configured, in one `mootai serve` child; see MODELRUNTIMEKIT_SPEC § The model worker program |
| `MootDaemonFederation` | library | `Sources/MootDaemonFederation` | **Pro/Enterprise only; absent from Community builds** (§ 8) |
| `MootProductDock` | library | `Sources/MootProductDock` | **Pro/Enterprise only; absent from Community builds** (§ 9) |

Targets that are not products: `MootAIProgram` (`MootAICommand`, linked by
`mootai` and by `MootFactExtractorActivationTests`) and
`MootFactExtractorActivation` (linked by `mootx01` and `MootCommunityDaemon`).

Trait: `Developer` (`Package.swift:81`). It defines `MOOTX01_DEVELOPER` on the
`mootx01`, `MootFactExtractorActivation` and `MootFactExtractorActivationTests`
targets and forwards GeniusLocusKit's `Developer` trait. No shipping build enables
it. The `mootx01` target also always defines `GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG`.
The GeniusLocusKit dependency is taken with the `MigrationFloor1_0` and
`CrossEncoder` traits.

In developer mode, `serve` configures the recall signal log from `config.json`
keys `signal_log` / `signal_log_run`, read by
`SignalLogBuilder.target(settingsDirectory:)` through MootProductIdentity
`Settings.load`, so a `config.json` that fails B-8a configures no log, as in Rust.

Test targets: `Mootx01CLITests`, `MootInstallerCoreTests`,
`MootDaemonProviderTests`, `MootCommunityDaemonTests`,
`MootCommunityContractTests`, `MootCommunityContractIntegrationTests`,
`MootCommunityContractValidationTests`, `MootFactExtractorActivationTests`,
`MootProductDockTests`, `MootDaemonFederationTests`.

### § 1.2: Rust (`apps/mootx01/rust/Cargo.toml`)

Crate `mootx01-cli` 1.1.5, edition 2021, lib `mootx01_cli` (`src/lib.rs`).
Binaries:

| `[[bin]]` | Path | Notes |
|---|---|---|
| `mootx01` | `src/main.rs` | the CLI (§ 2) |
| `mootai` | `src/bin/mootai.rs` | the model worker program; see MODELRUNTIMEKIT_SPEC § The model worker program |

`mootai` is the crate's only model child; AriaMcpKit's
`configure_mootai_child_from_settings` builds it beside the running
executable. MootProductIdentity's `fact_extraction_worker_executable` setting
(`fact_extraction.worker_executable` in `config.json`) has no reader in
`apps/mootx01`.

Features:

| Feature | Default | Effect |
|---|---|---|
| `encoder` | yes | `genius-locus-kit/encoder`: the span encoder runtime |
| `cross-encoder` | yes | `genius-locus-kit/cross-encoder`; twin of the Swift `CrossEncoder` trait on GeniusLocusKit |
| `harness-keyfile` | no | `genius-locus-kit/harness-keyfile`: the open posture reads a `db.key` beside the database |
| `developer` | no | `aria-mcp/developer`, `genius-locus-kit/developer`; twin of the Swift `Developer` trait (`MOOTX01_DEVELOPER`) |
| `amk-community-hook` | no | builds the code that names AriaMcpKit's Rust community hook: the community tool handler impls, `served_community_handler_for` and the `run_mounted_with` call in `serve` (§ 13.1). It is off by default; the crate's first moot-test set turns it on (`test-features`), and the second (`extra-test-features`) leaves it off |
| `vault-resident-hook` | no | builds the code that names VaultKit's Rust resident service: `ResidentVaultSync` and the Obsidian coordinator `community_dispatch_for` sets over it (§ 13.1, § 13.11; R-364, S-553). It is off by default; the crate's first moot-test set turns it on (`test-features`), and the second (`extra-test-features`) leaves it off |

`build.rs` sets the compile-time `MOOTX01_BUILD_EDITION` to `enterprise` or
`community` (SPEC § 5.11).

Library modules (`src/lib.rs:24-38`): `cli` (§ 2, § 3), `commands` (one module
per subcommand; `commands::dispatch`), `core` (the installer core port),
`review` (the review session engine, SPEC § 7.2), `obsidian` (the Obsidian
sync-status state machine, SPEC § 7.2), `community` (the Community 1.1 surface, § 13).

## § 2: The `mootx01` command registry

### § 2.1: Registries

- Swift: the root is `struct Mootx01: AsyncParsableCommand`
  (`Sources/mootx01/MootMain.swift:18`) on swift-argument-parser. The macOS
  registry is `MootMain.swift:56-88`; the non-macOS registry is
  `MootMain.swift:95-119`.
- Rust: `cli::parse` (`rust/src/cli/resolve_argv0_dispatch.rs:51 .. cli/parse.rs:103`) is a hand-rolled parser
  returning `cli::Command` (`cli/bot_link_sub.rs:22 .. cli/command.rs:130`); `commands::dispatch`
  (`rust/src/commands/mod.rs:92-152`) runs it. Before it routes a command, dispatch
  calls `aria_mcp::runtime::configure_onnx_runtime_from_settings` with
  `EstateCatalog::configuration_directory()`, which records
  `recall_compression.ort_library` as the process ONNX Runtime path (SPEC § 5.1).
  A later host call replaces the recorded path only when its settings name
  `ort_library`; a recorded path has no effect once a runtime has loaded. This is
  Rust only: the Swift port uses Core AI. `--version`, `--help`, `-h`, `help`,
  `help <subcommand>` and `<subcommand> --help` (`cli/args.rs:3`) are handled by
  `main.rs` (`:31-49`) and never reach dispatch, so they record nothing. The
  `mootai serve` child records its own path (§ 5.4).

### § 2.2: Command table

Every name below was found in code. "Swift" is the line carrying the
`commandName`; "Rust" is the match arm in `cli.rs`. Swift paths are under
`apps/mootx01/Sources/`; Rust paths under `apps/mootx01/rust/src/`.

| Command | Swift | Rust | Swift registry | Shown in Swift `--help` | In Rust root usage |
|---|---|---|---|---|---|
| `serve` | `mootx01/Commands/ServeCommand.swift:38` | `cli/parse.rs:27` | macOS | yes | yes |
| `proxy` | `mootx01/Commands/ProxyCommand.swift:7` (run body `runProxy.swift:7`) | `cli/parse.rs:45` | macOS | yes | yes |
| `drain` | `mootx01/Commands/DrainCommand.swift:34` | `cli/parse.rs:46` | macOS | yes | **no** |
| `reindex` | `mootx01/Commands/ReindexCommand.swift:36` | `cli/parse.rs:47` | macOS | yes | **no** |
| `dream` | `mootx01/Commands/DreamCommand.swift:41` | `cli/parse.rs:48` | macOS | yes | **no** |
| `install` | `mootx01/Commands/InstallCommand.swift:18` | `cli/parse.rs:28` | both | yes | yes |
| `upgrade` | `mootx01/Commands/UpgradeCommand.swift:64` | `cli/parse.rs:49` | macOS | yes | yes |
| `uninstall` | `mootx01/Commands/UninstallCommand.swift:21` | `cli/parse.rs:29` | both | yes | yes |
| `db` | `mootx01/Commands/DbCommand.swift:42` | `cli/parse.rs:30` | both | yes | yes |
| `db create` | `DbCommand.swift:61` | `cli/parse_db.rs:15` | both | yes | n/a |
| `db register` | `DbRegisterCommand.swift:12` | `cli/parse_db.rs:38` | both | yes | n/a |
| `db unregister` | `DbUnregisterCommand.swift:12` | `cli/parse_db.rs:48` | both | yes | n/a |
| `db list` | `DbCommand.swift:109` | `cli/parse_db.rs:58` | both | yes | n/a |
| `db open` | `DbCommand.swift:140` | `cli/parse_db.rs:64` | both | yes | n/a |
| `db mount` | `DbMountCommand.swift:16` (`DbMountCommand`) | `cli/parse_db.rs:74` (`commands/db/mount.rs:7`) | both | yes | n/a |
| `db unmount` | `DbUnmountCommand.swift:16` (`DbUnmountCommand`) | `cli/parse_db.rs:84` (`commands/db/unmount.rs:6`) | both | yes | n/a |
| `db delete` | `DbCommand.swift:179` (`DbDeleteCommand`; `performDelete` `DbDeleteCommand+performDelete.swift:75-173`, with `readEstateID: (EstateRecord) async throws -> UUID`, `disposeIdentityKey: (UUID) throws -> Void`, `warn: (String) throws -> Void` defaulting to stderr, defaulted `removeEntry`, and defaulted `liveResident: (URL) -> ResidentMarker?` (`ServeCommand.liveResident(pidURL:)`, `ServeCommand+LiveResident.swift:33-36`); reads the UUID and disposes of the identity key before entry removal) | `cli/parse_db.rs:94` (`commands/db/delete.rs:16-114`, with `identity_folder: &Path`, `now_millis: i64`, `report: &mut dyn Write` and `warn: &mut dyn Write`; reads through `read_estate_id_for_delete` at `db/read_estate_id_for_delete.rs:7-37` and disposes of the identity key before entry removal; the live-resident probe is `serve::live_resident` in production and `create_cleanup_hooks::Guard::with_live_resident` (`db/create_cleanup_hooks/guard.rs:24`) under `#[cfg(test)]`) | both | yes | n/a |
| `db set-password` | none (Rust only) | `cli/parse_db.rs:109` (`commands/db/set_password.rs:7`) | Rust only | no | n/a |
| `preference` | `mootx01/Commands/PreferenceCommand.swift:43` | `cli/parse.rs:31` | both | yes | yes |
| `preference list` / `get` / `set` | `PreferenceListCommand.swift:21` / `:263` / `:310` | `cli/parse_preference.rs:43` / `:47` / `:47` | both | yes | n/a |
| `facts` | `mootx01/Commands/FactsCommand.swift:23` | `cli/parse.rs:32` | both | yes | yes |
| `facts floor` | `FactsFloorCommand.swift:10` | `cli/parse_facts.rs:12` | both | yes | n/a |
| `recall-effort` | `mootx01/Commands/RecallEffortCommand.swift:10` | `cli/parse.rs:33` | both | yes | yes |
| `candidate-pick` | `CandidatePickCommand.swift:10` | `cli/parse.rs:34` | both | yes | yes |
| `jev-judge` | `mootx01/Commands/JevJudgeCommand.swift:33` | `cli/parse.rs:35` | both | yes | yes |
| `models` | `mootx01/Commands/ModelsCommand.swift:40` | `cli/parse.rs:36` | both | yes | yes |
| `models install` | `ModelsInstallCommand.swift:15` | `cli/parse_models.rs:11` | both | yes | n/a |
| `models ort-library` | none (Rust only) | `cli/parse_models.rs:31` | none | n/a | n/a |
| `status` | `mootx01/Commands/StatusCommand.swift:18` | `cli/parse.rs:37` | both | yes | yes |
| `query` | `mootx01/Commands/QueryCommand.swift:41` | `cli/parse.rs:43` | both | yes | yes |
| `botlink` | `mootx01/Commands/BotLinkCommand.swift:37` | `cli/parse.rs:44` | both | yes | yes |
| `botlink ping` / `list` / `call` / `rpc` | `BotLinkCommand.swift:55` / `:223` / `:238` / `:280` | `cli/parse_botlink.rs:29` / `:37` / `:45` / `:46` | both | yes | n/a |
| `unlock` | `mootx01/Commands/UnlockCommand.swift:47` | `cli/parse.rs:50` | macOS | yes | yes |
| `lock` | `LockCommand.swift:20` | `cli/parse.rs:51` | macOS | yes | yes |
| `manager-lane` | none (Rust only) | `cli/parse.rs:57` (`parse_manager_lane.rs:16-31`) | Rust only | no | yes (`cli/root_usage.rs:31`) |
| `manager-lane setup` | none (Rust only) | `parse_manager_lane.rs:24-28` (`commands/manager_lane_setup.rs:39`) | Rust only | no | n/a |
| `enable` | `mootx01/Commands/EnableCommand.swift:27` | `cli/parse.rs:58` | both | yes | yes |
| `disable` | `DisableCommand.swift:16` | `cli/parse.rs:59` | both | yes | yes |
| `codex-memory` | `mootx01/Commands/CodexMemoryCommand.swift:9` | `cli/parse.rs:75` | both | yes | **no** |
| `codex-memory doctor` | `CodexMemoryDoctorCommand.swift:13` | `cli/parse.rs:79` | both | yes | n/a |
| `codex-memory import-chronicle` | `CodexMemoryDoctorCommand.swift:84` | `cli/parse.rs:89` | both | yes | n/a |
| `codex-hook` | `CodexHookCommand.swift:13` | `cli/parse.rs:67` | both | no (hidden) | no |
| `hook-capture` | `mootx01/Commands/HookCaptureCommand.swift:53` | `cli/parse.rs:60` | both | no (hidden) | no |

**Swift only:** none. **Rust only:** `db set-password` and `manager-lane setup`. The
second is a stated port difference, not a gap: on the Mac the signed app is the only
opener of the manager lane's setup window (S-547 item 6; § 5.6). The model children are not `mootx01`
subcommands: both ports run them as the separate `mootai` executable (§ 5.4).
"macOS" in the Swift registry column means the command is absent from the
non-macOS registry (`MootMain.swift:95-119`); the Rust port compiles every
command on every platform it builds for.

**Restored-key lines (R-79).** When `install` or `db create` restores the estate key
from an existing key backup, the Rust commands write one line to stderr, chosen by
outcome (MOOTX01_CLI_SPEC § 5.19). Each line is followed by one newline:

- `RecreatedFromBackup` (`db.key` was missing): `Restored the estate key from an existing key backup.`
- `RestoredFromBackup` on successful provision (`db.key` was the wrong length, and was replaced in place from the backup): `db.key was unusable. It was replaced with the estate key from the key backup.`

The text is defined at `commands/db/key_notices.rs:7-14`. The shared `provide_install_key`
path repairs a wrong-length `db.key` through PersistenceKit's re-export of EstateEncryption's `repair_install_key`
before returning the key (`db/provide_install_key.rs:13-41`): atomic replacement, mode
`0600`, refusal of a valid differing key. An unreadable regular `db.key` is refused
by EstateEncryption's repair (ruling R-237): `InstallKeyUnavailable` at the key path,
with `the key file cannot be read: <os>`, writing nothing. mootx01 does no pre-read;
it reports the refusal before any manifest write, leaving `db.key` and the backup
record as found. No restored-key notice is printed for that refusal. A failed repair
carries this template, with no key bytes (`db/provide_install_key.rs:17-19`):

```
db.key could not be replaced with the key from the key backup. If db.key cannot be read, make it readable by its owner; otherwise move db.key aside. Then run the command again. Cause: {e}
```

Stdout is unchanged, and neither notice names a filesystem path or prints key bytes.
`db create` refuses an existing directory and cannot reach the wrong-length-key repair;
install's stale-declaration path and upgrade can. Upgrade repairs wrong-length keys
silently, reports an unreadable-key refusal, and stops on a repair failure through its
existing manifest-not-refreshed or could-not-provision failure (MOOTX01_CLI_SPEC § 5.19).
The Rust gates are `provide_refuses_unreadable_key_file` and
`install_refuses_an_unreadable_key_beside_a_stale_declaration` (both depend on
EstateEncryption's R-237 repair change), plus the readable-differing control
`install_refuses_a_readable_differing_key_beside_a_stale_declaration` (does not depend
on that change). Without EE's R-237 change the two unreadable-key gates fail because
repair replaces the file. Swift's product key is a Keychain item on macOS; it has no
`db.key` or file backup record, so it has no Part 1 repair counterpart, counterpart
test for these Rust refusal gates, or R-79 notice trigger. Its file custody is
harness-only, and Swift PersistenceKit re-exports none of that family (R-211).

**Install's stale plaintext declaration (K-229, R-200).** For an absent or empty
estate file, a registered estate gets its key before the encrypted manifest:
Rust `provide_install_key`, Swift `EstateOpenPosture.provideKeyWithOrigin(for:)`
on macOS. Swift off macOS, and a transient estate in either port, provide no key
but still record the posture. The contract and gate levels are in MOOTX01_CLI_SPEC
§ 5.16 (`install/replace_stale_plaintext_declaration_with_refresh.rs:7-34`; `InstallCommand.swift:144-156`, `InstallCommand+StalePlaintextDeclaration.swift:31-55`).

| Failure | Result and recovery |
|---|---|
| Key provision | Install exits 1 before the encrypted-manifest write; the plaintext declaration stays. Both ports' recovery clause is `Pass --no-encrypt if plaintext was intended.`; Rust avoids a doubled period (`install/stale_plaintext_declaration_error.rs:13-14`; `InstallCommand+StalePlaintextDeclarationError.swift:27`). MOOTX01_CLI_SPEC § 5.16 records both ports' exit-1 evidence. |
| Manifest write after a key was provided | Install exits 1 in both ports; the key and its backup record stay (Swift: the Keychain item). Nothing is discarded, including a newly minted key; retry loads it and mints none. The trailing text in both ports is ``{error}. The encrypted manifest was not written; the estate's key was kept, and running `mootx01 install` again does not make another.`` |
| Manifest write when no key was provided (Swift off macOS, or transient) | Install exits 1 in both ports without claiming a key was kept. The trailing text in both ports is ``{error}. The estate was not switched to encrypted; no key was provided, and running `mootx01 install` again retries.`` |

`{error}` denotes the manifest error; the command-specific prefix is unchanged
(prefix `install.rs:254-258`; manifest-failure text `install/stale_plaintext_declaration_error_display.rs:9-12`; `InstallCommand+StalePlaintextDeclarationError.swift:28-31`). R-33 is unchanged:
`db create`'s minted-key disposal during create cleanup does not carry over to install.

### § 2.3: Flags and arguments per command

`--db <name>|<dir>/<name>` everywhere means: a registered estate name, or a path.
A path whose canonical `<dir>/<name>/` is a registered estate's directory selects that
registered estate, with its registered posture, even when that directory is absent
(S-139, S-172). Only a path that no registered record owns attaches a transient estate
at that path, through the owner's selector validation; an unregistered bare name is
refused. The match is the owner's canonical-directory comparison (GeniusLocusKit
`registeredRecord(selecting:)`, Rust `registered_record_selecting`): symbolic links,
aliases, letter case where that directory folds case, and an absent tail are resolved by
that comparison, not by lowercasing the text. Absent, the catalog's active estate.

After catalog selection, `db create <value>` and `db register <value>` make the same
registered-first check. Effect exclusions and refusal order are MOOTX01_CLI_SPEC § 5.20.

Declared long-option syntax for both binaries and both ports is MOOTX01_CLI_SPEC § 5.22.
For `preference get` / `set`, `--db` (separate or attached value) and help
may appear anywhere before a flag-position `--`, including before or between
positionals. Key then value fill in order; after `--` all tokens are positional.
The terminator supplies no key or value; unknown options before it and extra
positionals are usage errors.

| Command | Swift arguments and flags | Rust arguments and flags |
|---|---|---|
| `serve` | `--db`, `--http <port\|auto>`, `--frozen`, `--in-memory`, `--mount <name>` (repeatable) | same set, `--mount` repeatable (`cli/take_positional.rs:14 .. cli/parse_serve.rs:25`) |
| `proxy` | `--http <url>` (default `http://127.0.0.1:4242`) | `--daemon-url <url>` (default: the `daemon.port` file, else 4242) |
| `drain` | `--db` | `--db` |
| `reindex` | `--lane <keyword>` (required), `--db` | `--lane <keyword>` (required; `cli/parse_drain.rs:11` `REINDEX_LANES = ["keyword"]`), `--db` |
| `dream` | `--db` | `--db` |
| `install` | `--target <ids>`, `--location global\|local`, `--mode server\|skills\|plugin`, `-y/--yes`, `--grant-permissions`, `--no-permissions`, `--no-place`, `--no-manager`, `--no-daemon`, `--vault-on`, `--vault-off`, `--no-encrypt`, `--subject-rider-off`, `--reuse-db`, `--replace-db` | `--target`, `--location`, `--mode`, `-y/--yes`, `--grant-permissions`, `--no-permissions`, `--no-mgr`, `--no-daemon`, `--vault-on`, `--vault-off`, `--no-encrypt`, `--reuse-db`, `--replace-db` |
| `upgrade` | `--from <path>`, `--version <tag>`, `--db`, `--check`, `--yes`, `--no-restart`, `--backfill-only`, `--converge-only` (hidden) | `--from`, `--db`, `--check`, `--yes`, `--no-restart`, `--backfill-only`, `--converge-only` (absent from help) |
| `uninstall` | `--target <ids>`, `-y/--yes`, `--purge` | `--target`, `--location global\|local`, `-y/--yes`, `--purge` |
| `db create` | `<value>`, `--no-encrypt` | `<value>`, `--no-encrypt`, `--no-sensitive-tiers` (skips the tier-password prompts and leaves tiers with no password sealed; `cli/parse_db.rs:22`) |
| `db register` | `<value>` | `<value>` |
| `db unregister` / `open` | `<name>` | `<name>` |
| `db list` | none | none |
| `db mount` / `db unmount` | `<name>` | `<name>` |
| `db delete` | `<name>`, `-y/--yes` | `<name>`, `-y/--yes` |
| `db set-password` | none | `<restricted\|secret>` (`private` is refused; `cli/parse_db.rs:100-119`) |
| `preference list` | `--db` | `--db` |
| `preference get` | `<key>`, `--db` | `<key>`, `--db` |
| `preference set` | `<key> <value>`, `--db` | `<key> <value>`, `--db` |
| `facts floor` | `[value]`, `--db` | `[value]`, `--db` |
| `recall-effort` | `[low\|medium\|high\|ultra]`, `--db` | same |
| `candidate-pick` | `[score\|legacy]`, `--db` | same |
| `jev-judge` | `[on\|off]`, `--key-stdin`, `--clear-key`, `--allow-plaintext-key`, `--db` | same |
| `models install` | `[id]`, `--defaults`, `--manifest <path\|url>`, `--db` | same |
| `models ort-library` | none (Rust only) | `<absolute-path>` (INSTALLER_INTERFACE § The ONNX Runtime library setting) |
| `status` | none | none |
| `query` | `<verb>`, `--db`, `--json`, then `--key value` pairs; after `--` every token is a tool argument | same (`cli/parse_jev_judge.rs:18 .. cli/parse_query.rs:27`) |
| `botlink ping` / `list` | `--http <url>`, `--db <name>` | same |
| `botlink call` | `<verb>`, `--args <json>`, `--http`, `--db`, then `--key value` pairs | same |
| `botlink rpc` | `[frame]` (absent: stdin to EOF), `--http`, `--db` | same |
| `unlock` | `<private\|secret>` (`restricted` accepted as `private`) | same, lower-cased at parse; the tier password is read from the controlling terminal, never stdin (SPEC § 5.14, § 5.15) |
| `lock` | none | none |
| `manager-lane setup` | no command (Rust only) | none; `--help` or `-h` after `manager-lane` or after `setup` prints its help (`parse_manager_lane.rs:23`, `:26`) |
| `enable` | `<feature>` (`memory-tool`, `harness-memory`, `codex-memory`), `--yes`, `--ingest-all`, `--mode augment\|moot-only`, `--automatic-recall` | `<feature>` (`memory-tool`, `harness-memory`), `-y/--yes`, `--ingest-all` |
| `disable` | `<feature>` (same three), `--yes`, `--restore-all`, `--no-restore` | `<feature>` (same two), `-y/--yes`, `--restore-all`, `--no-restore` (mutually exclusive at parse) |
| `codex-memory doctor` | none | none |
| `codex-memory import-chronicle` | `--yes` | `-y/--yes` |
| `codex-hook` | `<event>` | `<event>` |
| `hook-capture` | none (reads stdin) | none |

`db delete` requires the owner's authentication in both ports and `-y/--yes`
skips only its typed confirmation: Rust asks for the secret-tier password,
Swift asks LocalAuthentication to approve tier `secret` on macOS. Off macOS it runs the four checks of MOOTX01_CLI_SPEC § 5.14 first, then refuses with `DbRefusal`, exit 1, and no usage text. Its directory check and removal go by path name, so it relies on the precondition in MOOTX01_CLI_SPEC § 5.14 that no user other than the owner may write the estate directory's parent or any directory above it (R-233). On Rust the tier password is read from the
controlling terminal, never from stdin; with no terminal the command refuses
before any prompt (MOOTX01_CLI_SPEC § 5.14, § 5.15). A mounted estate is refused
before any prompt with ``'<name>' is mounted; run `mootx01 db unmount <name>` first.``,
and an estate whose `estate.pid` names a live resident is refused as the last check
with `cannot delete estate '<name>': mootx01 process <pid> is serving it; stop that
process and rerun; nothing was removed` (MOOTX01_CLI_SPEC § 5.14, steps 4 and 8). Both
exit 1. `db set-password` and
`db create --no-sensitive-tiers` exist in Rust only, by design: Swift has no
tier passwords (MOOTX01_CLI_SPEC § 5.15, § 10.4).

The flag differences in this table are recorded as defects in SPEC § 10.
`-y` is accepted by the Rust port only; the Swift `enable`, `disable` and
`codex-memory import-chronicle` take the long `--yes` alone, a known defect
(SPEC § 10, D-6). The `--restore-all` / `--no-restore` exclusion is enforced
by the Rust port only; Swift accepts both and `--no-restore` wins (SPEC § 10,
D-14).

`serve --mount <name>` is the only repeatable flag in this table: it may appear any
number of times, and a missing value is a usage error (`cli/take_positional.rs:14 .. cli/parse_serve.rs:25`). Its refusals,
the mount set and the mount open are MOOTX01_CLI_SPEC § 5.17. `db mount` and
`db unmount` take one registered name and change only the install catalog.

`upgrade` adds no flag for PostgreSQL estates. Its PostgreSQL estate steps, the R-35
audit-layout ladder and the R-10 estate-ID schema archive into `moot_archive`, print the
lines and follow the order given in MOOTX01_CLI_SPEC § 5.5, on both success and failure.
Both ports run them on every upgrade route (MOOTX01_CLI_SPEC § 5.3), including the
convergence after a new binary is placed (`--converge-only` and its in-image fallback), in
the same position: after the manifest refresh and before the preference-table migration.
On a SQLite estate both steps do nothing.

**`mootx01 manager-lane setup` (Rust only).** It asks the running daemon for a manager
lane setup window over the daemon's setup-control port and shows the window's code on
the controlling terminal (§ 5.6, "Rust port"). The help text is `cli/subcommand_usage.rs:273-281`. Reset
is the same command: run while a password is set, it opens a window whose code lets
moot-mgr's next set replace the verifier, and the old password works until then (S-547
item 3). The Mac has no such command; its opener is the signed app (S-547 item 6).
The steps (`run_manager_lane_setup.rs:49-85`):

1. Open the controlling terminal for writing: `/dev/tty`, or `CONOUT$` on Windows
   (`controlling_terminal.rs:17-21`; `open_terminal_output.rs:13-16`, `:22-25`).
   With none, it refuses before it reads any file or calls the daemon, so no window
   opens.
2. Read `manager-lane-setup.port` in the configuration directory, at most 16 bytes; it
   must hold one to five ASCII digits, valued 1 to 65535, and an optional final newline
   (`:15-17`, `:87-95`).
3. `POST /manager/setup-window/challenge` with an empty body to `127.0.0.1:<port>`; the
   answer must be 204. The request carries `Host: 127.0.0.1:<port>` and no `Origin`; the
   connect, each write and each read wait at most 10 seconds, and at most 64 KiB of the
   reply is read (`loopback_transport.rs:14-17`, `:22-43`).
4. Read `manager-lane-setup.challenge` in the community-daemon folder, at most 64 bytes, <!-- external -->
   and check it is non-empty base64url (`run_manager_lane_setup.rs:18-19`, `:66-72`). On
   Linux and macOS the file is opened with `O_NOFOLLOW` and `O_NONBLOCK` and must be a
   regular file owned by the caller's real user id; on Windows it is opened without
   following a reparse point and must be a regular file
   (`commands/manager_lane_setup/read_challenge_file_as.rs:12-38`).
5. `POST /manager/setup-window/open` with `{"challenge":"<value>"}`; the answer must be
   200 with a `code` of 1 to 32 ASCII letters and digits (`run_manager_lane_setup.rs:20-21`,
   `:97-104`).
6. Write `Manager lane setup code: <code>` and the line `Enter this code in moot-mgr
   within 5 minutes to set the manager password.` to the terminal (`:23`, `:83`).

The code goes to the controlling terminal only. Nothing is written to stdout, and the
code is never written to stderr. A refusal writes one line to stderr, `mootx01
manager-lane setup: <message>.` (`run_manager_lane_setup.rs:44`), and no message
carries a challenge, a code or an underlying error's text (`manager_lane_setup_error.rs:8-10`).

| Exit | When | Message (`manager_lane_setup_error.rs:36-55`; usage: `parse_manager_lane.rs:18-29`) |
|---|---|---|
| 0 | the code was written to the terminal (`commands/manager_lane_setup.rs:51-54`) | none |
| 1 | no controlling terminal; no window opened | `no controlling terminal is available; the setup code is shown only on a terminal, so no setup window was opened` |
| 1 | `manager-lane-setup.port` is absent | `the manager lane is not running; no setup window was opened` |
| 1 | the port file cannot be read | `the setup-control port file could not be read` |
| 1 | the port file holds no port | `the setup-control port file does not hold a port` |
| 1 | no answer, or an answer that is not HTTP | `the daemon's setup-control port did not answer` |
| 1 | the challenge request is not answered 204 | `the daemon refused to issue a setup challenge (HTTP <status>)` |
| 1 | the challenge file is missing, not the caller's own regular file, too large, or not base64url | `the setup challenge file could not be read as this user's own file` |
| 1 | the open request is not answered 200 | `the daemon refused to open a setup window (HTTP <status>)` |
| 1 | the open reply holds no acceptable code | `the daemon's reply held no setup code` |
| 1 | the code cannot be written to the terminal | `the setup code could not be written to the terminal; run the command again for a new one` |
| 64 | `mootx01 manager-lane` with no subcommand | `Error: 'manager-lane' requires a subcommand: setup.`, a blank line, `Use 'mootx01 manager-lane --help' for usage.` |
| 64 | an unknown subcommand | `Error: unknown 'manager-lane' subcommand '<word>'. Use: setup` |
| 64 | any argument after `setup` other than `--help` / `-h` | `Error: unexpected argument '<word>' for 'manager-lane setup'.` |

Usage errors go to stderr from `main.rs:22-28`. A 403 `setup_refused` on the open
request (a challenge that was replaced, lapsed or already presented) is the "refused to
open" line with `HTTP 403`.

### § 2.4: Environment read by the commands

| Variable | Read by | Ports |
|---|---|---|
| `MOOTX01_HTTP_PORT` | `serve` (transport), `status` (port probe, Swift) | both (`ServeCommand.swift:944-974`, `resolveResidentPort`; `serve.rs:375-421`) |
| `MOOTX01_FROZEN` | `serve` (`1` = frozen; the flag wins); `mootx01-daemon resident` (Swift), which refuses a frozen start | both (`EstatePosture.resolve`; `ServeCommand.swift:90`; `serve.rs:140-147`; `FrozenResidentRefusal.swift`) |
| `MOOTX01_RESIDENCY` | `serve` (residency hint and the resident-index ledger ceiling) | both: Swift `ServeCommand.swift:309-315` (`ServeResidency.parse`, `apply(to: .shared, ...)`); Rust `serve.rs:215-219`. The `disk` hint reaches SQLite estates in both ports; PostgreSQL ignores it (SPEC § 10.1 D-10) |
| `MOOTX01_VERSION` | `upgrade` (release tag) | Swift only (`UpgradeCommand.swift:447`) |
| `MOOTX01_REPO` | `upgrade`, required-model fetch | both (`UpgradeCommand+repoSlug.swift:10-13`, `RequiredModels+Repository.swift:17-20`; `required_models/repo.rs:6`) |
| `MOOTX01_UPGRADE_PAYLOAD_DIR` | `upgrade` payload directory | both (`RequiredModels+Ensure.swift:22`; `required_models/directory_digest.rs:16`) |
| `MOOTX01_UPGRADE_AGENTS_HELD` | `upgrade --converge-only` (the convergence child): set to `1` by the upgrade parent on the convergence child when it holds the agents; the child then prints the held line instead of "not serving" | both ports (Swift `UpgradeAgentsHold.childEnvironmentKey`; Rust `commands::upgrade_agents_held::CHILD_ENV_KEY`) |
| `MOOTX01_NO_UPDATE_CHECK` | the update advisor | both (`MootInstallerCore/UpdateAdvisor.swift:83`; `core/update_advisor/advisor/methods.rs:15`) |
| `CODEX_HOME`, `HERMES_HOME`, `APPDATA`, `LOCALAPPDATA`, `XDG_DATA_HOME`, `HOME`, `USERPROFILE` | client discovery and paths | see INSTALLER_INTERFACE |

Written into service environments by `install` / `enable`, not read by the
CLI itself: `MOOTX01_HTTP_PORT`, `MOOTX01_VAULT`, `MOOTX01_SUBJECT_RIDER`,
`MOOTX01_RESIDENCY`, `MOOTX01_MEMORY_TOOL` (Swift `InstallCommand.swift:604-614`,
`EnableCommand.swift:57`); Rust adds `MOOTX01_DATA_DIR` to its service units
(`core/service/daemon_unit_tests.rs:17`).

`HOME` has a second reader: the launchctl guard (SPEC § 5.21). Every launchctl call the Swift
CLI makes is issued only when `HOME` is unset, empty, or resolves to the password-database
home, and when the home the operation acts on resolves there too. A substituted `HOME` makes
those calls refuse, and the refusal detail names both homes. The launchctl test seam is a
task-local (`LaunchAgent.$launchctlExecutor`), not an environment variable. No shipped code
reads an environment value for it.

`ServeResidency` is the parsed `MOOTX01_RESIDENCY` posture, one type per port:
Swift `public struct ServeResidency` in `MootEstateOpen/ServeResidency.swift`, and
Rust `commands::serve::ServeResidency` in `rust/src/commands/serve.rs`. Its fields
are `hint` (`ResidencyHint`), `budget` (`ResidentIndexBudget`) and `warning` (the
refusal line, `nil` in Swift and `None` in Rust when the value was accepted). The
parse is `parse(rawValue:)` in Swift and `parse(raw)` in Rust, and it is pure. The
apply is `apply(to:physicalMemoryBytes:)` in Swift and `apply(ledger,
physical_memory_bytes)` in Rust; it configures the ledger it is given. `serve`
calls the parse once and the apply once, on `ResidentMemoryLedger.shared`.

### § 2.5: Pre-encryption orphan refusal (R-93)

The contract is MOOTX01_CLI_SPEC § 5.20. The guard and its error are in the
EstateEncryption library: ESTATEENCRYPTION_INTERFACE.md, the "Pre-encryption orphan
guard" subsections of its Swift and Rust sections, and caller duty 12.

| Port | Guard | Refusal |
|---|---|---|
| Swift | `EstateEncryptionMigrator.checkPreEncryptionOrphan(at: URL) throws` | `MigrationError.preEncryptionOrphan(recovery: String)`; `description` is the MOOTX01_CLI_SPEC § 5.20 text |
| Rust | `persistence_kit::check_pre_encryption_orphan(path: &Path) -> MigrationResult<()>` (PersistenceKit's re-export of the EstateEncryption guard; the crate has no direct estate-encryption dependency, R-34) | `MigrationError::PreEncryptionOrphan { recovery: String }`; `Display` is the same text |

The guarded entry points are the eight named in MOOTX01_CLI_SPEC § 5.20: `db create`,
`install`, `upgrade`, `serve`, `preference`, `facts`, `jev-judge` and `recall-effort`.
The registry names are in § 2.2.

The guard refuses when the canonical file is absent, a dangling link, or zero-length
while the aside exists. A zero-length file gets the same refusal text as a missing one;
there is no separate wording.

Current state: both ports run the guard, with one divergence. Swift `db create` refuses an
orphaned estate, by name or by a path naming its directory, with "already registered", or an
existing directory with "'<dir>' already exists", before it reaches the guard, so it does
not show the recovery text; Rust `db create` runs the guard first and does. The Rust commands
`db create`, `install`, `upgrade` and `serve`, and the `preference`, `facts`, `jev-judge` and `recall-effort`
commands (through `estate_path`), call `check_pre_encryption_orphan`. A Rust refusal exits
with `exit::FAILURE` (1, § 4.1) and no new exit code. Its text goes to stderr: `mootx01:
<text>` for `install`, `mootx01 upgrade: <text>` for `upgrade`, `mootx01 serve fatal:
estate encryption posture unavailable: <text>` for `serve`, and the bare `<text>` for the
other commands. A mounted estate refused by the guard is skipped and reported, and the serve continues. Rust prints the guard's text with no command hint; Swift prints it as a posture failure with its origin-based hint (MOOTX01_CLI_SPEC § 5.17, § 5.20). The Swift commands reach the guard through two shared
points: GeniusLocusKit's `EstateOpenPosture.resolveWithKeyOrigin` and
`provideKeyWithOrigin`, which run it before any key call and throw
`EstateOpenPosture.Error.preEncryptionOrphan`, and every PersistenceKit SQLite open, which
rethrows it as `StorageError.backendError`. Both carry the guard text. Swift `install` does not open the estate database; its macOS stale-plaintext key-provision path reaches the guard (SPEC § 5.20). MOOTX01_CLI_SPEC § 5.20
Current state names the call sites; § 10.1 D-18 records the Swift `db create` divergence and
the Swift `--replace-db` gap.

## § 3: Implicit routing

### § 3.1: Swift `ArgvDispatch` (`Sources/MootInstallerCore/ArgvDispatch.swift:39-104`)

```swift
public enum ArgvDispatch {
    public static let proxyInvocationName = "mootx01-proxy"
    public static let botLinkInvocationName = "mootx01-botLink"
    public static func resolvedArguments(argv0: String, rawArgs: [String], stdinIsPipe: Bool) -> [String]
}
```

Called only on macOS (`MootEntry.swift:38-60`), with `stdinIsPipe` =
`isatty(stdin) == 0`. Rules in order: basename `mootx01-botLink` prepends
`botlink` unless the first argument already is `botlink`; otherwise only a bare
invocation is changed: basename `mootx01-proxy` gives `["proxy"]`, a pipe on
stdin gives `["serve"]`.

### § 3.2: Rust `cli::resolve_argv0_dispatch` (`rust/src/cli/resolve_argv0_dispatch.rs:21-48`)

```rust
pub const PROXY_INVOCATION_NAME: &str = "mootx01-proxy";
pub const BOTLINK_INVOCATION_NAME: &str = "mootx01-botLink";
pub fn resolve_argv0_dispatch(argv0: &str, args: &[String], stdin_is_pipe: bool) -> Vec<String>;
pub fn parse(args: &[String]) -> Result<Command, UsageError>;
pub fn root_usage() -> &'static str;
pub fn subcommand_usage(cmd: &str) -> String;
pub struct UsageError(pub String);
```

The same three routes as `ArgvDispatch.resolvedArguments`, in the same order
and on every OS: the basename `mootx01-botLink` prepends `botlink` (unless the
first argument already is `botlink`); with no arguments, the basename
`mootx01-proxy` gives `["proxy"]`; with no arguments and stdin not a terminal
(`rust/src/main.rs:21` passes `!stdin().is_terminal()`), the result is
`["serve"]`. The basename splits on `/` and `\`. A bare `mootx01` on a
terminal reaches `parse(&[])` (`rust/src/cli/resolve_argv0_dispatch.rs:51`), which returns
`Command::Help`: the root usage on stdout, exit 0 (`rust/src/main.rs:43-46`).
The Swift routing is macOS-only (SPEC § 5.1).

## § 4: Exit codes and version output

### § 4.1: Exit codes

Rust (`rust/src/exit.rs:1-13`):

```rust
pub mod exit {
    pub const OK: u8 = 0;       // success, including "Already up to date"
    pub const FAILURE: u8 = 1;  // operational failure
    pub const USAGE: u8 = 64;   // unknown subcommand, bad flag, missing argument
    pub const GATE_LIVENESS: u8 = 75;  // EX_TEMPFAIL: the gate liveness exit
}
```

Swift: swift-argument-parser's codes. `ExitCode.failure` (1) for operational
failure; a parse or `ValidationError` failure exits 64; explicit
`ExitCode(64)` in `UnlockCommand.swift:79` and `BotLinkWiring.swift:51`.

The resident hosts add 75 (`EX_TEMPFAIL`): the gate liveness exit (MOOTX01_CLI_SPEC
§ 5.2). Swift names it `ResidentLivenessExit.exitCode`, Rust `exit::GATE_LIVENESS`.

`upgrade` adds no exit code. A failed estate step, on any route, exits 1 in each port
that has the step (MOOTX01_CLI_SPEC § 5.3): Rust returns `exit::FAILURE` after printing
`upgrade estate step <step> failed: <cause>` on stderr, followed by
``. Run `mootx01 upgrade` to retry.`` except for an unsupported schema, a non-empty
file with no tables (not an estate), a private file another account owns and a private file on
a volume that keeps no access lists (both below); Swift throws the
typed failure out of the command, and swift-argument-parser prints `Error: ` and the same
frame on stderr and exits 1. A refusal both ports have renders the same cause text in
both; a thrown owner error is each port's own rendering (MOOTX01_CLI_SPEC § 5.3). A
refused key provision during the manifest refresh is not a step failure and does not
change the exit status. `mootx01 install` ends a failed Swift
flat-layout adoption with exit 1 and prints no `Error:` line.

`dream` adds no exit code. In Swift, a duty whose job stamp the HLC refuses (GeniusLocusKit
`counterExhausted`, R-295) ends the command with exit 1; the refusal covers every dream duty:
fact extraction, lattice score, subject backfill, chest re-bin, anomaly sweep, wing lexicon,
room topics and span encode. Swift throws `DreamDutyRefusal`
out of `run()` (`DreamDutyRefusal.swift`, `DreamDutyRefusal+PassUp.swift`, `DreamCommand+DreamStage.swift`), and
swift-argument-parser prints
`Error: mootx01 dream: <duty> duty refused: HLC counter exhausted: the clock cannot mint a later stamp`.
Rust exits `exit::FAILURE` for any `Err` from the AriaMcpKit dream runner
(`commands/dream_exit_code.rs`: estate open, the after-open manifest refresh, a closed estate,
coordinator lock, fact-extraction preference read, duty refusal, lattice scorer activation,
lattice-score duty).
The Rust dream refreshes `estate.json` once, in the runner's after-open step
(`run_one_dreaming_cycle_with_after_open`): after a successful open and before the REM cycles, and
never on an absent estate or a failed open. When it writes, it prints
`mootx01 dream: estate manifest refreshed (format <format>, schema <schema>)`. When it fails (a
failed write, or an existing manifest the catalog refuses), the run ends as `AfterOpen` and prints
`mootx01 dream fatal: estate open/wiring failed: <cause>`, then exits 1 with no REM step, as Swift
does. A failed estate open (`EstateOpen`) prints the same line and exits 1 the same way, as Swift's
open does (`DreamCommand.swift:186`).
A refusal in the runner's fact-extraction batch, lattice-score or duty pass ends the run after the due REM cycles and
prints `mootx01 dream: <duty> duty refused: HLC counter exhausted: the clock cannot mint a later stamp`
(`commands/dream_error_line.rs`); an `EstateNotOpen` from any stage (REM reader, fact-extraction
preference read, fact-extraction batch, lattice score, duty pass) prints
`mootx01 dream: ✗ <step> failed: estate <UUID> is not open in this kit — run `mootx01 dream` to retry`
with the step the runner names, and exits 1 with no later step run; any other `Err` (neither a refusal,
a closed estate, an `EstateOpen` nor an `AfterOpen`) prints `mootx01 dream: cycle error: <cause>`.
So a refusal of any dream duty ends the command with exit 1 in both ports. A Rust lattice scorer
activation failure or lattice-score enqueue or drain error other than a refusal or a closed estate
also ends the run with exit 1, printed as a cycle error; a closed estate there prints
`mootx01 dream: ✗ lattice score failed: <cause> — run `mootx01 dream` to retry` and exits 1. Any
other Rust fact-extraction error (neither a refusal nor a closed estate) is logged as
`mootx01 dream: fact extraction cycle failed: <cause>` and the run goes on
(AriaMcpKit `dream_runner/pay_model_batches.rs`); a closed estate in the batch prints the
closed-estate line with step `fact extraction cycle`, one in the preference read with step
`fact-extraction preference read`, and either exits 1 with no later step run. The runner logs any other duty-pass error
(subject backfill, span encode, chest re-bin, anomaly sweep, wing lexicon, room topics) as
`mootx01 dream: <duty> enqueue error: <cause>` (or `<duty> error: <cause>` for a drain), the cause
in Rust Debug form, and goes on. In Swift, any other duty or cycle error prints
`mootx01 dream warning: <step> error: <cause> — continuing`, and the pass goes on with exit 0;
an `estateNotOpen` (the estate is no longer open) prints
`mootx01 dream: ✗ <step> failed: <cause> — run `mootx01 dream` to retry` in its place, and the
command exits 1 with no later step run. Two Swift steps differ. Fact extraction: a `counterExhausted` from its enqueue or
drain is a refusal (exit 1); any other error, from activation, the enqueue, the drain or the
status read (a `counterExhausted` from activation or the status read included), prints
`mootx01 dream warning: fact extraction cycle failed: <cause>` and goes on, except
`estateNotOpen`, which prints
`mootx01 dream: ✗ fact extraction cycle failed: <cause> — run `mootx01 dream` to retry` and exits
1 with no later step run. A fact-extraction preference read that finds the estate not open prints
`mootx01 dream: ✗ fact-extraction preference read failed: <cause> — run `mootx01 dream` to retry`
and exits 1; any other failure of that read (a storage error) prints
`mootx01 dream fatal: fact-extraction preference read failed: <cause>` and exits 1. Neither
falls back to a default setting (`DreamCommand+PayModelBatches.swift`). Rust treats the read the
same way: a storage error is `FactExtractionPreferenceRead`, printed as a cycle error, exit 1. Lattice score: an
error other than a refusal in its enqueue or drain, activation errors included, is fatal
(exit 1, `Error: <cause>`), except `estateNotOpen`, which prints
`mootx01 dream: ✗ lattice score failed: <cause> — run `mootx01 dream` to retry` and exits 1 with
no `Error:` line. A closed estate at `preferred worker setup` prints
`mootx01 dream: ✗ preferred worker setup failed: <cause> — run `mootx01 dream` to retry` and
exits 1; any other error there ends the command with exit 1 and `Error: <cause>`. A closed
estate at `policy restore` prints
`mootx01 dream: ✗ policy restore failed: <cause> — run `mootx01 dream` to retry` and exits 1;
any other policy-load error prints
`mootx01 dream warning: policy restore failed: <cause> — using spec defaults`, and the cycles
run on spec defaults, a due REM-BETA excepted. Both ports run every REM cycle on one daemon,
with HNSW maintenance wired for REM-BETA's compact and generation reclaim. When the one policy
restore failed, a due REM-BETA is skipped and prints
`mootx01 dream warning: REM-BETA policy restore failed: <cause> — REM-BETA skipped`,
so REM-BETA never prunes on spec defaults, and the pass goes on.

`dream` and `drain` each build the estate's fact extractor once per run. While the estate's
`fact_extraction` preference is on and that build finds no extractor, each prints one notice on
stderr that no extractor is available, so signal 14 is inactive (ARIA_MCP_SPEC § 8.5.3); while it
is off, neither prints a fact-extraction notice. In Swift the line is
`mootx01 dream: fact extraction is on but no extractor is available, so signal 14 is inactive`
(`drain` prints the same with `drain`), from `NoFactExtractorNotice.swift`; `dream` logs it in
`DreamCommand.payModelBatches`, and `drain` in `DrainCommand.activateFactExtraction`, after `FactExtractorBuilder`'s own
reason line. Swift `drain` with no resolved executable, or no `mootai` beside it that the child launcher can start, builds the in-process Apple extractor when
Apple is selected (`FactExtractorBuilder.buildApple`) and builds nothing for NuExtract or any other selection; its notice
prints only while `fact_extraction` is on and no extractor was found. In Rust the line is AriaMcpKit's, from `configured_extraction_cycle`:
`AriaResident: <reason>; no extractor is available, so signal 14 is inactive`, the reason naming
the gate that found no extractor. Three gates print more than that. A rejected preferred-worker
configuration prints `mootx01: preferred worker configuration rejected: <error>` first, then the
notice. A poisoned coordinator lock prints one line that carries the notice. A failed read of the
extractor preference prints its reason line, then the notice. A notice prints only while the
switch is on (an unreadable master counts as on); a reason line prints whatever the switch says.

`drain` pays its row-debt duties in the order root-rebuild, span-encode, subject-backfill,
fact-extraction, chest-rebin, anomaly-sweep, wing-lexicon, room-topics, lattice-score, the same in
both ports (Swift `DrainSettleOrder.kinds`, Rust `DRAIN_SETTLE_ORDER`); Rust runs fact extraction as
its own cycle at that slot (`commands/drain/pay_settle_order.rs`). Each pass prints
`mootx01 drain: <duty> — <paid> paid, <remaining> remaining` per batch. After the basis retrain and
before its settled line, `drain` reads `merkle_rollup_pending` again (Swift `DrainRootsCheck.stillOwed`,
Rust `drain_roots_still_owed`); at `1` it pays root-rebuild once more, printing
`mootx01 drain: root-rebuild — <paid> paid, <remaining> remaining` per batch (or
`mootx01 drain warning: root-rebuild settle error: <cause> — continuing`), and reads the meta again.
A read that finds the estate closed counts as not owed; any other read failure counts as owed.

Both ports check once whether a `mootai` the child launcher can start sits beside the current executable: a regular file, symlinks followed, with any exec bit set; a directory or a file with no exec bit counts as absent
(`DrainMootAIAbsence.mootaiPresent`, `drain_mootai_absent_line`). With none, `drain` still runs,
reports no settle error for the lanes it cannot pay, and prints one stderr line:
`mootx01 drain: <cause>; [recall compression stays off, and ]<owed>`. The cause is
`no mootai beside the current executable`, or `could not resolve the current executable` when
the executable is not resolved. Neither port activates the lattice scorer or recall compression
then, since every LLMLingua export loads in the child (ADR 0155), so the
`recall compression stays off, and ` clause is always there. Status: Swift
(`DrainMootAIAbsence.line`, `DrainCommand+ModelLanes.swift`) still activates recall compression in
process only, and leaves the clause out when the in-process
w8a16 export activated (only the child-hosted fp16 export stays off). `<owed>` is
`the lattice-score and fact-extraction lanes stay owed` when NuExtract is selected (an
unreadable extractor preference counts as NuExtract), else `the lattice-score lane stays owed`
(the Apple extractor runs in process). Rust has no Apple runtime and activates neither recall
compression nor the lattice scorer with no `mootai`, so its line is always the long form
(`drain_mootai_absent_line.rs`). With `mootai` present, Rust `drain` activates recall compression
from the settings, then the lattice scorer; Swift activates the same two
(`RecallCompressionBuilder.activate`, `LatticeScorerBuilder.build`).

When a step finds the estate no longer open (GeniusLocusKit `estateNotOpen`), `drain` prints
`mootx01 drain: ✗ <step> failed: <cause> — run `mootx01 drain` to retry` and skips its
remaining estate steps. The steps are `subject rider` (Swift only: Rust `drain` has no subject
rider), `queueing unindexed drawers`, `encode queue wait`,
`duty reclaim`, `<duty> settle` (`fact-extraction settle` among them) and `basis retrain`. It
then prints its closing line as usual. Both ports do this at every step. In Rust, the queue call
inside `queueing unindexed drawers` (AriaMcpKit's `ReindexSweepError`, `drain_owed_sweep.rs`) and
the fact-extraction cycle (`FactExtractionCycleError`, run apart from the duty settle loop,
`drain_fact_settle_line.rs`; its step is `fact-extraction settle`) carry the not-open error typed,
so each prints the closed-estate line and the drain skips its remaining estate steps. Any other
failure there prints `mootx01 drain warning: queueing unindexed drawers failed: <cause> — continuing`
or `mootx01 drain warning: fact extraction settle error: <cause> — continuing`, and the drain goes
on to its next step.

`drain` refreshes `estate.json` after its open, as `dream` does. When the refresh writes, it prints
`mootx01 drain: estate manifest refreshed (format <format>, schema <schema>)`. When it fails, it
prints `mootx01 drain fatal: estate migration/wiring failed: <cause>`, closes the estate and exits 1
with no `duties settled` line, in both ports (Swift `DrainCommand+settle.swift:60,67`, Rust
`commands/drain/refresh_manifest.rs` and `commands/drain/manifest_refresh_line.rs`).

When `merkle_rollup_pending` still reads `1` after that second root-rebuild pass, `drain` closes the
estate, prints `mootx01 drain: roots still owed for <estate>` on stderr with no `duties settled`
line, and exits 1, in both ports (Swift `DrainCommand.swift:156-159`, Rust
`commands/drain/run_with.rs:219-223`).

Rust also has the Windows-only `owner-only-private-files` step (S-559 item 4, S-564,
S-568, S-570), so its failure is Rust's alone. The converging routes run it first, before
the install routine: the up-to-date path, `--converge-only` and the in-image fallback;
`--backfill-only` and a transient estate do not run it (`run_convergence`,
`commands/upgrade.rs:497-513`). Its targets are each of these that exists: the
tier-password hash file, each catalog estate's `db.key`, the install key backup folder and
its record files when `InstallKeyBackup::platform_default()` names a folder, and the
install key backup subkey `HKEY_CURRENT_USER\<subkey>` when `platform_default()` is the
registry form (as on Windows) and the subkey exists; the step never creates it (S-570). A
file reached through a link, a junction (in a middle folder too), a placeholder, a subst or mapped
drive or an 8.3 short name, or with more than one hard link, is refused at that path with nothing
changed, as `StepRefusal::Redirected` (`commands/upgrade/step_refusal.rs:31`, `:53-55`; S-587):
``upgrade estate step owner-only-private-files failed: refused: <path> is reached through a link, a junction, a placeholder, a subst or mapped drive or an 8.3 short name, or has more than one hard link, so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate is opened from its long-name path (not a subst or mapped drive or an 8.3 name), no link or junction is on the path, and the file has only one hard link: remove the extra link (for example a leftover .db.key.create-* file in the same folder from an interrupted key create) and keep the file itself.``
and exit 1; this refusal carries no `to retry` suffix, because a rerun from the same path reaches
the file the same way. A missing file is skipped. The step opens each file once
(`persistence_kit::OwnerOnlyTarget::open`) and uses that one opened handle from the check to the
write, so the file checked is the file restricted. A path that is not absolute, or has a `.` or
`..` segment, is refused before it is opened, as a file failure:
`<path>: owner-only access list: the path is not absolute or has a . or .. component`. Before it
changes anything, the step checks through each handle that the account owns the file and that
the file's volume keeps access lists, and reads the registry key's owner (the key is not
volume-checked). The install key backup folder is read lazily, up to `MAX_BACKUP_FOLDER_ENTRIES`
(1024) entries (`commands/backup_paths.rs:17`); a folder with more fails the step as
`<folder>: install key backup folder holds more than 1024 entries`. The limit leaves room for one
record per estate plus a few publish temps while capping what a folder someone filled can cost.
If any target belongs to another account than the one the upgrade runs as, it changes
nothing on any target, refuses with
``upgrade estate step owner-only-private-files failed: refused: <path> belongs to another account, not the one running this upgrade; nothing was changed. Run `mootx01 upgrade` as the account that owns the estate.``
and exits 1; this refusal carries no `to retry` suffix (S-568 item 1;
`StepRefusal::NotOwnedByRunner`, `commands/upgrade/step_refusal.rs:21`, `:47-49`). A file on a volume
that keeps no access lists (FAT, exFAT) is refused at that path, with nothing changed, as
`StepRefusal::VolumeKeepsNoAccessLists` (`commands/upgrade/step_refusal.rs:25`, `:50-52`):
``upgrade estate step owner-only-private-files failed: refused: <path> is on a volume that keeps no access lists (such as FAT or exFAT), so it cannot be made owner-only; nothing was changed. `mootx01 upgrade` cannot finish until the estate or file is moved to a volume that keeps access lists (NTFS or ReFS).``
and exit 1; this refusal carries no `to retry` suffix, because a rerun on the same volume cannot
clear it. Otherwise it writes
on each target the owner-only access list (S-568 item 2). On a file it writes the access list
only: EstateEncryption's `OwnerOnlyTarget::restrict` passes `DACL_SECURITY_INFORMATION |
PROTECTED_DACL_SECURITY_INFORMATION` and no owner, so the owner is neither set nor named. On the
registry key, PersistenceKit's `restrict_current_user_key_to_owner` (re-exported from EstateEncryption,
R-34) makes the key owner-only; the owner check before it, PersistenceKit's
`current_user_key_owned_by_current_user`, runs before any change. A target whose owner it cannot read, that it cannot open, or whose list it cannot set fails the step
with ``upgrade estate step owner-only-private-files failed: <path>: <error>. Run `mootx01 upgrade` to retry.``
and exit 1; a refused `platform_default()` fails it the same way, with its own text and
no path. On other systems the step is not compiled
(`restrict_private_files_on_this_platform`, `commands/upgrade_owner_only_private_files/restrict_private_files_on_this_platform.rs`;
`restrict_private_files`, `commands/restrict_private_files.rs:38`; the pass's error maps to the step cause in
`owner_only_pass_step_cause`, `commands/owner_only_pass_step_cause.rs:11`).

The mount commands, `db mount`, `db unmount` and `serve --mount`, exit 0, 1 or 64 only.
A whole-serve refusal in MOOTX01_CLI_SPEC § 5.17 exits 1; a skipped mount does not change the exit status. A missing value or argument exits 64.

`botlink` adds code 2 in both ports: the tool ran and returned
`isError: true` (`MootInstallerCore/BotLink+Ping.swift:32`;
`rust/src/commands/botlink.rs:9-14`). Its table: 0 result, 2 tool error,
1 transport, daemon or parse failure, 64 usage or a non-loopback `--http`.

### § 4.2: Version

| | Swift | Rust |
|---|---|---|
| Version | `Mootx01.currentVersion = "1.1.5"` (`MootMain.swift:23`) | `CURRENT_VERSION = env!("CARGO_PKG_VERSION")` (`current_version.rs:9`), 1.1.5 |
| Release date | `Mootx01.releaseDate = "2026-10-03"` (`MootMain.swift:26`) | `RELEASE_DATE = "2026-10-03"` (`release_date.rs:5`) |

`mootx01 --version` prints three lines in both ports (`MootMain.swift:34-42`;
`main.rs:32-40`):

```
1.1.5 (2026-10-03)
converter hydration <id> <converterVersion>
converter recall <id> <converterVersion>
```

The hydration converter is GeniusLocusKit's distillation converter; the recall
converter is the recall distillation converter of AriaMCP / `aria-mcp`.

## § 5: Daemon executables

### § 5.1: `mootx01-daemon` (`Sources/mootx01-daemon/main.swift`)

The composition root of the resident on macOS. It:

1. collects edition capability tokens: `FederationSyncCapabilities.token`
   (`"federation-sync"`) when `MootDaemonFederation` is compiled in, and
   `ProductDock.capabilityToken` (`"product-dock"`) when `MootProductDock` is
   compiled in (`main.swift:28-67`);
2. calls `DaemonShellMain.run(arguments:extraCapabilities:residentActivate:)`
   with `CommunityResidentMain.run` as `residentActivate`, passing
   `ProductDock.shared` as the first-party tool host and
   `DaemonSyncComposition.make` as the application service factory when those
   modules are present (`main.swift:31-62, 69-74`).

The daemon has no model mode of its own: its models run in the process's one
`mootai serve` child (§ 5.4).

The same source is the executable of the signed bundle the installer places
(`DaemonBundle` in `MootInstallerCore`: bundle `Mootx01DaemonProvider.app`,
executable `Mootx01DaemonProvider`, LaunchAgent label
`MootProductIdentity.Services.daemonProviderLaunchAgentLabel`, program argument
`resident`; see INSTALLER_INTERFACE).

### § 5.2: `DaemonShellMain` (`Sources/MootDaemonProvider/DaemonShellMain.swift:18`)

```swift
public enum DaemonShellMain {
    public enum ExitCode: Int32, Sendable {
        case success = 0, failure = 1, ineligible = 2, lockLost = 3, residentUnavailable = 4, usage = 64
    }
    public static func run(arguments: [String], extraCapabilities: [String] = [],
        residentActivate: (@Sendable () async -> (code: Int32, output: String))? = nil) async -> Int32
    public static func runCollecting(arguments: [String], extraCapabilities: [String] = [],
        residentActivate: (@Sendable () async -> (code: Int32, output: String))? = nil) async -> (code: Int32, output: String)
}
```

Modes (`DaemonShellMain+Dispatch.swift:8`); anything else, or extra arguments, is
usage (64) with the usage text:

| Mode | Output | Codes |
|---|---|---|
| `self-report` | `ProviderSelfReport.canonicalReport()` | 0 |
| `census` | one sorted-key JSON line: `mode`, `moduleDigest`, `candidates`, `siblings`, `canonicalObservable`, `disposition` (and `canonical`) | 0; 1 when encoding fails |
| `resident` | the injected loop's JSON (`clean-shutdown`, `startup-failed` with `reason`, or `gate-liveness-exit` with `reason`, the last written by the gate liveness exit just before the process ends); with no injection `{"mode":"resident","moduleDigest":…,"outcome":"resident-unavailable"}`. A frozen start (`MOOTX01_FROZEN=1`) gives `startup-failed` with the shared frozen+HTTP refusal line (`EstatePosture.frozenHTTPRefusalLine(host:)`, host `mootx01-daemon resident`) as `reason` (also on stderr) and exit 1, before anything binds or opens | 0, 1, 2, 3, 75; 4 with no injection or without the Security framework (75 is not in `DaemonShellMain.ExitCode`: the gate liveness exit ends the process itself) |
| `race --context <uuid> [--hold-ms <n ≤ 60000>]` | `outcome`: `lock-owner`, `lock-lost`, `ineligible-<reason>`, `readback-failed`, `judgment-failed`, `activation-failed` | 0, 3, 2, 1 |
| `owner-status` | `outcome`: `healthy`, `absent`, `unauthenticated`, `incompatible`, with `kind`, `preferredKind`, `verdict` as applicable | see `runOwnerStatus` (`DaemonShellMain+runOwnerStatus.swift:33`) |

`owner-status` is read by `ProviderOwnershipProbe` in `MootInstallerCore`
through `DaemonBundle.runReadOnlyMode`, because only the signed bundle holds the
App Group and Keychain entitlements.

### § 5.3: `mootx01-daemon-contract-host` (`Sources/mootx01-daemon-contract-host/main.swift`)

Single implicit mode, no arguments. Environment (read only here, and only in a
debug build):

| Variable | Meaning |
|---|---|
| `MOOT_CONTRACT_TEST_ESTATE_DIR` | required; scratch directory for the estate and the descriptor |
| `MOOT_CONTRACT_TEST_AUTH_ROOT_HEX` | required in a debug build; 64 hex characters, the 32-byte test root. A release build reads no variable and exits 1 |
| `MOOT_CONTRACT_TEST_HTTP_PORT` | optional; default `0` (the OS picks) |
| `MOOT_CONTRACT_TEST_GATE_LIVENESS_MARKER` | optional; a marker file path. When set in a debug build (checked before every other variable), the binary runs the gate-liveness probe (`Sources/mootx01-daemon-contract-host/GateLivenessProbe.swift`) instead of the contract host: it installs `ResidentLivenessExit` with the production effects and this marker on its own gate, stalls that gate past its bound so the exit runs, and the exit removes the marker and ends the process with 75 |

Exit 1 in a release build, at start and before reading any variable, with the
stderr line `mootx01-daemon-contract-host: a release build takes no root from
the environment; this contract-test host serves only from a debug build`
(`ContractHostRoot.resolve`). In a debug build, exit 1 on a missing or malformed
variable, a failed bind, a failed descriptor write or a failed composition; 0
after SIGTERM. Writes
`<dir>/daemon-descriptor.v2.json`, composes through
`CommunityResidentMain.makeCommunityDispatch` over a transient record and serves
under AriaMCP's debug-only `FirstPartyAuthServer(testRoot:)` entry (credential
generation 1). It builds its HTTP
server with `CommunityResidentMain.makeResidentServer` over an empty host roster,
so the first-party `mootx01/host/hosted-estates` method answers its sealed
"Hosted estates unavailable" error. It passes no manager lane gate and no
manager setup window opener, so it opens no manager lane and
`mootx01/manager/open-setup-window` answers -32601. Spawned by the test
harness `ContractDaemonHarness` (`Tests/MootCommunityContractSupport`).

### § 5.4: `mootai`, the model child

`mootai` (Swift `Sources/mootai/MootAIMain.swift`, calling
`MootAIProgram.MootAICommand`; Rust `src/bin/mootai.rs`) is specified in
MODELRUNTIMEKIT_SPEC (§ The model worker program, mootai; § The mootai child,
which names `MootAIProgram`). It is the only model child either port starts: a
product process (`mootx01` or the daemon) runs every hosted Core AI package and
the NuExtract Tiny, when one is installed or configured, in one `mootai serve`
child (MOOTX01_CLI_SPEC § 1; MODELRUNTIMEKIT_SPEC § The mootai child). Its host
serves FactExtractionKit's hosted packages and Tiny extraction operation,
LatticeLib's lattice classifier and both of LLMLingua's exports (ADR 0155).
Status: Swift's `mootai` serves LLMLingua's fp16 export only, and its w8a16
export loads in the product process. The Rust `mootai` usage
names `serve` and `bench`, their model flags, `--threads <n>` and the `--`
separator; the NuExtract engine options after `--` are read by
`fact_extraction_kit_providers::worker_command` (`bin/mootai.rs:51-54`).
Rust `mootai` also takes `--threads <n>` / `--threads=<n>` for both `serve`
and `bench` (`bin/mootai/parse.rs:20`, `bin/mootai/parse_bench_on.rs:28`; ONNX Runtime intra-op threads, default
75% of the cores at `:77-81`), which the Swift command does not. This is
defect D-16 (SPEC § 10.1), not an option-syntax difference: where an option
is declared, both ports follow SPEC § 5.22.

`mootai serve` in both ports also takes `--start-unit gpu|cpu`, the compute
unit its hosted models start on (Swift `MootAICommand.Hosting.startUnit`,
`Sources/MootAIProgram/MootAICommand+Hosting.swift:24`, handed to
`ModelHost.adoptStartUnit`; Rust `bin/mootai/parse.rs:22`, handed to
`ModelHost::adopt_start_unit` at `bin/mootai/host.rs:15`). Both ports refuse
any other value, `neural-engine` included: Swift's `validate()` throws
"--start-unit takes gpu or cpu, not <value>." and Rust's parse returns
"--start-unit takes gpu or cpu".

Rust `mootai serve` records `recall_compression.ort_library` from the product
configuration directory before it builds its host or answers a frame: `main`
(`bin/mootai.rs:94`) calls `record_onnx_runtime_then_serve`
(`src/bin/mootai/record_onnx_runtime_then_serve.rs`) with
`aria_mcp::runtime::configure_onnx_runtime_from_settings`, given `None`. The
child's ONNX models therefore need no `ORT_DYLIB_PATH`. With no setting nothing
is recorded, and a load with no `ORT_DYLIB_PATH` fails `NoLibraryPath`. The
child does not read per-estate settings (a transient estate's own
`config.json`). `mootai bench` records nothing. The Swift child runs Core AI and
loads no ONNX Runtime, so this has no Swift twin.

### § 5.5: The resident on Linux and Windows

There is no daemon executable in the Rust port. The resident is
`mootx01 serve --http <port|auto>` (or `MOOTX01_HTTP_PORT` in the service
unit) of the `mootx01` binary.

### § 5.6: The manager lane (Swift `Sources/MootCommunityDaemon/ManagerLane/`, Rust `rust/src/community/manager_lane/`)

Both ports (SPEC § 5.23). The lane serves moot-mgr on a second loopback port, apart
from 4242. The Swift resident `mootx01-daemon` starts it. The Rust module is the
Swift lane's twin; the Rust daemon starts it only when built with `amk-community-hook`
("Rust port", below). What follows describes both ports, with the Swift names; the Rust names, the
Rust-only setup-control port and the Rust file protection are in "Rust port".

**Port file.** `<configuration directory>/manager-lane.port`, where the Rust
port's `daemon.port` lives (`ManagerLaneListener.portFileName`; the Swift resident
writes no `daemon.port`). It holds the bound port as decimal digits and a
newline, for example `53127\n`. The daemon writes it atomically with mode 0600
after the bind on 127.0.0.1 and removes it on a clean stop or when the listener
fails. moot-mgr reads it to find the lane. The OS assigns the port; there is no
fixed port. The file survives a crash, so the port it names may be held by a
process that is not the daemon: moot-mgr trusts the lane only after the daemon's
server signature checks (below).

**Authentication: SCRAM-SHA-256** (RFC 5802, RFC 7677; S-527). The password
never crosses the lane, and the daemon proves itself before moot-mgr sends any
call.

- No channel binding: the GS2 header is `n,,`, so the channel-binding value `c=`
  is always `biws`.
- The username is fixed and empty: `n=`. RFC 5802's `saslname` grammar asks for
  at least one character, so a strict SCRAM library may refuse it; the lane
  departs from the RFC here on purpose (the lane has one owner).
- `Normalize(password)` is the password's Unicode NFC form, encoded as UTF-8:
  not SASLprep and not OpaqueString. moot-mgr's Swift and Rust clients both use
  this rule, on setup and on every connect; the daemon never sees the password.
- `SaltedPassword = PBKDF2-HMAC-SHA256(Normalize(password), salt, 600000, 32 bytes)`
  (`ManagerLaneKDF`); `ClientKey = HMAC(SaltedPassword, "Client Key")`;
  `StoredKey = SHA-256(ClientKey)`; `ServerKey = HMAC(SaltedPassword, "Server Key")`;
  proofs and signatures are RFC 5802 § 3's, over
  `AuthMessage = client-first-message-bare + "," + server-first-message + "," + client-final-message-without-proof`.
- The iteration count is fixed at 600,000 (`ManagerLaneKDF.productionIterations`)
  and the salt is 16 bytes. moot-mgr refuses a `server-first-message` whose `i=`
  is not exactly 600000, before it computes or sends a proof. That is stricter
  than S-527's "below the lane's own", and the lane has only the one count.
- Nonces: the client nonce is base64 of at least 18 random bytes; the daemon
  appends base64 of 18 random bytes of its own. Neither contains `,`.

**Verifier file.** `<configuration directory>/community-daemon/manager-lane-verifier.json` <!-- external -->
(`FileManagerLaneVerifierStore.fileName`), mode 0600, written atomically. It is
the JSON encoding of `ManagerLaneVerifier`: `algorithm` (`"scram-sha-256"`),
`iterations` (600000), `salt` (16 bytes), `storedKey` and `serverKey` (32 bytes
each), the byte fields base64. The daemon refuses to read a file larger than
4 KiB. It holds no password and no `SaltedPassword`, so reading it alone does
not let a process prove the password. It is still sensitive: `serverKey` lets
its reader sign as the daemon to moot-mgr, and `storedKey` together with one
observed exchange gives `ClientKey`, which passes the lane. Mode 0600 keeps it
from other users; a same-user process is the accepted residual attacker
(S-522 item 3, S-525 item 2).

**Session tokens.** A completed exchange returns a token: 32 random bytes,
base64url without padding. Every call after the exchange presents it as
`Authorization: Bearer <token>`. The daemon keeps only each token's SHA-256, in
memory, and compares in constant time. A token expires 30 minutes after its last
use and 12 hours after it was issued, whichever comes first. The daemon keeps at
most 8 live tokens and drops the oldest when a ninth is issued. A successful
setup (first set or reset) revokes every token. A daemon restart revokes every
token. An unknown or expired token answers 401 `token_invalid`; moot-mgr then
runs the exchange again.

**Connections** (`ManagerLaneListener`). At most 16 connections are served at
once. A connection accepted past that answers 503 `{"error":"busy"}` with
`Retry-After: 1` and is closed, before any byte of it is read. A request must
arrive whole, headers and body, within 15 seconds of the accept, and no single
read may wait more than 10 seconds. Headers cut off by either limit close the
connection unanswered; a body cut off by either is answered 413, and the
15-second cut shuts the socket first, so that 413 does not arrive. An answer
must be written whole within 15 seconds (the default) of the route producing it, and no single
write may wait longer; past that the socket is shut down and the connection
closed, freeing its slot. The route's own time counts against neither deadline.
A malformed request head also closes the connection unanswered, in both ports:
a CR or LF outside a CR LF pair, a header line that starts with SP or HTAB, or
a header name that is empty or holds a character outside the RFC 9110 token
set (SP or HTAB right before the colon among them): the Rust port in
`read_lane_request.rs`, the Swift port through LoopbackHTTP's `HTTPRequest.read`.
Both ports also close the connection unanswered on a
Content-Length that, after SP and HTAB are trimmed, is not 1*DIGIT within the
signed 64-bit range, or that is repeated with a different value (`005` and `5`
agree): the Rust port in `read_lane_request.rs` and `content_length.rs`, the
Swift port through LoopbackHTTP's `HTTPRequest.read`, which returns nil for
such a request. Both ports fold header names A-Z only.

**Routes** (`ManagerLaneRouter.route`). HTTP/1.1, one request per connection.
Every error answer is JSON `{"error":"<code>"}`. The router checks in this
order:

1. Any `Origin` header: 403 `forbidden_origin`.
2. A `Host` header that is present and not loopback: 421
   `misdirected_request`. Loopback is `127.0.0.1`, `localhost` (any ASCII case)
   or `[::1]`, optionally followed by `:` and a port of one to five digits
   valued 1 to 65535, after trimming spaces and tabs; an absent or blank `Host`
   passes. The grammar is ServingLib's `isLoopbackHost` (SERVINGLIB_SPEC § 4
   item 3).
3. A body over 1 MiB, or shorter than its `Content-Length`: 413
   `payload_too_large`.
4. `POST /manager/setup` (no token). The body is a JSON object with exactly the
   fields `code` (string), `salt` (base64 string), `iterations` (number),
   `storedKey` (base64 string) and `serverKey` (base64 string); anything else is
   400 `bad_request`. `iterations` other than 600000, a salt that is not 16
   bytes, or a key that is not 32 bytes is 400 `bad_verifier`. moot-mgr draws the
   salt at random and derives both keys from the new password itself; the
   password is never sent. A set answers 204 with no body, replaces any stored
   verifier and revokes every token.
5. `POST /manager/auth/start` (no token). Body `{"clientFirst":"n,,n=,r=<client nonce>"}`,
   exactly that field. Answer 200
   `{"exchange":"<id>","serverFirst":"r=<client nonce><server nonce>,s=<base64 salt>,i=600000"}`.
   `exchange` is base64url of 16 random bytes. An exchange is single use and
   lapses 30 seconds after `start`; the daemon keeps at most 16 open exchanges
   and drops the oldest.
6. `POST /manager/auth/finish` (no token). Body
   `{"exchange":"<id>","clientFinal":"c=biws,r=<client nonce><server nonce>,p=<base64 ClientProof>"}`,
   exactly those fields. On a valid proof, answer 200
   `{"serverFinal":"v=<base64 ServerSignature>","token":"<token>","expiresIn":1800}`;
   `expiresIn` is the seconds until the token's idle expiry.
   moot-mgr checks `v=` against the ServerSignature it computes before it uses
   the token or sends any call; if it does not match, moot-mgr drops the token
   and tells the user it could not verify the daemon. A finish ends its
   exchange whatever the outcome, except a 429 `throttled`, which leaves it open.
7. Every other request presents `Authorization: Bearer <token>`, checked
   before the path is routed.
8. `GET /api/lattice` and `GET /api/admin/estates` answer as
   `HTTPServer.latticeSnapshot` and `HTTPServer.adminEstatesSnapshot` do
   (ARIA_MCP_INTERFACE § 13.4), or 404 `not_found` with an empty roster. Any
   other `GET` path is 404 `not_found`.
9. `POST /mcp` takes one JSON-RPC request. A body that is not one is 400
   `bad_request`. A call outside `ManagerLaneScope` is 403 `not_in_scope`. A
   notification answers 202 with no body. Otherwise the JSON-RPC response,
   JSON-RPC errors included, answers 200. In Swift, a response that cannot be
   encoded is 503 `unavailable` (`ManagerLaneRouter.swift:116-120`); the Rust
   encoder cannot fail, so Rust has no 503 on this route. Any other `POST`
   path is 404 `not_found`.
10. Any other method: 405 `method_not_allowed`.

Refusals (`ManagerLaneRefusal`). "Counted" means the attempt counts against
SPEC § 5.23's failed-attempt throttle.

| Refusal | Status | `error` | Counted |
|---|---|---|---|
| Malformed `clientFirst` or `clientFinal` (wrong GS2 header, non-empty username, a nonce that does not extend the exchange's, `c=` other than `biws`) (`exchangeMalformed`) | 400 | `bad_request` | no |
| No verifier stored, on `auth/start` (`passwordNotSet`) | 401 | `password_not_set` | no |
| Unknown, used or lapsed exchange (`exchangeInvalid`) | 401 | `exchange_invalid` | no |
| Wrong client proof (`proofWrong`) | 401 | `unauthorized` | yes |
| No bearer token, or an empty one (`tokenMissing`) | 401 | `token_required` | no |
| Unknown, expired or revoked token (`tokenInvalid`) | 401 | `token_invalid` | no |
| No open setup window, or a wrong code (`noSetupWindow`, `setupCodeWrong`) | 403 | `setup_refused` | yes |
| Setup verifier out of form (`verifierMalformed`) | 400 | `bad_verifier` | no |
| Locked out (`throttled`), on `setup`, `auth/start` and `auth/finish` | 429 | `throttled`, with `Retry-After: <seconds>` (1 to 900) | no |
| Randomness unavailable (`unavailable`), or the verifier store failing | 503 | `unavailable` | no |

The daemon never sees the password, so the password rules are moot-mgr's: it
refuses a new password shorter than 12 characters before it derives the keys
(SPEC § 5.23).

On the Mac (Swift) the owner opens the setup window over 4242's first-party lane with
`mootx01/manager/open-setup-window`; its wire is ARIA_MCP_INTERFACE § 13.4,
"Manager setup window method". On Windows and Linux (Rust) the owner opens it with
`mootx01 manager-lane setup` (§ 2.3) over the setup-control port below. No setup
window opens over the lane itself, in either port.

**Rust port** (`apps/mootx01/rust/src/community/manager_lane/`; module doc
`community/manager_lane.rs:1-30`). One item per file. The gate, the routes, the
refusals, the limits and the scope are the Swift lane's twin, with the same wire:

- Port file `manager-lane.port` in the configuration directory, the bound port as
  digits and a newline (`ManagerLaneListener::PORT_FILE_NAME`,
  `manager_lane_listener.rs:67`; `port_file_text.rs:4-6`), written after the bind on
  the literal `127.0.0.1` (`manager_lane_listener_launch.rs:20-22`) and removed on `stop`
  (`manager_lane_listener.rs:146`), when the accept thread cannot be started
  (`manager_lane_listener_launch.rs:36-38`) or when the listener fails
  (`manager_lane_accept_thread.rs:52`). `stop` holds the `running` lock through the
  join and the removal, so a concurrent `start` waits and writes its port file after
  the removal (`manager_lane_listener.rs:138-147`).
- Connections: at most 16 at once (`MAXIMUM_CONNECTIONS`, `manager_lane_listener.rs:70`), then 503 `busy` with `Retry-After: 1`
  (`busy_response.rs:6-11`); 10 s per read (`serve_connection.rs:26`) and 15 s for the whole request, counted
  from the accept (`deadline_remaining.rs:9`; `hand_off_connection.rs` starts the clock); 15 s to write the
  answer, counted from the route producing it (`RESPONSE_WRITE_DEADLINE`, `with_response_write_deadline.rs:11`; `ManagerLaneListener::with_response_write_deadline`, `:17`, sets another before `start`); a 1 MiB body cap (`read_lane_request.rs:12`).
- Routes: `ManagerLaneRouter::route` (`manager_lane_router.rs:41-57`, paths `:24-27`),
  with the front checks of rules 1-3 in `front_refusal.rs:13-21`; refusals and their
  answers are `ManagerLaneRefusal` (`manager_lane_refusal.rs:8`) and
  `refusal_response.rs:8-27`, the table above.
- SCRAM-SHA-256 with 600,000 iterations (`production_iterations.rs:6`), a 16-byte salt
  and 32-byte keys (`manager_lane_verifier.rs:30-34`); exchange, nonce, token and
  limit constants as above (`manager_lane_gate.rs:33-50`); the throttle as SPEC § 5.23
  (`manager_lane_throttle.rs:6-26`); the setup window of 300 s, 10-character Crockford
  base32 codes and 5 wrong codes (`setup_window_seconds.rs:5`, `setup_code_length.rs:4`,
  `setup_code_alphabet.rs:5`, `setup_max_wrong_codes.rs:4`); the scope
  (`manager_lane_scope.rs:7-32`).
- Verifier file: the JSON of `ManagerLaneVerifier` in Swift's Codable keys
  (`manager_lane_verifier.rs:7-26`), refused above 4096 bytes
  (`file_verifier_store.rs:12-14`, `:38-50`). `FileVerifierStore::new` takes the file's
  path (`:27-31`); `ManagerLaneRun::start` gives it `FILE_NAME` (`:25`), which is
  `manager-lane-verifier.json`, in the community-daemon folder (`manager_lane_run.rs:47`). <!-- external -->

The gate's random bytes come from the operating system's generator through the
`getrandom` crate (`os_random_bytes.rs:3-12`). A failed draw returns no bytes, and the
gate refuses a short draw as `Unavailable` (503 `unavailable`); it never falls back to
weaker bytes.

*Files and their protection, per system (S-558).* Every file the Rust lane writes, the
two port files, the verifier file and the challenge file, goes through one writer,
`write_owner_only_atomically` (`write_owner_only_atomically.rs:19-44`): a uniquely
named temp file in the target's own folder, created new and owner-only from the start,
written, flushed to disk, then renamed over the target; the temp is removed on any
failure.

- Linux and macOS: the temp is created with mode 0600 given at creation
  (`core/create_owner_only.rs:16-26`) with `O_NOFOLLOW`, so a link at the temp path is
  refused, and the rename keeps it.
- Windows: the temp is created through PersistenceKit's `create_new_owner_only`
  (`core/create_owner_only.rs:33-35`) with a protected access list, inheritance off,
  holding one entry for the user the daemon runs as, given at creation and never applied
  later; the rename keeps it. The volume is checked before the create and after it. A
  volume that keeps no access lists (FAT, exFAT) fails as `Unsupported`, and any failed
  call fails the create: the write refuses, nothing is written, and the temp is removed
  if it was made. The temp's own create and the containing folder's open keep their
  OS code in the error: a missing containing folder carries 2 (`ERROR_FILE_NOT_FOUND`)
  and a missing folder above it carries 3 (`ERROR_PATH_NOT_FOUND`). Every other failure
  of the create, the volume refusal included, carries code 0. It sets no mode, and it
  does not rely on the folder's list.
- What the Windows list does not do: SYSTEM and members of Administrators still reach
  the files through their privileges, as root does on Unix; and it protects the files,
  not their folder, so a folder that other accounts can write is outside it.
- A refused write is a refusal to the caller. A challenge that cannot be written is
  `Unavailable`: the challenge route answers 503 `unavailable`
  (`setup_challenge.rs:56-67`), and `mootx01 manager-lane setup` prints `the daemon
  refused to issue a setup challenge (HTTP 503)`. A verifier that cannot be saved is
  `Unavailable`: `POST /manager/setup` answers 503 `unavailable`, and the window's code
  is used up (`set_verifier.rs:44-56`). On Windows, where an owner-only access list
  cannot be set (S-558 item 3), the challenge cannot be written, so no window opens, and
  the verifier cannot be saved, so none is stored. A port file that cannot be written
  fails `start`, and the listener is closed (`manager_lane_listener_launch.rs:22`); the
  daemon prints one stderr line and carries on (below).

*The setup-control port* (Rust only). The opener for Windows and Linux (S-547 item 4); `serve` starts it off the Mac only (S-547 item 6).
`setup_control_listener` (`setup_control_listener.rs:31-37`) is the lane's own listener
(`ManagerLaneListener::with_route`, `manager_lane_listener.rs:90-103`) answering through
`SetupControlRouter`, so it binds the literal `127.0.0.1` on an OS-assigned port, writes
its port to `manager-lane-setup.port` in the configuration directory
(`SETUP_CONTROL_PORT_FILE_NAME`, `setup_control_port_file_name.rs:3-6`) through the
writer above, and has the lane's limits: 16 connections then 503 `busy`, 10 s per read,
15 s per request, 1 MiB per body. It takes no token and issues none. Its router
(`setup_control_router.rs:47-98`) answers:

1. The lane's front checks first (`front_refusal`): any `Origin` 403
   `forbidden_origin`, a present non-loopback `Host` 421 `misdirected_request`, a
   truncated body 413 `payload_too_large`.
2. `POST /manager/setup-window/challenge` with an empty body (else 400 `bad_request`):
   writes a fresh challenge file and answers 204 with no body; the value is learned only
   by reading the file. 503 `unavailable` when the random draw is short or the write
   fails (`:65-74`).
3. `POST /manager/setup-window/open` with a body of exactly `{"challenge":"<string>"}`.
   The held challenge is consumed first, on every path. 400 `bad_request` for any other
   body; 403 `setup_refused` when no challenge is held, it lapsed, or the value differs;
   otherwise the gate opens its setup window, replacing any open one, and the answer is
   200 `{"code":"<code>"}`, or 503 `unavailable` on a short draw (`:76-98`;
   `open_setup_window.rs:11-24`).
4. Another method on either path: 405 `method_not_allowed`. Any other path, whatever
   its method: 404 `not_found` (`:57-62`).

Neither route touches the throttle. The code travels only in the open reply and is held
in the gate's memory only.

*The challenge* (`SetupChallenge`, `setup_challenge.rs`). The file is
`manager-lane-setup.challenge` in the community-daemon folder (`:32-34`), beside the <!-- external -->
verifier file. A challenge is 32 random bytes as base64url without padding (`:35-36`,
`:59-63`), held in memory beside its file. It lapses 10 seconds after it was created
(`:37-38`, `:81`). The first presentation consumes it, right or wrong, with a
constant-time compare, and unlinks the file by name, a malformed open body included
(`:69-84`; `setup_control_router.rs:84-87`). Building the challenge state removes a file
left by an earlier run (`:40-49`). A new challenge replaces the held one, and the old
value is dropped from memory before the new one is drawn, so a failed issue leaves no
value that would be accepted (`:51-67`).

Any local caller can reach the challenge route, so any local caller can make the
daemon replace a pending challenge. That cancels an owner's open that presents the
earlier value (403 `setup_refused`), and the owner runs the command again. It never
opens a window, because the new value is learned only by reading the owner-only file.
What remains is S-547 item 8's residual: on Windows and Linux any process running as
the daemon's user can read the file and open a window.

*Started by `serve`* (built with `amk-community-hook` only). The resident on-disk HTTP serve
is the only serve with a community handler, and it starts the lane over the runtime's
dispatcher: `serve.rs:625-651`, `start_served_manager_lane` (`commands/start_served_manager_lane.rs:34-54`)
and `ManagerLaneRun::start` (`manager_lane_run.rs:37-62`). The setup-control port starts off
the Mac only, because S-547 keeps the signed app as the Mac's only opener
(`setup_control_enabled.rs:8-10`). Both stop when the dispatcher's stop signal closes
(`start_served_manager_lane.rs:47-50`) and when `serve` returns (`serve.rs:648-651`); a
failure exit inside the runtime skips that stop, so the port files can be left behind, as
`daemon.port` can (the gate liveness exit removes `daemon.port`, not these).

- Backend: `DispatchManagerLaneBackend` (`dispatch_manager_lane_backend.rs:37`) over
  `AriaLaneDispatch` (`aria_lane_dispatch.rs`), one AriaMcpKit manager session per run, at
  `NO_GRANT`, opened with the serve's one `ManagerLaneCapability` (AriaMcpKit's
  `run_mounted_with` hands it to `on_dispatcher`). `route_rpc` checks the body with serving-lib's `JSONRPCRequest::decode`
  (`route_rpc.rs:9-14`) and encodes the backend's `JSONRPCResponse` and writes it as the 200 body (`:18-19`); the router is the one place a manager-lane reply is encoded. A request with no `id` field gets no
  reply (`dispatch_manager_lane_backend.rs:38`), so `/mcp` answers 202 (`route_rpc.rs:18`; S-563); a request whose `id` is
  `null` is answered. `mootx01/host/hosted-estates` is answered from the host listing; with a `params`
  key it is invalid-params, `Invalid hosted estates request`. The GET routes come from the
  dispatcher's read snapshots.
- Stderr, one line each: `manager lane unavailable: <error>` and
  `manager lane setup-control port unavailable: <error>` when a start fails
  (`manager_lane_run.rs:55`, `:93`, through `manager_lane_unavailable_line.rs`; the error is
  `ManagerLaneFileError(call: "<call>", code: <errno>)`, as Swift prints it);
  `manager lane: listener failed; lane down until the daemon restarts` and
  `manager lane setup-control port: listener failed; down until the daemon restarts` when a
  running listener fails (`manager_lane_accept_thread.rs:54`). The daemon carries on after
  a start failure, as Swift's `manager lane unavailable: <error>` does.
- Hosted estates in both ports: a call with no `id` gets no reply, params or not
  (Swift `ManagerLaneAriaBackend.swift:74`, Rust `dispatch_manager_lane_backend.rs:37`;
  S-563); a call with an `id`, `null` included, and a `params` key is invalid params,
  `Invalid hosted estates request`, in both. Difference from Swift: Swift answers an empty
  roster with an internal error; the Rust dispatcher always has the default host, so there
  is no empty-roster error.
- The hook-gated files, `community/manager_lane/aria_lane_dispatch.rs` and
  `commands/start_served_manager_lane.rs`, are compiled only with `amk-community-hook`,
  which is off by default; the crate's first moot-test set turns it on, so that set builds
  them, and the second leaves it off; neither has a test of its own.

## § 6: `MootDaemonProvider` public surface

Edition-neutral; linked by every edition. Signatures abbreviated to the
declaration line; files under `Sources/MootDaemonProvider/`.

### § 6.1: Orchestrator (`DaemonProvider.swift` and `DaemonProvider+*.swift`)

```swift
public struct ProviderActivation: Sendable, Equatable {        // :29
    public let eligibility: ProviderEligibility; public let rootProvenance: InstallationRoot.Provenance
    public let generations: ProviderGenerations; public let descriptor: FirstPartyDescriptor
    public let versionVector: ProviderVersionVector
}
public struct DaemonProviderConfiguration: Sendable, Equatable { // :57
    public init(instanceIdentifier: UUID, binaryVersion: String, capabilities: [String],
                proofContext: String? = nil, versionVector: ProviderVersionVector = .current)   // capabilities sorted
}
public actor DaemonProvider {                                    // :86
    public init(configuration: DaemonProviderConfiguration, readback: any EntitlementReadback,
                resolver: any ProviderRootResolving, keychain: any KeychainItemAuthority,
                estate: any EstateLifecycleAuthority, bind: any BindAuthority,
                sessions: any SessionRevocationAuthority, clock: @escaping ProviderClock,
                randomBytes: @escaping ProviderRandomness)
    public func activate() async throws -> ProviderActivation        // :136, SPEC § 5.4
    public func rotateCredential() async throws -> FirstPartyDescriptor   // :254
    public func shutdown() async throws -> DescriptorRemovalOutcome  // :304
}
```

### § 6.2: Authorities and errors (one file per symbol under `Sources/MootDaemonProvider/`)

```swift
public enum DaemonProviderError: Error, Equatable, Sendable    // :29
public enum GrantFault, MigrationFault, IneligibilityReason, HygieneViolation, KeychainFault,
            GenerationFault, PublishPrecondition, LeaseFault: String, Sendable, Equatable
public enum HandoverStep: Int, Sendable, Equatable, CaseIterable
public protocol ProductionCredentialAuthority                  // marker: refuses proof contexts
public typealias ProviderClock = @Sendable () -> UInt64
public typealias ProviderRandomness = @Sendable (_ byteCount: Int) -> [UInt8]
public struct EstateReadyProof { public init(estateIdentifier: UUID, schemaVersion: UInt64) }
public struct BindProof { public init(host: String, port: UInt16) }
public struct AuthenticatorReadiness { public init(capabilities: [String]) }
public protocol EstateLifecycleAuthority, InstallerAuthority, ProcessExitAuthority,
                SourceAuthenticationAuthority, SessionRevocationAuthority, BindAuthority,
                KeychainItemAuthority: Sendable
public enum KeychainReadResult, KeychainWriteStatus: Sendable, Equatable
```

### § 6.3: Eligibility, root, lock (`ProviderEligibility.swift`, `ProviderEligibilityJudge.swift`, `SecCodeEntitlementReadback.swift`, `ProviderLock.swift`, `InstallationRootAuthority.swift`, `InstallationRoot.swift`, `DataProtectionKeychainAuthority.swift`)

```swift
public struct SignedProcessIdentity { public enum SigningClass: String { /* unsigned, adHoc, developerID, appleDevelopment, appleDistribution */ } }
public protocol EntitlementReadback: Sendable
public struct SigningIdentityDescriptor: Sendable, Equatable
public struct ProviderEligibility: Sendable, Equatable          // constructed only by the judge
public enum ProviderEligibilityJudge {
    public static let requiredAppGroup: String                  // MootProductIdentity.Apple.appGroup
    public static let requiredKeychainGroupSuffix: String       // MootProductIdentity.Keychain.sharedAccessGroup
    public static func judge(_ identity: SignedProcessIdentity) throws -> ProviderEligibility
}
public struct SecCodeEntitlementReadback: EntitlementReadback  // macOS
public protocol ProviderRootResolving: Sendable
public struct AppGroupRootResolver: ProviderRootResolving
public enum ProviderLayoutContext: String { case production, proof }
public struct ProviderRootLayout: Sendable, Equatable {
    public static func resolve(resolver: any ProviderRootResolving, groupIdentifier: String,
                               proofContext: String? = nil) throws -> ProviderRootLayout
    // lockFile provider.lock, generationsFile generations.v1, leaseJournal lease-consumption.journal,
    // grantJournal grant-consumption.journal, migrationReceiptFile migration-receipt.v1.json,
    // descriptorFile daemon-descriptor.v2.json, migrationChallengeFile migration-challenge.v1.json,
    // migrationGrantFile migration-grant.v1.json, preferenceFile provider-preference.v1.json
}
public enum SecureFiles { ensureProviderDirectory, openValidated, openValidatedIfExists,
    streamingDigestHex, streamingCopyDigestHex, readAll, atomicReplace; static let streamChunkBytes = 262144 }
public final class ProviderLockHandle: @unchecked Sendable { public var proof: ProviderLockProof; public func release() }
public struct ProviderLockProof: Sendable { public var isLive: Bool; public var layoutContext: ProviderLayoutContext; public func validate() throws }
public enum ProviderLock { public static func acquire(at url: URL, context: ProviderLayoutContext = .proof) throws -> ProviderLockHandle }
public struct InstallationRoot { public enum Provenance: String { case existing, minted } }
public struct InstallationRootAuthority: Sendable {
    public init(keychain: any KeychainItemAuthority, eligibility: ProviderEligibility, randomBytes: @escaping ProviderRandomness)
    public func readRoot() throws -> [UInt8]?
    public func ensureRoot(lockProof: ProviderLockProof) throws -> InstallationRoot
}
public struct DataProtectionKeychainAuthority: KeychainItemAuthority, ProductionCredentialAuthority   // macOS
```

### § 6.4: Generations, descriptor, version vector

```swift
public struct ProviderGenerations: Sendable, Equatable {       // ProviderGenerations.swift:5
    public var credential, provider, descriptor: UInt64
    public static func wireEncode(_ value: UInt64) -> String   // decimal string
    public static func wireDecode(_ raw: String) -> UInt64?    // digits only, no leading zero
    public func bumpedCredential() throws -> Self; bumpedProvider(); bumpedDescriptor()
}
public struct GenerationStore: Sendable {                      // :68
    public static let formatIdentifier = "mootx01-provider-generations-v1"
    public func load() throws -> ProviderGenerations?
    public func initialize(lockProof: ProviderLockProof) throws -> ProviderGenerations   // (1, 1, 0)
    public func advance(to: ProviderGenerations, expecting: ProviderGenerations, lockProof: ProviderLockProof) throws -> ProviderGenerations
}
public enum DescriptorRemovalOutcome: String { case removedOwn = "removed-own", leftForeign = "left-foreign", absent }
public struct DescriptorPublisher: Sendable {                  // DescriptorPublisher.swift:28
    public static let authenticatedFirstPartyCapability = "authenticated-first-party"
    public static let fieldNames: Set<String>                  // 23 schema-3 keys
    public static func encode(_: FirstPartyDescriptor, vector: ProviderVersionVector) -> Data
    public static func decode(_: Data) -> (descriptor: FirstPartyDescriptor, vector: ProviderVersionVector)?
    public func publish(_: FirstPartyDescriptor, vector:, lockProof:, estateReady:, bind:, authenticator:) throws
    public func removeOwnDescriptor(instanceIdentifier: UUID, descriptorGeneration: UInt64) throws -> DescriptorRemovalOutcome
}
extension ProviderVersionVector {                              // ProviderVersionVector+Current.swift
    public static let current: ProviderVersionVector
    // generation 1, management 1-1, data plane 2-2, estate schema 1-1, no migration target, no capabilities
}
extension ProviderVersionVector {                              // ProviderVersionVector+Legacy.swift
    public static func isLegacyDescriptor(_ data: Data) -> Bool
}
public enum VersionVectorEvaluator { evaluate(...), evaluateLegacyCandidate(...) }
```

`ProviderVersionVector` and `VersionCompatibilityVerdict` are ServingLib's
(SERVINGLIB_SPEC § 4 item 6); MootDaemonProvider extends the vector with the
two members above. The self-report's `providerReleaseGeneration` reads
`ProviderVersionVector.current.providerReleaseGeneration`
(`ProviderSelfReport.swift`), and `DaemonProviderConfiguration`'s default
`versionVector` is `.current`.

### § 6.5: Preference, handover, migration

```swift
public let providerPreferenceDomain = "MOOTX01-PROVIDER-PREFERENCE-v1"   // providerPreferenceDomain.swift:10
public struct ProviderPreference { public static func preferenceKey(installationRoot:) -> [UInt8]
    public static let macTranscriptFields: [String]; macInput(); signing(installationRoot:); verifyMAC(installationRoot:); encoded(); decode(_:) }
public enum ProviderPreferenceObservation
public struct ProviderPreferenceStore { public init(fileURL: URL, installationRoot: [UInt8]); load(minimumExpectedGeneration:); write(_:) }
public struct HandoverLease { public static let leaseDomain = "MOOTX01-HANDOVER-LEASE-v1"; leaseKey(installationRoot:) … }
public struct LeaseConsumptionJournal; public struct LeaseAuthority { issue(...); consume(...) }
public enum HandoverFailureDisposition; public actor HandoverCoordinator
public struct MigrationChallenge { public static let challengeDomain = "MOOTX01-MIGRATION-CHALLENGE-v1" … }
public struct MigrationGrantEnvelope { public static let grantDomain = "MOOTX01-MIGRATION-GRANT-v1" … }
public struct MigrationGrantAuthority; public enum GrantResolutionPolicy, EscrowRules; public protocol KeyEscrowAuthority
public struct MigrationReceipt { public static let receiptDomain = "MOOTX01-MIGRATION-RECEIPT-v1" … }
public struct MigrationReceiptStore; public actor DefaultEstateMigrator; public struct SecureFileMigration
public enum MigrationStep, KeyTransition, MigrationOutcome, MigrationFailureDisposition
public protocol SourceEstateAccess, FileMigrationAuthority, MigrationReceiptPersisting
```

### § 6.6: Arbiter, census, self-report

```swift
public enum ProviderKind, AuthenticationObservation, ContractCompatibility, ProcessLiveness,
            RegistrationObservation, PortObservation, HandoverObservation, ConflictReason: String
public struct LockClaim, ArbiterObservation; public enum DescriptorObservation, ProviderArbiterState
public enum ProviderArbiter { public static func arbitrate(_: ArbiterObservation) -> ProviderArbiterState }
public enum EstateCandidateClass, EncryptionPosture, KeyReachability, ReceiptCoverage, MultipleEstatesReason: String
public struct CensusIdentity, CensusCandidateRecord, CensusObservation; public enum CensusDisposition
public enum DefaultEstateCensus { judge(_:); encryptionPosture(ofMainAt:); observeFileLevel(...) }
public enum ProductionRandomness { public static func secRandomBytes(_ count: Int) -> [UInt8] }
public enum ProviderSelfReport { digestInput(); moduleDigest(); canonicalReport() }
```

### § 6.7: Gate liveness exit (`ResidentLivenessExit.swift`, `ResidentLivenessExit+Configuration.swift`, `ResidentLivenessExit+Effects.swift`; Rust `rust/src/core/gate_liveness_exit.rs` and its `gate_liveness_exit/` files, `rust/src/commands/serve_gate_liveness_exit.rs`)

```swift
public enum ResidentLivenessExit {
    public static let exitCode: Int32                       // 75
    public struct Configuration: Sendable { public let host: String; public let markers: [URL]
        public init(host: String, markers: [URL]) }
    public struct Effects: Sendable {                        // handOff, log, writeReport, removeFile, terminate
        public init(handOff: @escaping @Sendable (@escaping @Sendable () -> Void) -> Void,
            log: @escaping @Sendable (String) -> Void, writeReport: @escaping @Sendable (String) -> Void,
            removeFile: @escaping @Sendable (URL) -> Void, terminate: @escaping @Sendable (Int32) -> Void)
        public static func live(detach: @escaping @Sendable (@escaping @Sendable () -> Void) -> Void,
            logLine: @escaping @Sendable (String) -> Void, writeStandardOutput: @escaping @Sendable (Data) throws -> Void,
            removeItem: @escaping @Sendable (URL) throws -> Void, exitProcess: @escaping @Sendable (Int32) -> Void) -> Effects
        public static let production: Effects }                // live(...) over the real thread, log, stdout, file manager, exit
    public static func reason(_ failure: GateLivenessFailure) -> String
    public static func lastExitReport(reason: String, moduleDigest: String) -> String
    public static func end(after failure: GateLivenessFailure, configuration: Configuration, effects: Effects)
    @discardableResult public static func install(_ configuration: Configuration) -> Bool  // registers a reporter carrying this config; AMK keeps the first per gate
    public static func withEffects<T>(_ effects: Effects, _ body: () async throws -> T) async rethrows -> T
    public static func withInstaller<T>(                     // test seam: binds the reporter installer for body's task tree
        _ installer: @escaping @Sendable (@escaping @Sendable (GateLivenessFailure) -> Void) -> Bool,
        _ body: () async throws -> T) async rethrows -> T
}
```

```rust
pub mod gate_liveness_exit {                                 // crate::core; GateLivenessFailure is serving-lib's (SERVINGLIB_SPEC § 4 item 4); AriaMcpKit's install_gate_liveness_reporter takes it
    pub fn reason(failure: &GateLivenessFailure) -> String
    pub fn last_exit_report(reason: &str, module_digest: &str) -> String
    #[derive(Clone, Debug, PartialEq)]
    pub struct Configuration { pub host: String, pub markers: Vec<PathBuf> }
    #[derive(Clone)]
    pub struct Effects { pub hand_off: Arc<dyn Fn(Box<dyn FnOnce() + Send>) + Send + Sync>,
        pub log: Arc<dyn Fn(&str) + Send + Sync>, pub write_report: Arc<dyn Fn(&str) + Send + Sync>,
        pub remove_file: Arc<dyn Fn(&Path) + Send + Sync>, pub terminate: Arc<dyn Fn(i32) + Send + Sync> }
    impl Effects {
        pub fn live(detach: impl Fn(Box<dyn FnOnce() + Send>) + Send + Sync + 'static,
            log_line: impl Fn(&str) + Send + Sync + 'static,
            write_standard_output: impl Fn(&[u8]) -> io::Result<()> + Send + Sync + 'static,
            remove_item: impl Fn(&Path) -> io::Result<()> + Send + Sync + 'static,
            exit_process: impl Fn(i32) + Send + Sync + 'static) -> Effects
        pub fn production() -> Effects }    // live(...) over a new thread, stderr and platform log, stdout, fs, exit
    pub fn end(failure: &GateLivenessFailure, configuration: &Configuration, effects: &Effects)
    pub fn install(configuration: Configuration) -> bool    // registers `report` carrying this config; the first install wins
    pub fn report(failure: GateLivenessFailure)             // the installed reporter: production effects; none installed, nothing
    pub fn report_with(failure: GateLivenessFailure, configuration: Configuration, effects: Effects)
    pub fn keep_marker(report: &MountSkipReport)   // the exit leaves this skipped mount's marker in place
}
```

Both resident hosts install it before serving: the serve at `ServeCommand.swift:681`,
the daemon from the `residentServe` closure, as its first statement
(`CommunityResidentMain+ResidentServer.swift:94`). Each install registers a reporter that
carries the configuration it was given; AriaMcpKit keeps the first reporter per
gate, so a later install does not change an installed reporter. On a gate
liveness report that reporter reads the current effects, hands off the
accept thread, logs the fatal line, writes the one-line JSON report to stdout
(mode `resident`, outcome `gate-liveness-exit`), removes the files its
`Configuration.markers` lists, and exits 75. The serve removes its `estate.pid`
when it wrote one (an on-disk serve) and each opened mount's marker; the daemon removes `manager-lane.port` in the
configuration directory. The exit does not remove the daemon's first-party
descriptor (published at `DaemonProvider+Activation.swift:80-81` and `DaemonProvider+CredentialRotation.swift:56`): only
`provider.shutdown()` removes it (`DaemonProvider+Shutdown.swift:7-17`), and only a
record whose instance and generation match (`DescriptorPublisher+Removal.swift:5-10`),
while the exit's `Configuration` carries only file URLs and skips that shutdown.
The restarted provider republishes the descriptor; clients trust it only through
its MAC and the authenticated handshake, never port liveness
(`DescriptorPublisher.swift:17-19`). A report write or a marker removal that fails is
logged to the unified log, and to stderr when stderr is open (the exit's writes
set SIGPIPE off for their descriptor, so a closed stderr or stdout throws rather
than killing the process), and the exit goes on; a marker already gone
is not logged. Behaviour is in MOOTX01_CLI_SPEC § 5.2.

Rust: the HTTP serve installs it before serving (`serve.rs:612-618`); a stdio serve has
no request gate. Its configuration is host `mootx01 serve` and markers `estate.pid` (an
on-disk serve only), each mount's marker in mount order, then `daemon.port`. The listed
mount markers are every mount handed to the runtime. `report_runtime_skipped_mount`
(`serve/report_runtime_skipped_mount.rs:12`) calls `core::gate_liveness_exit::keep_marker(report)` for each skipped
mount, so the exit removes only the opened mounts' markers, as Swift's does. The last-exit
report carries Swift's `ProviderSelfReport.moduleDigest()`, embedded at build time from
`rust/src/core/gate_liveness_exit/provider_module_digest.txt`, which the Swift test
`ProviderModuleDigestVectorTests` holds equal to it; production Rust has no port of the
digest's inputs. The fatal line goes to stderr and the platform log
(syslog on Linux, the Event Log on Windows, none on macOS). Rust binaries ignore SIGPIPE,
so a closed stdout or stderr gives EPIPE and the exit goes on. Under the off-by-default
`amk-community-hook` feature, the exit does not remove the manager lane's port files.

## § 7: `MootCommunityDaemon` public surface

Linked by every edition. Files under `Sources/MootCommunityDaemon/`.

```swift
public enum CommunityResidentMain {                              // CommunityResidentMain.swift:101
    public static let dispatcherServerName = "ARIA_MCP"
    public static func run(additionalCapabilities: [String] = [],
        firstPartyToolHost: (any FirstPartyToolHost)? = nil,
        firstPartyProvider: (any FirstPartyProvider)? = nil,
        applicationServiceFactory: (@Sendable (CommunityEstateHost, URL) async throws -> any FirstPartyApplicationService)? = nil
    ) async -> (code: Int32, output: String)
    public static func makeCommunityDispatch(host: CommunityEstateHost, layoutURL: URL,
        state: CommunityProviderState, firstPartyProvider: (any FirstPartyProvider)? = nil,
        obsidianWatcherPollSeconds: Int = 10, obsidianEstatePollSeconds: Int = 60,
        obsidianHealthCheckSeconds: Int = 30) async throws -> CommunityContractDispatch
    /// The resident configuration with the estate's model activations, whose models run in the process's
    /// `mootai` child beside `executableURL`; fact extraction looks for an installed NuExtract in `executableURL`'s install directory's share.
    public static func modelRuntimeConfiguration(host: CommunityEstateHost, settingsDirectory: URL,
        executableURL: URL) async throws -> AriaResident.ResidentConfig         // CommunityResidentMain+ModelRuntime.swift:18
    /// The resident's HTTP server over a host roster (`:599`). Public: the contract host is a separate module.
    /// `managerSetupWindowOpener` answers `mootx01/manager/open-setup-window`; nil leaves it -32601.
    public static func makeResidentServer(dispatcher: ARIA_MCPDispatcher, port: UInt16,
        firstPartyAuth: FirstPartyAuthServer, applicationService: (any FirstPartyApplicationService)?,
        estateHosts: [EstateHostStatus], estateKit: GeniusLocusKit?,
        managerSetupWindowOpener: (any ManagerSetupWindowOpener)? = nil) -> HTTPServer
    /// Internal (`:640`): the serve closure `runProduction` passes to `AriaResident.runResidentDaemon`.
    /// It receives the host roster and builds the server over it with `makeResidentServer`. With a gate it
    /// first starts the manager lane over the roster, passes the gate as the setup window opener, and stops
    /// the lane once the serve returns; nil means no manager lane.
    static func residentServe(dispatcher: ARIA_MCPDispatcher, port: UInt16,
        firstPartyAuth: FirstPartyAuthServer, applicationService: (any FirstPartyApplicationService)?,
        estateKit: GeniusLocusKit, listenFD: Int32,
        managerLaneGate: ManagerLaneGate? = nil) -> @Sendable ([EstateHostStatus]) async throws -> Void
}
public enum CommunityResidentError: Error { case estateOpenFailed(Error) }
public struct CommunityEstateUpgradeRequired: Error, Sendable, Equatable, CustomStringConvertible {
    public let found: EstateFormatVersion?; public let refusal: GLKMigrationCatalogError   // CommunityEstateUpgradeRequired.swift:4
}   // thrown by openEstate for GLK migrationRequired: found = the stamp read for cause formatStamp, nil for any other cause
public actor CommunityEstateHost: EstateLifecycleAuthority {    // CommunityEstateHost.swift:45
    public func handle() async throws -> EstateHandle
    public func residentStorage() async throws -> any Storage
    public nonisolated var databaseExists: Bool
    public func openEstate() async throws -> EstateReadyProof    // SPEC § 5.7
    public func stopWrites() async throws; drain(); checkpoint(); closeEstate()
}
public struct CommunityProviderState: Sendable                 // CommunityProviderState.swift:11
public struct CommunityContractDispatch: CommunityToolHandler  // :68
public enum CommunityContractConstants
public enum CommunityDaemonError: Error, Sendable, Equatable
public actor CommunityEstateLifecycleCoordinator, CommunityCaptureCoordinator, CommunityReviewCoordinator,
             CommunityObsidianCoordinator, CommunityTransferCoordinator, CommunityLANCoordinator,
             CommunitySourceEstateAccess
// CommunityLANCoordinator.swift, CommunityLANCoordinator+IOLimits.swift
public static let ioDeadlineSeconds = 15   // each LAN connection: read deadline from the accept, write deadline from the route returning
public init(layoutURL: URL, hasAuthority: Bool, bindAddress: String = "127.0.0.1", lanPort: UInt16 = 0,
            ioDeadlineSeconds: Int = CommunityLANCoordinator.ioDeadlineSeconds)
public enum CommunityReviewEngine

// CommunityCaptureCoordinator+CaptureChoices.swift:43, CommunityCaptureCoordinator+capture.swift:38
public func captureChoices(now: Date) async -> JSONValue
public func capture(arguments: CaptureArguments, now: Date) async -> JSONValue
```

The caller passes `now` for filing the drawer, including the seeded default inbox
in `captureChoices`. `CommunityContractDispatch` reads the instant at its dispatch edge.

`CommunitySourceEstateAccess` keyed opens: `openExclusive()` and
`verifyReadOnlyOpen(destination:)` refuse a keyed open whose cipher is not
active. After `PRAGMA key`, each open calls
`EstateEncryptionMigrator.requireCipherActive(_:schema:)`, which reads
`PRAGMA <schema>.cipher_status` and passes only when the result is exactly `1`.
Any other result throws `EstateEncryptionMigrator.MigrationError.cipherInactive(schema:)`
with `schema` set to the schema checked. If the `cipher_status` read itself
fails to prepare or step, the check throws
`EstateEncryptionMigrator.MigrationError.sqlite(step: "cipher status", detail:)`,
and the open passes that error through unchanged. Either way the refused open
closes its handle, and neither the estate file nor its sibling files change.

Both opens first pass through the SQLite initialisation gate. Swift opens the
estate with `SQLiteOpen.sqliteOpenV2` from `PersistenceKitSQLite`, and the gate
records SQLite's first initialisation in this process. When that recorded
initialisation failed, `openExclusive()` and `verifyReadOnlyOpen(destination:)`
throw `StorageError.sqliteInitializeFailed(rc:)` unchanged. It is not wrapped in
`CommunityDaemonError`. The open is refused before
any key or write, opens nothing and keeps no handle. Its Display text is
"SQLite failed to initialise in this process (rc=N); every open routed through
sqliteOpenV2 is refused until the process restarts, and nothing was opened".
Any other error thrown by `SQLiteOpen.sqliteOpenV2` arrives as
`StorageError.backendError(underlying:)`; a non-OK return code from the open is
handled locally as `CommunityDaemonError`.

Model types (value types only, one file per family): capture
(`CaptureSensitivity`, `CaptureDestination`, `CapturePolicy`,
`CaptureDefaultPolicy`, `CaptureChoices`, `CaptureArguments`,
`CaptureRefusedField`, `CaptureOutcome`); estate lifecycle (`EstateMetadata`,
`PersistedOperationState`, `EstateSummaryData`, `RecoveryChoiceData`,
`MigrationPlanData`); LAN (`LANAuthentication`, `LANStatus`, `LANPolicy`,
`LANStartOutcome`, `LANStopOutcome`, `LANEligibilityOutcome`); Obsidian
(`ObsidianStatus`, `ObsidianAuthorization`, `VaultSelectionOutcome`,
`ObsidianEnableOutcome`, `ObsidianDisableOutcome`, `ObsidianRetryOutcome`);
review (`ReviewKind`, `ReviewCompletionReceipt`, `ReviewMode`, `ReviewDashboard`,
`ReviewItem`, `ReviewSection`, `ReviewAction`, `DuplicateResolutionChoice`,
`DuplicateGroup`, `ReviewCompletionStatus`, `ReviewSession`,
`ReviewSessionOutcome`, `CommunityReviewUnlock`, `ReviewActionOutcome`,
`ReviewCompleteOutcome`); transfer (`TransferFormat`, `TransferCounts`,
`TransferPlan`, `CancellationStage`, `TransferJobState`, `TransferPlanOutcome`,
`SourceSelectionOutcome`, `ExportDestinationOutcome`, `ExportScope`,
`ExportScopesResult`, `TransferExecutionOutcome`, `JobStatusOutcome`,
`JobCancelOutcome`).

Manager lane (SPEC § 5.23; wire in § 5.6), files under
`Sources/MootCommunityDaemon/ManagerLane/`. `ManagerLaneAriaBackend` and the
`ManagerSetupWindowOpener` conformance build only against AriaMcpKit's
manager-lane surfaces (ARIA_MCP_INTERFACE § 13.4, "Manager lane surfaces"):
`ARIA_MCPDispatcher.managerLane(_:)`, `FirstPartyAuthServer.managerLaneCapability()`
(which issues the capability `managerLane(_:)` takes), the read builders,
`ManagerSetupWindowOpener` and `ManagerSetupCode`.

```swift
// ManagerLaneRefusal.swift, ManagerLaneServerFirst.swift, ManagerLaneServerFinal.swift and
// ManagerLaneGate.swift (the gate's methods are in ManagerLaneGate+Setup.swift, ManagerLaneGate+Exchange.swift, ManagerLaneGate+Token.swift)
public enum ManagerLaneRefusal: Error, Equatable, Sendable {
    case exchangeMalformed, passwordNotSet, exchangeInvalid, proofWrong
    case tokenMissing, tokenInvalid, noSetupWindow, setupCodeWrong, verifierMalformed
    case throttled(retryAfterSeconds: Int)        // the ceiling of the seconds left, at least 1
    case unavailable
}
public struct ManagerLaneServerFirst: Sendable, Equatable {
    public let exchange: String; public let serverFirst: String
}
public struct ManagerLaneServerFinal: Sendable, Equatable {
    public let serverFinal: String; public let token: String; public let expiresIn: Int
}
public actor ManagerLaneGate {
    public static let exchangeLifetimeSeconds: TimeInterval = 30
    public static let maximumOpenExchanges = 16
    public static let tokenIdleSeconds: TimeInterval = 1800
    public static let tokenLifetimeSeconds: TimeInterval = 43_200
    public static let maximumLiveTokens = 8
    public static let clientNonceMinimumBytes = 18
    public static let serverNonceBytes = 18
    public init(store: any ManagerLaneVerifierStore,
        iterations: Int = ManagerLaneKDF.productionIterations,      // the one count the lane accepts and advertises
        clock: @escaping @Sendable () -> Date = { Date() }, randomBytes: @escaping @Sendable (Int) -> [UInt8])
    public func openSetupWindow() throws -> String                   // replaces any open window
    public func setVerifier(code: String?, salt: Data, iterations: Int, storedKey: Data,
        serverKey: Data) async throws                                // revokes every token
    public func startExchange(clientFirst: String) async throws -> ManagerLaneServerFirst
    public func finishExchange(exchange: String, clientFinal: String) async throws -> ManagerLaneServerFinal
    public func authenticate(token: String?) throws                  // never throttled or counted
}

// ManagerLaneGate+ManagerSetupWindowOpener.swift
extension ManagerLaneGate: ManagerSetupWindowOpener {
    public func openManagerSetupWindow() async throws -> ManagerSetupCode   // wraps openSetupWindow()
}

// ManagerLaneVerifier.swift, ManagerLaneKDF.swift, ManagerLaneSCRAM.swift, ManagerLaneVerifierStore.swift,
// InMemoryManagerLaneVerifierStore.swift and FileManagerLaneVerifierStore.swift
public struct ManagerLaneVerifier: Codable, Sendable, Equatable {
    public let algorithm: String                  // "scram-sha-256"
    public let iterations: Int
    public let salt: Data                         // 16 bytes
    public let storedKey: Data                    // 32 bytes
    public let serverKey: Data                    // 32 bytes
    public init(algorithm: String, iterations: Int, salt: Data, storedKey: Data, serverKey: Data)
}
public enum ManagerLaneKDF {
    public static let algorithm = "scram-sha-256"
    public static let productionIterations = 600_000
    public static let saltByteCount = 16
    public static let keyByteCount = 32
    public static func derive(password: Data, salt: Data, iterations: Int,
        keyByteCount: Int = keyByteCount) -> Data?                   // PBKDF2-HMAC-SHA256; nil without CommonCrypto
    public static func normalize(_ password: String) -> Data       // Unicode NFC, UTF-8 (§ 5.6)
}
public enum ManagerLaneSCRAM {                     // each nil or false without CommonCrypto
    public static func hmacSHA256(key: Data, message: Data) -> Data?
    public static func sha256(_ data: Data) -> Data?
    public static func keys(saltedPassword: Data) -> (clientKey: Data, storedKey: Data, serverKey: Data)?
    public static func clientProof(clientKey: Data, storedKey: Data, authMessage: Data) -> Data?
    public static func verifyProof(_ proof: Data, storedKey: Data, authMessage: Data) -> Bool   // constant time
    public static func serverSignature(serverKey: Data, authMessage: Data) -> Data?
    public static func makeVerifier(password: String, salt: Data, iterations: Int) -> ManagerLaneVerifier?
}
public protocol ManagerLaneVerifierStore: Sendable {
    func load() async throws -> ManagerLaneVerifier?
    func save(_ verifier: ManagerLaneVerifier) async throws
}
public actor InMemoryManagerLaneVerifierStore: ManagerLaneVerifierStore {
    public init(_ initial: ManagerLaneVerifier? = nil)
}
public struct FileManagerLaneVerifierStore: ManagerLaneVerifierStore {
    public static let fileName = "manager-lane-verifier.json"
    public static let maximumFileBytes = 4096     // a larger file, or one that does not decode, makes load() throw
    public static func decodeVerifier(_ bytes: Data) throws -> ManagerLaneVerifier   // throws over maximumFileBytes or when not a verifier
    public init(directory: URL)
}

// ManagerLaneSetupPolicy.swift and ManagerLaneThrottle.swift
public enum ManagerLaneSetupPolicy {
    public static let windowSeconds: TimeInterval = 300
    public static let codeLength = 10
    public static let codeAlphabet = "0123456789ABCDEFGHJKMNPQRSTVWXYZ"
    public static let maxWrongCodes = 5
}
public struct ManagerLaneThrottle: Sendable, Equatable {
    public static let freeFailures = 5                    // the consecutive failure that starts the first lockout
    public static let initialLockoutSeconds: TimeInterval = 30
    public static let maxLockoutSeconds: TimeInterval = 900
    public init()
    public func retryAfter(now: Date) -> TimeInterval?
    public mutating func recordFailure(now: Date)
    public mutating func recordSuccess()
}

// ManagerLaneScope.swift
public enum ManagerLaneScope {
    public static let excludedCommunityTools: Set<String>    // moot_community_capture_choices, moot_community_capture
    public static let providerTools: Set<String>             // the six provider operations of SPEC § 5.23
    public static let getPaths: Set<String>                  // /api/lattice, /api/admin/estates
    public static func admits(_ request: JSONRPCRequest, isCommunityTool: (String) -> Bool) -> Bool
}

// ManagerLaneBackend.swift and ManagerLaneRouter.swift
public protocol ManagerLaneBackend: Sendable {
    func isCommunityTool(_ name: String) -> Bool
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse?   // nil for a notification
    func latticeResponse() async -> HTTPResponse
    func adminEstatesResponse() async -> HTTPResponse
}
public struct ManagerLaneRouter: Sendable {
    public static let setupPath = "/manager/setup"
    public static let authStartPath = "/manager/auth/start"
    public static let authFinishPath = "/manager/auth/finish"
    public static let rpcPath = "/mcp"
    public init(gate: ManagerLaneGate, backend: any ManagerLaneBackend)
    public func route(_ request: HTTPRequest) async -> HTTPResponse
}

// ManagerLaneListener.swift
public final class ManagerLaneListener: Sendable {
    public static let portFileName = "manager-lane.port"
    public static let maximumConnections = 16          // the next accepted connection answers 503 busy, unread
    public static let requestDeadlineSeconds = 15      // from the accept to the whole request
    public static let receiveTimeoutSeconds = 10       // the longest one read waits
    public static let responseWriteDeadlineSeconds = 15  // the init's default: from the answer being ready to its last byte written
    public init(router: ManagerLaneRouter, portFileDirectory: URL,
                responseWriteDeadlineSeconds: Int = ManagerLaneListener.responseWriteDeadlineSeconds)
    public func start() throws -> UInt16        // binds 127.0.0.1:0, writes the port file; returns the running port if started,
                                                // or binds anew if the last listener failed (its port file already removed)
    public func stop() async                    // stops the accept loop, removes the port file; idempotent
}

// ManagerLaneFileError.swift
public struct ManagerLaneFileError: Error, Equatable, Sendable {
    public let call: String                     // the failing system call
    public let code: Int32                      // its errno
}

// ManagerLaneAriaBackend.swift
public struct ManagerLaneAriaBackend: ManagerLaneBackend {
    public init(managerLane: ARIA_MCPDispatcher, estateKit: GeniusLocusKit, estateHosts: [EstateHostStatus])
}
```

`ManagerLaneAriaBackend` takes the dispatcher's `managerLane(_:)`, built from the
authenticator's one manager-lane capability when the lane starts (a refused
capability leaves the lane unstarted), and sends every admitted call through it except the
hosted-estates method, which it answers from `estateKit` and `estateHosts`: a call
with no id is a notification and gets no reply; a call with an id and params present
is -32602; an empty roster is -32603 "Hosted estates unavailable". The gate counts failures as SPEC § 5.23 gives, and
the router maps each `ManagerLaneRefusal` as § 5.6's table does.

## § 8: `MootDaemonFederation` public surface

**Pro/Enterprise only; absent from Community builds.** Files under
`Sources/MootDaemonFederation/`.

```swift
public enum FederationSyncCapabilities { public static let token: String = "federation-sync" }
public enum DaemonSyncComposition {
    public static func make(kit: GeniusLocusKit, handle: EstateHandle, storage: any Storage,
                            settingsDirectory: URL) throws -> DaemonSyncHTTPAdapter
}
public enum DaemonSyncRPC {   // "sync/configuration", "sync/enable", "sync/disable", "sync/now", "sync/zone-change", "sync/update-ceiling"
    public static let methods: Set<String>
}
public struct DaemonSyncDeployment: Codable, Sendable, Equatable {
    public init(containerIdentifier: String, zoneIdentifier: String, maxObjects: UInt64, maxBytes: UInt64, maximumSensitivityRaw: Int) throws
    public static func load(directory: URL) throws -> Self?
}
public enum DaemonSyncAdapterError: Error, Sendable
public actor DaemonSyncService {
    public init(storage: any Storage, syncEngineRegistration: (@Sendable (any SyncEngine, String) async throws -> Void)? = nil)
    public init(storage: any Storage, syncStorageComposition: (@Sendable (any Storage, SyncManifest) -> (any Storage, SyncManifest))?,
                syncEngineRegistration: (@Sendable (any SyncEngine, String) async throws -> Void)?)
    public func enable(request: SyncEnableRequest, manifest: SyncManifest, engine: any SyncEngine, now: Date) async throws
    public func disable(request: SyncDisableRequest) async throws
    public func push() async throws -> SyncReceipt; pull(); syncNow(request:)
    public func handleAPNsNudge(_: APNsZoneChangeNudge) async
    public func updateCeiling(_: SyncUpdateCeilingRequest) async throws
}
public enum DaemonSyncError: Error, Sendable, Equatable
public actor DaemonFederationService {
    public init(storage: any Storage, transport: (any LANRelayTransport)? = nil,
                sessionTokenFactory: @escaping @Sendable () -> String = { UUID().uuidString })
    public func startSession(request: FederationStartSessionRequest, manifest: SyncManifest, now: Date) async throws -> FederationStartSessionResponse
    public func endSession(request: FederationEndSessionRequest) async throws
    public func estateIdentity(now: Date) async throws -> FederationEstateIdentityResponse
    public func registerPairedPeer(request:now:) async throws; loadPairedPeers(); removePairedPeer(request:); reset(); push(); pull()
}
public enum DaemonFederationSessionState, DaemonFederationError
public final class FakeLANRelayLoopbackTransport: LANRelayTransport   // in-process loopback transport
```

Wire records (one file per record under `Sources/MootDaemonFederation/`; the strict-object check is `strictFederationObject.swift`, the ceiling `SyncCeiling.swift`), each with
`decode(_:) throws` and `encode() -> Data`: `FederationStartSessionRequest`,
`FederationStartSessionResponse`, `FederationEndSessionRequest`,
`FederationEstateIdentityResponse`, `FederationRegisterPairedPeerRequest`,
`PairedPeerRecord`, `FederationLoadPairedPeersResponse`,
`FederationRemovePairedPeerRequest`, `SyncCeiling`, `SyncEnableRequest`,
`SyncDisableRequest`, `SyncNowRequest`, `SyncPushRequest`, `SyncPullRequest`,
`SyncUpdateCeilingRequest`, `APNsZoneChangeNudge`, `SyncStatusResponse`; enums
`FederationPosture`, `SyncDirection`; bounds `FederationContractBounds`; errors
`FederationContractError`. Federation wire records are UTF-8 JSON text (the encoding rule of
ARIA_MCP_INTERFACE.md:202-207).

## § 9: `MootProductDock` public surface

**Pro/Enterprise only; absent from Community builds.** Files under
`Sources/MootProductDock/`.

```swift
public actor ProductDock: FirstPartyToolHost {
    public static let capabilityToken = "product-dock"
    public static let shared = ProductDock()
    public static let handshakeDeadlineSeconds: Double = 5
    public static let knownProductIDs: [String] = ["fulcrum"]
    public func start() async throws; public func stop() async
    public func isFirstPartyTool(_ name: String) async -> Bool
    public var firstPartyToolList: [ProjectedTool]
    public func dispatch(name: String, arguments: JSONValue) async throws -> JSONValue
}
public actor ProductDockRegistry {
    public static let blockedToolNamePrefixes: Set<String> = ["moot_"]
    public static let defaultPermittedTools: [String: Set<String>]
    public static let maxInFlight = 16, requestTimeoutSeconds = 30.0, maxResponseBytes = 1_048_576
    public func attach(attachment:channel:observeEOF:) async throws; shutdownAll(); removeAttachment(productID:)
    public func route(_: JSONRPCRequest) async -> JSONRPCResponse?; listedTools(); registeredToolNames()
}
public protocol DockChannelProtocol: AnyObject, Sendable
public final class LiveDockChannel: DockChannelProtocol { public init(fd: Int32); close(); startEOFWatcher(); forward(_:) }
public struct DockCredential { public init(token: String); generate(); matches(presented:) }
public struct DockCredentialStore { public init(fileURL: URL); groupStore(productID:); loadOrCreate(); ensureExists(); regenerate() }
public enum DockError: Error; public enum DockProtocol { public static let currentVersion: Int = 2 }
public enum ProductDockPaths { public static let socketSubpath = "ProductDock/dock.sock"; credentialSubpath(for:); socketPath(); credentialPath(for:) }
public struct ProductAttachment { public init(productID: String, version: Int, tools: [String]) }
public struct ValidatedProductID { public static let maximumLength = 64; public init?(_ candidate: String) }
```

## § 10: Swift and Rust concordance

| Surface | Swift | Rust |
|---|---|---|
| CLI entry | `MootEntry.main` → `Mootx01.main` (`MootEntry.swift:38-60`) | `main` (`main.rs:17-52`) |
| Parser | swift-argument-parser structs | `cli::parse`, `cli::Command` |
| Implicit routing | `ArgvDispatch.resolvedArguments` | `cli::resolve_argv0_dispatch` |
| Exit codes | ArgumentParser `ExitCode`, 0 / 1 / 64 | `exit::OK` / `FAILURE` / `USAGE` |
| Version | `Mootx01.currentVersion`, `releaseDate`, `versionOutput` | `CURRENT_VERSION`, `RELEASE_DATE`, `main.rs:32-40` |
| Resident | `mootx01-daemon resident` (macOS, signed bundle) and `mootx01 serve --http` | `mootx01 serve --http` |
| Resident marker | `ResidentMarker` (`MootInstallerCore`) | `core::resident_marker::ResidentMarker` |
| Owner-only private files (S-558, S-559, S-568, S-570) | none (the Swift port has no Windows build) | `core::create_owner_only::create_owner_only(&Path) -> io::Result<File>` (`core/create_owner_only.rs:16`, `:33`): Unix creates new (`create_new`) with `O_NOFOLLOW` and mode 0600; Windows is PersistenceKit's `create_new_owner_only` (EstateEncryption's helper, re-exported by PersistenceKit, R-34), which gives the file an access list naming only this user at creation and refuses a volume that keeps no access lists (FAT, exFAT) with `Unsupported`. Windows only, the HKEY_CURRENT_USER install-key-backup subkey, checked and restricted through PersistenceKit's re-exports of EstateEncryption's functions (R-34): `persistence_kit::current_user_key_owned_by_current_user(&str) -> io::Result<Option<bool>>` (called at `commands/upgrade_owner_only_private_files/restrict_private_files_on_this_platform.rs:43`), whether the owner of a key under HKEY_CURRENT_USER is the token user, `None` when the key does not exist; and `persistence_kit::restrict_current_user_key_to_owner(&str) -> io::Result<()>` (`:99`), which makes the key owner-only, on an existing key only, never created; the owner check runs before any change. A list that cannot be set is an error, never a fallback. Existing files go through `persistence_kit::OwnerOnlyTarget::open(&Path)` (`commands/upgrade_owner_only_private_files/restrict_private_files_on_this_platform.rs:37`), which opens the file once, and `OwnerOnlyTarget::restrict(self)` on that same value (`:93`); `OwnerOnlyTarget` and `OwnerOnlyTargetError` (`Missing`, `Redirected`, `NotOwnedByCurrentUser`, `NoAccessLists`, `Io`) are PersistenceKit's re-export (R-34). `commands::target_refusal::TargetRefusal` (`commands/target_refusal.rs:11`; `From<OwnerOnlyTargetError>` `:42`; `into_io_error` `:29`) maps them by type, never by text: `Missing` is skipped, `Redirected` is `OwnerOnlyPassError::Redirected { path }` (`commands/owner_only_pass_error.rs:17`; returned by `open_targets`, `commands/restrict_private_files.rs:77`), which `owner_only_pass_step_cause` (`commands/owner_only_pass_step_cause.rs:15`) maps to `StepRefusal::Redirected { path }` (`commands/upgrade/step_refusal.rs:31`; no retry advice), `NotOwned` is `StepRefusal::NotOwnedByRunner`, `NoAccessLists` is `StepRefusal::VolumeKeepsNoAccessLists` (no retry advice) and `Io` is a file failure; every phase-2 error is a file failure. `commands::backup_paths::MAX_BACKUP_FOLDER_ENTRIES: usize = 1024` (`commands/backup_paths.rs:17`) caps the backup folder listing read by `backup_paths` (`:32`). The tier-password hash file's writer `write_private` (`core/sensitivity_hashes/save.rs:48-72`) creates through `create_owner_only`. |
| Daemon quiesce | `ResidentDaemonQuiesce` (`MootInstallerCore`) | `with_resident_daemon_quiesced`, `hold_resident_daemon_quiesced` (`commands/upgrade/with_resident_daemon_quiesced.rs`, `commands/upgrade/hold_resident_daemon_quiesced.rs`) |
| Upgrade debt record (SPEC § 5.3, ssc-facts-backfill debt ledger) | `ConvergeDebtLedger` (`mootx01/Commands/ConvergeDebtLedger.swift`): `<estate>/upgrade-owed.json` = `{"owed":{"<step>":[items…]},"version":1}`; for `ssc-facts-backfill` the items are `facts-pass`, `keyword-reindex`, `basis-retrain`; removed when nothing is owed. Only a missing file owes nothing; any other read failure, or a record that is not version 1, is `ConvergeDebtLedger.Unreadable` (`upgrade-owed.json is unreadable: <reason>`). | Rust: `commands::converge_debt_ledger::ConvergeDebtLedger` (`commands/converge_debt_ledger.rs`): the same file, bytes and rules; the reason of an I/O failure is the OS text without std's ` (os error N)` suffix (`commands/os_error_text.rs`), so the line matches Swift's. `commands::ssc_facts_convergence::run` reads and records it. |
| Upgrade agent hold (SPEC § 5.3, agent hold) | `UpgradeAgentsHold` (`MootInstallerCore`): stop order daemon, bundle (when enabled), manager. Lines: `  ✓ daemon provider bundle stopped (<label>)` / `  ✗ daemon provider bundle would not stop (<label>)`; `  ✓ daemon provider bundle restarted (<label>)` / `  ✗ daemon provider bundle restart failed: <detail>`; `  ⚠ daemon provider bundle not restarted: <msg>` / `  ⚠ daemon provider bundle not restarted: its executable is missing`. | Rust: `commands::upgrade_agents_hold::UpgradeAgentsHold`, the daemon service only; lines `  ✓ resident daemon stopped (<label>)` / `  ✗ resident daemon would not stop (<label>)` |
| Matrix-records upgrade (module-internal test seam, no quiesce) | `UpgradeCommand.matrixRecordsUpgrade(configuration:identityKeyStore:now:) async throws -> [String]`, `@discardableResult` (`UpgradeCommand.swift:668-706`): the grant ids the 1.16 -> 1.17 hop could not convert (`GLKMigrationPreparation.grantUnreadableIDs`), empty when the hop did not run or every row converted. A new database (`EstateDatabaseClassifier.sqliteFile(at:)` mints a token before the storage opens, `:671-676`) gets `GLKMigrationCatalog.createCurrentLayout`; any other runs `prepare(offlineUpgrade: true)` (`:685-691`). Then it wires the GLK sub-stores at `now` (`wireGLKSubstores`, `:697`, stamping the composite ledger at `GeniusLocusKitSchema.version`), then closes. It closes the handle and storage on success and before rethrowing an error, a layout, prepare or wire error alike. `UpgradeCommand.grantReissueLines(_:) -> [String]` renders the report lines (`UpgradeCommand+grantReissueLines.swift:12-20`). | `matrix_records_upgrade_in(&Path, i64) -> Result<Vec<String>, String>` (`commands/upgrade/matrix_records_upgrade_in.rs:10`): the same ids from the offline chain report's `grant_unreadable_ids`, returned after dropping the registry. `grant_reissue_lines(&[String]) -> Vec<String>` renders the same text as Swift (`commands/upgrade/grant_reissue_lines.rs:7`). The production wrapper `run_matrix_records_upgrade` (`commands/upgrade/run_matrix_records_upgrade.rs:8`) labels the owner API's opaque error text with its provenance; it does not recover an underlying error type. |
| Audit chronology repair before schema open (internal test seam) | `UpgradeCommand.repairAuditChronologyBeforeSchemaOpen(storage:now:) async throws -> AuditChronologyRepairReport?` (`UpgradeCommand+repairAuditChronologyBeforeSchemaOpen.swift:9-13`): returns nil for a table-empty database; otherwise passes the supplied instant to PersistenceKit's explicit repair. | `pub(crate) repair_audit_chronology_before_schema_open(storage: &SqliteStorage, now_ms: i64) -> StorageResult<Option<AuditChronologyRepairReport>>` (`commands/upgrade/repair_audit_chronology_before_schema_open.rs:4`): the same classification and repair, with signed epoch milliseconds. |
| Schema step operation recorder (internal test seam) | `UpgradeCommand.SchemaStepOperation` (`auditRepair`, `schemaOpen`, `ladderReplay`, `basisMigrate`, `formatStamp`) and `@TaskLocal static var schemaStepRecorder: (@Sendable (SchemaStepOperation) -> Void)?` (`UpgradeCommand+SchemaStepRecorder.swift`): the schema step reports `auditRepair` after the repair returns a report and each other operation just before it runs; nil in production, where the step behaves the same. | `schema_step_recorder::SchemaStepOperation` (the same five operations) with `record` and the test-only `record_schema_steps<R>(impl FnOnce() -> R) -> (R, Vec<SchemaStepOperation>)` (`commands/upgrade_schema_step_recorder.rs`): `record` is a no-op outside tests and the `test-support` feature, and `record_schema_steps` is built only for them. |
| Schema step operation order (internal integration seam) | No separate seam: `UpgradeSchemaStepOrderTests.swift` sets the `@TaskLocal` recorder above. | `commands::upgrade::schema_step_operations(&EstateRecord, now_ms) -> (SchemaStepOutcome, Vec<SchemaStepOperation>)` (`commands/upgrade_schema_step_operations.rs`) and `SchemaStepOutcome { Done, UnsupportedSchema { found }, Other(String) }` (`commands/upgrade_schema_step_outcome.rs`), re-exported as `mootx01_cli::test_support::commands::…`, and `create_estate(&Path) -> Result<(), String>` in `mootx01_cli::test_support::schema_step_fixtures`; built only for tests and the `test-support` feature; read by `rust/tests/integration/upgrade_schema_step_order.rs`. |
| Upgrade manifest refresh key order and plaintext declaration repair (module-internal seam) | Static `UpgradeCommand.refreshManifest(estate:now:provideKey:removeManifest:) -> ManifestRefreshOutcome` (`UpgradeCommand+refreshManifest.swift:10-60`) takes a required `removeManifest: (EstateRecord) throws -> Void`. The outcome (`UpgradeCommand+ManifestRefreshOutcome.swift:8-17`) is `refreshed`, `unchanged`, `declarationRepairFailed(String)`, `declarationRemovalFailed(any Error)`, `insideInstallTree(EstateCatalogError)`, `keyProvisionFailed(any Error)` or `writeFailed(any Error)`. `insideInstallTree` is checked first: when the estate's database is absent or empty and `EstateCatalog.refuseInsideInstallTree(estate.directory)` refuses, the outcome carries the error (`UpgradeCommand+refreshManifest.swift:15-22`); the caller prints `  ✗ estate manifest not refreshed: <error>` and throws it (`UpgradeCommand+refreshManifest.swift:79-81`). Repair runs next, after the inside-tree check, when `needsPlaintextDeclarationRepair(estate:fileState:) -> Bool` (`UpgradeCommand+needsPlaintextDeclarationRepair.swift:22-29`) holds: SQLite, registered, database exactly absent (not empty), no legacy `no-encrypt` marker, and a readable manifest declaring plaintext below 1.19. A throwing remover retains its error; a returning remover is confirmed by lstat of this estate's `manifestURL`, where only `ENOENT` means removed (`UpgradeCommand+refreshManifest.swift:24-38`). A remaining file/link or unconfirmable removal fails the repair before any key request or manifest write; removal itself may already have changed `estate.json`, so this is no rollback promise. When a provider is supplied, an absent/empty registered SQLite estate needing encrypted posture gets its key before the manifest write; a nil provider skips provisioning. Failed provision writes no manifest. The private `refreshManifest(estate:provideKey:now:) throws -> Void` (`UpgradeCommand+refreshManifest.swift:101-125`) supplies `removeDeclarationThroughCatalog(_:)` (`UpgradeCommand+removeDeclarationThroughCatalog.swift:10`, `EstateCatalog.load().removeManifest(of:)`), which refuses with `recordMismatch` when the catalog snapshot it loads registers the name at another directory or backend (not atomic with the unlink); it prints the outcome, rethrows remover/write errors (a refusal included), and throws `StepRefusal.declarationRepairFailed` for an unconfirmed removal. A failed key provision is reported but is not a step failure (S-193 item 3, S-138). Every refresh route uses `performEstateStep(_:route:estate:home:provideKey:now:)` (`UpgradeCommand.swift:137-173`); route lists begin schema, matrix-records, legacy opt-out fold, refresh (`UpgradeCommand+EstateRoute.swift:17 .. UpgradeCommand.swift:98`). `runEstateSteps(_:perform:)` (`UpgradeCommand.swift:100-108`) wraps step failures and stops the sequence. The seams and source are not evidence of a live Keychain, download or child-process run; behavioral evidence boundaries are stated in SPEC § 5.19. | `refresh_manifest_with(record: &EstateRecord, now_ms: i64, remove_manifest: impl FnOnce(&EstateRecord) -> Result<(), StepCause>, resolve_backup: impl FnOnce() -> Result<InstallKeyBackup, StepCause>) -> StepResult` (`commands/upgrade/refresh_manifest_with.rs:22`), where `StepResult = Result<(), StepCause>` (`commands/upgrade/step_result.rs:3`). The same six-clause repair predicate is `plaintext_declaration_needs_repair` (`commands/upgrade/plaintext_declaration_needs_repair.rs:22`); removal is confirmed by `declaration_removed(&EstateRecord) -> StepResult` (`commands/upgrade/declaration_removed.rs:12`), using `symlink_metadata`: only NotFound succeeds, any file/link is a CLI refusal, and another lstat error retains its `io::Error` plus diagnostic context. An absent or empty database is refused first by the inside-tree check (`refresh_manifest_with.rs:12-16`): it prints `  ✗ estate manifest not refreshed: <error>` and returns `StepCause::owner_display(e)`. Repair failure prints the estate/directory line, returns its cause and writes nothing further; it does not undo a removal. Key provision precedes an encrypted manifest write for an absent/empty registered SQLite estate; failed provision prints its diagnostic, writes no manifest and returns `Ok(())` (S-193 item 3, S-138). A manifest write error prints its diagnostic and returns the owner cause. `refresh_manifest(&EstateRecord, i64) -> StepResult` (`commands/upgrade/refresh_manifest.rs:16`) supplies `remove_declaration_through_catalog` (`commands/upgrade/remove_declaration_through_catalog.rs:7`; `EstateCatalog::load()`, then `remove_manifest(record)`), whose `RecordMismatch` refusal is the step's owner cause, and the platform backup resolver. `execute_estate_step` dispatches the refresh (`commands/upgrade.rs:567`), and `run_estate_route` (`commands/upgrade.rs:533-564`) propagates its cause as the typed estate-step failure, stopping later steps. Nothing to do succeeds. |
| Estate step failure (typed; internal to the CLI, not public surface) | `UpgradeCommand.EstateStep` (`UpgradeCommand.swift:65` .. `UpgradeCommand+EstateStep.swift:33`), `UpgradeCommand.StepRefusal` (`UpgradeCommand+EstateStep.swift:35 .. UpgradeCommand+StepRefusal.swift:49`), `UpgradeCommand.EstateStepCause` (`UpgradeCommand+EstateStepCause.swift:7-10`), `UpgradeCommand.UpgradeFailure.estateStep(_:cause:)` (`UpgradeCommand+EstateStepCause.swift:13 .. UpgradeCommand+UpgradeFailure.swift:31`). The cause is `.thrown(any Error)` retaining the error value for downcasts, or `.refused(StepRefusal)`; `runEstateSteps` preserves an existing `UpgradeFailure` rather than wrapping it again (`UpgradeCommand.swift:100-108`). | `EstateStep` (`commands/upgrade/estate_step.rs:2-15`), `StepCause` (`commands/upgrade/step_cause.rs:11-25`) with `Owner`, `OwnerText` and `Refused`, `StepRefusal` (`commands/upgrade/step_refusal.rs:6-33`) with `NotOwnedByRunner { path }` (`step_refusal.rs:21`), `VolumeKeepsNoAccessLists { path }` (`step_refusal.rs:25`) and `Redirected { path }` (`step_refusal.rs:31`), `UpgradeFailure::EstateStep { step, cause }` (`commands/upgrade/upgrade_failure.rs:4-14`). `Owner` keeps the owner value plus its Display or Debug rendering (`owner_display`, `owner_debug`, `commands/upgrade/step_cause.rs:29-37`); `OwnerCause::as_any` is available only under `cfg(test)` (`commands/upgrade/owner_cause.rs:9-14`). `OwnerText` labels an opaque owner `String` or `&'static str` with its provenance and claims no recovered type (`commands/upgrade/step_cause.rs:23`, `:66-74`). `EstateStep` also has `OwnerOnlyPrivateFiles` (`owner-only-private-files`, Windows only), which no route array holds: `run_convergence` runs it before the install routine (`commands/upgrade.rs:501-506`), and `execute_estate_step` refuses it closed (`commands/upgrade.rs:593`). |
| Live-resident probe | `ServeCommand.liveResident`, `residentReachable` (`ServeCommand+LiveResident.swift:33`, `:42`) | `serve::live_resident`, `core::daemon_client::alive` (`serve/live_resident.rs:12`; `core/daemon_client/alive.rs:7`) |
| Port hunt | `ServePortHunt.hunt` | `serve::hunt`, `HUNT_RANGE = 100`, `DEFAULT_PORT = 4242` (`serve.rs:72-75`) |
| Residency posture | `ServeResidency` (`MootEstateOpen/ServeResidency.swift`) | `serve::ServeResidency` (`serve/serve_residency.rs:13`) |
| Mounted estates, the mount set (`serve --mount`, recorded mounts) | `ServeMounts.names` (`mootx01/Commands/ServeMounts.swift:88`) | `serve::serve_mount_names` (`commands/serve/serve_mount_names.rs:12`) |
| Serve of the active estate (recorded mounts apply; SPEC § 5.17) | `ServeMounts.servesActiveEstate` (`mootx01/Commands/ServeMounts+ServesActiveEstate.swift`) | `commands::serves_active_estate::serves_active_estate` (`commands/serves_active_estate.rs`) |
| Mount and unmount (`db mount`, `db unmount`) | `DbMountCommand`, `DbUnmountCommand` (`mootx01/Commands/DbMountCommand.swift:16`, `DbUnmountCommand.swift:16`) | `commands::db::mount`, `commands::db::unmount` (`commands/db/mount.rs:7`, `commands/db/unmount.rs:6`) |
| Estate deletion (`db delete`, SPEC § 5.14; R-217 items 4-6; R-219 item 7) | `DbDeleteCommand.performDelete` (`DbDeleteCommand+performDelete.swift:75-173`): `readEstateID: (EstateRecord) async throws -> UUID`, `disposeIdentityKey: (UUID) throws -> Void`, `warn: (String) throws -> Void` defaulting to stderr; `removeEntry: (URL) throws -> Void` is a defaulted seam for each entry; `liveResident: (URL) -> ResidentMarker?` is a defaulted seam for the marker probe, defaulting to `ServeCommand.liveResident(pidURL:)`; `disposeKey: (URL) -> [any Error]`; `report: (String) -> Void` defaults to `print` for stdout lines. After the eight checks (MOOTX01_CLI_SPEC § 5.14), reads the UUID through non-federating `readEstateID(of:identityKeyStore:)` (`DbDeleteCommand+readEstateID.swift:18-53`) without identity-store contact, then disposes of the Keychain identity key through `GeniusLocusKit.disposeEstateIdentityKey(forEstateID:store:)` before removing entries. An unreadable UUID warns and skips that disposal; a missing item succeeds; a disposal error keeps the estate's files, db key, directory and record. The default warning sink throws when `fputs` returns `EOF`, displaying the captured `errno` through `strerror`. In both ports, a warning-write failure refuses before any removal with exactly `could not report that the identity of estate '<name>' could not be read: <cause>`; the estate's files, db key, directory and record stay intact. `<cause>` is each port's own write-error display. Then entries, the re-list (`refuseUnlessKeyDirectoryIsEmpty`, `EstateDirectoryRemoval.swift:63-95`), the Keychain db key, the emptied directory and the record. Warning-write and disposal errors throw `DbFailure` (`DbFailure.swift:5-12`); ArgumentParser prints its message after `Error: ` with no usage text and exits 1. The directory guard `refuseUnlessEstateDirectory` (`EstateDirectoryRemoval.swift:18-32`) refuses every inspection error, a missing directory included, with one text: `cannot delete estate '<name>': could not inspect '<dir>': <cause>; nothing was removed` (SPEC § 5.14). The unknown-name, `default`, active and mounted refusals (`refuseUndeletable`, `DbDeleteCommand+refuseUndeletable.swift:12-26`, called at `DbCommand.swift:207` and `DbDeleteCommand+performDelete.swift:94`) run before owner authentication, as the first four checks of MOOTX01_CLI_SPEC § 5.14; the mounted refusal's text is ``'<name>' is mounted; run `mootx01 db unmount <name>` first.``. The live-resident refusal, `cannot delete estate '<name>': mootx01 process <pid> is serving it; stop that process and rerun; nothing was removed`, runs after the guard and `verifyFilesStayInside` (`DbDeleteCommand+performDelete.swift:126-129`) and before the UUID read. All five throw `DbRefusal` (`DbRefusal.swift:5-12`), which ArgumentParser prints after `Error: ` with no usage text; all five exit 1, and Rust prints each bare and exits 1. Both ports print `Estate '<name>' deleted.` on success. A catalog failure after the directory is removed leaves no directory, so a rerun refuses at `could not inspect`. | `commands::db::delete` (`commands/db/delete.rs:16-114`): `identity_folder: &Path`, `now_millis: i64`, `report: &mut dyn Write` for `Aborted.` and the success line, `warn: &mut dyn Write` for the unreadable-UUID warning (production stderr). The live-resident probe is `serve::live_resident` (`commands/serve/live_resident.rs:12-14`) in production; under `#[cfg(test)]` it is the seam `create_cleanup_hooks::Guard::with_live_resident` (`db/create_cleanup_hooks/guard.rs:24`). `read_estate_id_for_delete(record: &EstateRecord, backup: &InstallKeyBackup, now_millis: i64) -> Result<Uuid, String>` (`db/read_estate_id_for_delete.rs:7-37`) reads through a non-federating GeniusLocusKit open without identity-store contact. Identity-key disposal through `EstateCoordinator::dispose_estate_identity_key(estate_id, identity_folder)` goes first; a missing file succeeds; a disposal error keeps the estate's files, db key, directory and record. An unreadable UUID warns and skips that disposal; a warning-write failure refuses before removal. Then `remove_estate_files_then_key` (`db/remove_estate_files_then_key.rs:18-53`) removes entries, re-lists the key directory, removes the db key and backup record, then the emptied directory; `delete` removes the record last. Helper failures retain the record for retry. The emptied directory is the db-key rerun marker in both ports; identity-key disposal goes first so a rerun after its failure can still read the UUID from the intact database. A catalog failure after the directory is removed leaves no directory, so a rerun refuses at `could not inspect`. |
| Mount open, one host per mount | `EstateMount`, `runResidentDaemon(mounts:)` (`mootx01/Commands/ServeCommand.swift`) | `aria_mcp::runtime::run_mounted` (`run_mounted_with` with `amk-community-hook`), `EstateMountSpec`, `EstatePidMarker` (`commands/serve.rs:587-651`) |
| Mount checks, open and skip-and-report (SPEC § 5.17) | `ServeMounts.plan` and `checkMounted` (`mootx01/Commands/ServeMounts+Plan.swift:52`, `ServeMounts+Checks.swift:82`) before the served estate opens; `ServeMounts.preparePostures` (`ServeMounts+Prepare.swift:26`), then `ServeMounts.openAll` and `open` (`ServeMounts+OpenAll.swift:43`, `:111`) after it. `openAll` skips, before the mount's open, a mount that repeats an estate this process holds (`ServeMounts.HeldEstates`, `ServeMounts+HeldEstates.swift:18`, and its `repeatReason`, `:70`): the served estate or a mount opened earlier; a mount whose open failed is not held. When the mount's directory, resolved through symbolic links, is a held directory, the reason is `the estate directory <dir> is already served; an estate is served once`; otherwise, when its database file is a held one by resolved path or by device and inode (a symlinked or hard-linked file), it is `the estate file <file> is already served; an estate is served once`. `<dir>` and `<file>` are the mount's own paths as its record names them. A byte copy (the same estate UUID in other files) is still refused at kit.open, with `estate <uuid> is already served; an estate is served once` (`ServeMounts.openFailureReason`, `ServeMounts+SkipReport.swift:99`). Each mount's format-stamp check is in `openStorageAndWire` (`ServeMounts+OpenStorageAndWire.swift:23`); skipped lines go through `ServeMounts.reportSkipped` (`ServeMounts+SkipReport.swift:46`) and `reportRuntimeSkipped` (`:58`) | `commands/serve.rs` `run` (`:261`): the pre-checks, the posture pass that resolves every mount's posture in set order before the first open (`mount_estates` loop, `:492-507`, through `runtime_estate_for_record`), `report_skipped_mount` (`:921`), `mount_provenance` (`:834`) and `install_mount_skip_reporter` (`:742`); AriaMcpKit `run_mounted_with` (`packages/kits/AriaMcpKit/rust/src/runtime/run_mounted_with.rs:101`, called by `run_mounted` at `runtime/run_mounted.rs:17`) skips a mount on its own repeat (`:234-242`, with the same directory and file texts as Swift's, built at `runtime/served_repeat.rs:25-26` and `:34`) or open failure (`:243-251`), and `report_runtime_skipped_mount` (`serve/report_runtime_skipped_mount.rs:12`) writes the platform-log copy and keeps the skipped mount's marker for the gate liveness exit (`core::gate_liveness_exit::keep_marker`, § 6.7); SPEC § 10.1 D-19 |
| Skip-report redaction (internal; S-275, SPEC § 5.17) | `ServeMounts.publicLogText` (`Core/PlatformLog/ServeMounts+PublicLogText.swift:25-41`) globally deduplicates nonempty literal and `String.debugDescription` path forms, replaces longest first, then runs the unchanged word pass. A whole quoted Debug field becomes unquoted `[private-path]`; stderr and the private copy stay verbatim. | `known_private_paths` (`commands/serve/known_private_paths.rs:15-27`) collects actual Path Debug before lossy Display spellings; `redact_private_metadata_with_paths` (`core/platform_log.rs:71-81`) deduplicates literal and Debug forms globally, replaces longest first with unquoted `[private-path]`, then runs the unchanged word pass. No-command lines add only a missing period (`serve/skipped_mount_line.rs:14-25`). |
| Rendered-path and punctuation regression gates (SPEC § 5.17) | `MultiEstateMountSkipReportTests.renderedKnownPathsAreRedactedBeforeTheWordPass` and `runtimeSkipReporterRedactsRenderedPathsWithoutChangingPrivateText` (`apps/mootx01/Tests/Mootx01CLITests/MultiEstateMountSkipReportTests.swift:140`; `apps/mootx01/Tests/Integration/Mootx01CLIIntegrationTests/MultiEstateMountSkipReportTests.swift:121`) use the actual format-refusal producer. | `runtime_skip_reporter_redacts_path_debug_with_one_warning`, `known_private_paths_collects_actual_non_utf8_path_debug` (Unix only) and `no_command_adds_only_a_missing_period` (`commands/serve/tests/runtime_skip.rs:39`, `:1820`, `:1542`); `platform_log_known_paths_redact_debug_escaped_renderings` (`core/platform_log.rs:413`). |
| Recorded mounts in status | `StatusCommand` (`mootx01/Commands/StatusCommand.swift`) | `commands::status` (`commands/status/run.rs:107-116`) |
| Review engine | `CommunityReviewEngine` | `review` module |
| Obsidian status | `Obsidian*.swift` model types, `VaultSelectionOutcome.swift` | `obsidian` module |
| Manager lane (SPEC § 5.23) | `ManagerLaneListener`, `ManagerLaneRouter`, `ManagerLaneGate` (`MootCommunityDaemon/ManagerLane/`) | none: no first-party lane or Community endpoints to serve it from (SPEC § 5.23, port gap) |
| Edition | `#if canImport(MootFoundationModelsKit)` (`RequiredModels+Edition.swift:21`) | `env!("MOOTX01_BUILD_EDITION")` (`required_models/edition.rs:16`) |
| Community composition | § 7 | `rust/src/community` (§ 13) |
| Provider, daemon shell, federation, product dock | §§ 5, 6, 8, 9 | none (Swift only) |

The daemon targets are Swift only: the signed provider rests on macOS code
signing, App Groups and the data-protection Keychain. The Rust port is the
Linux and Windows CLI.

## § 11: Conformance test entry points

| Lane | Command | Covers |
|---|---|---|
| Swift package | `make test-one DIR=apps/mootx01` | every Swift test target in § 1.1 |
| Rust crate | `make test-one DIR=apps/mootx01/rust` | unit tests beside the source and the unit-group test program, `rust/tests/main.rs`, with all 14 test files as modules (including `version_output`, `upgrade`, `platform_log`, `kgf_acceptance`, `multi_estate_mount`, `onnx_runtime_load_dispatch`); filter a module with `CARGO_TEST_ARGS="--test main <module>::"` |
| Fact acceptance | `make kgf-acceptance BUNDLE=<dir> MANIFEST=<models.json> [OUT=<dir>]` | both ports' acceptance harness, then the comparison script |

Shared parity fixtures: `apps/mootx01/Tests/Fixtures/query_tool_arguments.json`
(Swift `Mootx01CLITests/QueryArgumentsTests.swift`; Rust `commands/query/tests.rs:85`),
`apps/mootx01/Tests/Fixtures/estate_open_steps.json` (Swift
`MootInstallerCoreTests/EstateOpenTests.swift`; Rust `core/estate_open.rs`),
`apps/mootx01/testdata/review-vectors/*.json` and
`apps/mootx01/testdata/obsidian-vectors/*.json` (SPEC § 7.2).

`make test`, `make test-swift` and `make test-rust` run the unit lane, which
does not include `apps/`; the product lanes are `make test-product`,
`test-product-swift` and `test-product-rust`.

## § 12: Examples

```
mootx01 serve --http auto                  # resident on 127.0.0.1, 4242 upward
mootx01 db mount lab                       # a resident started next serves lab beside the active estate
mootx01 serve --http auto --mount lab      # the active estate plus lab, one writer each
mootx01 serve --db /tmp/estates/x --frozen # read-only stdio snapshot of a transient estate
mootx01 query memory_search --query "support group" --json
mootx01-botLink call memory_search --args '{"query":"x"}'   # argv0 route to botlink
mootx01-daemon self-report                 # canonical provider self-report, exit 0
```

## § 13: Rust Community 1.1 surface (`rust/src/community`)

The Rust twin of § 7's `MootCommunityDaemon`, in the library crate `mootx01_cli` (`src/lib.rs:26`, `pub mod community`).
Paths below are under `apps/mootx01/rust/src/community/`; Swift twins are under `Sources/MootCommunityDaemon/`.
The module serves the contract identity, the estate-lifecycle tools, the review tools, the Obsidian tools (§ 13.11), the
transfer tools and the LAN tools, with the adapters that reach the served estate. It also holds the manager lane
(`manager_lane`, § 13.10), two crate-internal argument readers the transfer and Obsidian tools share, `bookmark_argument`
(`bookmark_argument.rs:12`, the `bookmark` field decoded from base64) and `text_argument` (`text_argument.rs:11`, a non-empty
string field kept as sent), and two crate-internal base64 helpers (`mod.rs:102-103`): `decode_base64` (strict standard base64, as Swift's
`Data(base64Encoded:)` reads it) and `encode_base64.rs`, whose `encode_base64` writes standard base64 with padding and
`encode_base64url` base64url without (RFC 4648; `encode_base64.rs:9-18`).
Behaviour is cited from MOOTX01_CLI_SPEC § 5.8 (sidecar folder) and § 5.9 (estate open order) and settled items S-529, S-530, S-531
and S-538.

### § 13.1: Lane and feature

Only the manager lane lists or dispatches these tools (S-529 item 1). Behind `amk-community-hook`, a resident HTTP serve of an on-disk SQLite
estate builds a `ServedCommunityHandler` and passes it to AriaMcpKit's `run_mounted_with`; its `on_dispatcher` starts the manager lane (§ 5.6). The
runtime calls `attach_estate` once, with its own served coordinator and handle, so there is no second open (S-531). The manager
lane is the only lane that serves the tools. The open loopback lane and
the public v2 lane never list or dispatch a community tool. With the feature off, `serve` calls `run_mounted` and builds no
handler. The stdio, in-memory and PostgreSQL serves get no handler.

Built with `amk-community-hook`, and before the port file and marker are written, `serve` creates `community_layout_dir()` through `served_community_handler_for`
(`commands/served_community_handler_for.rs:23`), which serve gives `community_layout_dir()` as its `layout_dir` argument. A folder that cannot be created refuses the serve with
`daemon-state-directory-unavailable`, as Swift's resident does (`CommunityResidentMain+runProduction.swift:142-147`).

| Cargo feature (`Cargo.toml`) | Default | Gates |
|---|---|---|
| `amk-community-hook` | no | `impl CommunityToolHandler for CommunityDispatch` (`community_tool_handler.rs:12`), `impl CommunityToolHandler for ServedCommunityHandler` (`served_community_handler_tool_handler.rs:16`), `impl From<FirstPartyRecallPolicy> for CommunityReviewUnlock` (`community_review_unlock_from_policy.rs:9`), `served_community_handler_for` and the `run_mounted_with` call in `commands/serve.rs`, which name AriaMcpKit's Rust community hook. It is off by default; the crate's first moot-test set turns it on through `[package.metadata.moot-test] test-features`, and the second (`extra-test-features`) builds the `run_mounted` call without it. |
| `vault-resident-hook` | no | `ResidentVaultSync` (`resident_vault_sync.rs:19`, its `impl VaultSync` `:38`, re-exported from `community`) and, in `community_dispatch_for`, the `.with_obsidian(..)` call over it and its one `resume_if_enabled()` (`community_dispatch_for.rs:50-51`, `obsidian_for` `:58-71`), which name VaultKit's Rust `VaultResidentService` (R-364, S-553). It is off by default; the crate's first moot-test set turns it on through `[package.metadata.moot-test] test-features`. Without it `community_dispatch_for` sets no Obsidian coordinator; the second set (`extra-test-features`) builds that arm. |

### § 13.2: Contract (`contract/`)

```rust
pub struct CommunityDispatch { /* state, lifecycle, review, obsidian, transfer, lan */ }   // contract/community_dispatch.rs:23
impl CommunityDispatch {
    pub fn new(state: CommunityProviderState,
               lifecycle: Option<Arc<EstateLifecycleCoordinator>>) -> Self        // :33; no review, Obsidian, transfer or LAN coordinator
    pub fn with_review(self, review: Arc<CommunityReviewCoordinator>) -> Self    // :38
    pub fn with_obsidian(self, obsidian: Arc<CommunityObsidianCoordinator>) -> Self   // :44
    pub fn with_transfer(self, transfer: Arc<CommunityTransferCoordinator>) -> Self   // :50
    pub fn with_lan(self, lan: Arc<CommunityLanCoordinator>) -> Self             // :55
    pub fn is_community_tool(&self, name: &str) -> bool                           // :60, a name starting `moot_community_`
    pub fn tool_specs(&self) -> Vec<CommunityToolSpec>                            // :75, identity, then estate, then review, then Obsidian when set, then transfer when set, then LAN when set
    pub fn dispatch(&self, name: &str, arguments: &Value,
                    unlock: &CommunityReviewUnlock) -> Result<Value, JSONRPCError> // contract/dispatch.rs:29
}
pub struct CommunityProviderState { pub instance_identifier: Uuid, pub estate_identifier: Uuid }   // contract/community_provider_state.rs:10
impl CommunityProviderState { pub fn new(instance_identifier: Uuid, estate_identifier: Uuid) -> Self }   // :16
pub struct CommunityToolSpec { pub name: String, pub description: String,
                               pub input_schema: Value, pub output_schema: Value }   // contract/community_tool_spec.rs:10
pub const CONTRACT_ID: &str = "com.simple-machines.mootx01.community";           // contract/contract_constants.rs:5
pub const CONTRACT_VERSION: &str = "1.3.0";                                      // :7
pub const FIXTURE_DIGEST_ALGORITHM: &str = "sha256";                             // :9
pub const FIXTURE_DIGEST: &str = "236b8787a6c119d434c6f706a70260194934d57889124ed47d3cd1fb43612ea1";   // :12
```

Also public in `contract`: `mcp_envelope`, `parse_wire_uuid`, `sorted_json_text` (the Swift result envelope, `UUID(uuidString:)`
and `.sortedKeys` forms).

`dispatch` errors: argument errors are `INVALID_PARAMS` and are raised before a coordinator is consulted; a name outside the
tools below is `METHOD_NOT_FOUND` (-32601). `unlock` comes from the verified dispatcher, never from the arguments; the
identity, estate, Obsidian, transfer and LAN tools ignore it. Without a lifecycle coordinator every estate tool answers `blocked{daemon-blocked}`;
without a review coordinator the dashboard and session answer `blocked{daemon-blocked}` and the four mutations
`refused{daemon-blocked}`. Without an Obsidian coordinator the Obsidian tools are not listed but are still answered: once
their arguments parse, `status` answers `blocked{daemon-blocked}` with no checkpoint, `authorization` `missing`,
`select_vault` `denied{daemon-blocked}`, `enable` and `retry` `refused{daemon-blocked}` and `disable` `failed{daemon-blocked}`,
in the MCP result envelope (`obsidian_dispatch.rs:65-77`, as Swift's `obsidianUnavailable…` answers,
`CommunityContractDispatch+Obsidian.swift:8-41`). Without a LAN coordinator the LAN tools are not listed but are still answered: `lan_policy` with
`0/0` and the policy description, the other four with `failed{daemon-blocked}` (as Swift's dispatch answers with no LAN
coordinator). Without a transfer coordinator the transfer tools are not listed but are still answered: once their arguments
parse, all nine, `export_scopes` included, answer `failed{daemon-blocked}` in the MCP result envelope (Swift's
`transferUnavailable`, `CommunityContractDispatch+Transfer.swift:13-15`).

### § 13.3: Tools served

| Tool | Arguments | Served by |
|---|---|---|
| `moot_community_contract_identity` | none (`{}` or a non-object; a non-empty object is `INVALID_PARAMS`) | `CommunityDispatch` |
| `moot_community_estate_inspect` | none | `EstateLifecycleCoordinator::inspect` |
| `moot_community_estate_create` | `name` (non-empty string) | `create` |
| `moot_community_estate_open` | `estateID` (UUID) | `open` |
| `moot_community_estate_migrate` | `planID` (UUID) | `migrate` |
| `moot_community_estate_recover` | `choiceID` (non-empty string) | `recover` |
| `moot_community_estate_cancel` | `operationID` (UUID) | `cancel` |
| `moot_community_review_dashboard` | none | `CommunityReviewCoordinator::dashboard` |
| `moot_community_review_session` | `kind`: `morning`, `endOfDay` or `weekly` | `review_session` |
| `moot_community_review_apply` | `actionID`, `sessionID` (UUIDs) | `apply_action` |
| `moot_community_review_reverse` | `actionID`, `sessionID` (UUIDs) | `reverse_action` |
| `moot_community_review_resolve_duplicate` | `groupID`, `choiceID`, `sessionID` (UUIDs) | `resolve_duplicate` |
| `moot_community_review_complete` | `sessionID` (UUID) | `complete_session` |
| `moot_community_obsidian_status` | none | `CommunityObsidianCoordinator::status` |
| `moot_community_obsidian_authorization` | none | `authorization` |
| `moot_community_obsidian_select_vault` | `bookmark`, `displayName` | `select_vault` |
| `moot_community_obsidian_enable` | none | `enable` |
| `moot_community_obsidian_disable` | none | `disable` |
| `moot_community_obsidian_retry` | none | `retry` |
| `moot_community_transfer_import_source` | `bookmark`, `displayName` | `CommunityTransferCoordinator::import_source` |
| `moot_community_transfer_import_plan` | `bookmark` | `import_plan` |
| `moot_community_transfer_import_execute` | `planToken` | `import_execute` |
| `moot_community_transfer_export_destination` | `bookmark`, `fileName` | `export_destination` |
| `moot_community_transfer_export_scopes` | none | `export_scopes` |
| `moot_community_transfer_export_plan` | `bookmark`, `fileName`, `scopeToken` | `export_plan` |
| `moot_community_transfer_export_execute` | `planToken` | `export_execute` |
| `moot_community_transfer_job_status` | `jobID` | `job_status` |
| `moot_community_transfer_job_cancel` | `jobID` | `job_cancel` |
| `moot_community_lan_status` | none | `CommunityLanCoordinator::status` |
| `moot_community_lan_policy` | none | `policy` |
| `moot_community_lan_start` | none | `start` |
| `moot_community_lan_stop` | none | `stop` |
| `moot_community_lan_refresh_eligibility` | none | `refresh_eligibility` |

The Obsidian tools are listed only when an Obsidian coordinator is set (`with_obsidian`), after the review tools; the
transfer tools only when a transfer coordinator is set (`with_transfer`), after the Obsidian tools; the LAN tools only when a
LAN coordinator is set (`with_lan`), after the transfer tools. Dispatch routes every `moot_community_obsidian_` name to
`obsidian_dispatch`, which answers the six with or without a coordinator (§ 13.2) and any other such name with -32601.
Every other name, `moot_community_*` capture included, is -32601: this module serves no capture tool. An argument object
holding a key the tool does not take is `INVALID_PARAMS`; a LAN tool, an Obsidian tool other than `select_vault`, and
`moot_community_transfer_export_scopes` take `{}` only. A transfer or `select_vault`
`bookmark` is a non-empty string of strict standard base64 (Swift's `Data(base64Encoded:)`: a length that is a multiple of 4,
`=` padding at the end only, no whitespace); `displayName`, `fileName`, `scopeToken`, `planToken` and `jobID` are non-empty
strings. Each transfer tool and `select_vault` checks the argument object, then unknown keys, then each field in the order
above, with Swift's messages.

Identity answer (`contractID`, `contractVersion`, `fixtureDigestAlgorithm`, `fixtureDigest`, `daemonInstanceID`, `estateID`):
the first four are the constants above.

| Field | Rust source (S-531) | Swift source |
|---|---|---|
| `daemonInstanceID` | a new v4 UUID at each start, kept for that run, never persisted (`community_provider_state_for.rs:11`) | `let instanceID = UUID()` (`CommunityResidentMain+runProduction.swift:61`) |
| `estateID` | the served estate handle's `estate_uuid` (same line) | `EstateReadyProof(estateIdentifier: handle.estateUUID, ...)` (`CommunityEstateHost+OpenEstate.swift:123`) |

### § 13.4: Estate lifecycle (`estate_lifecycle/`)

```rust
pub struct EstateLifecycleCoordinator { /* opener, layout_dir, serial lock */ }                // estate_lifecycle_coordinator.rs:22
impl EstateLifecycleCoordinator {
    pub fn new(opener: Arc<dyn CommunityEstateOpener>, layout_dir: PathBuf) -> Self   // :30; layout_dir must already exist
    pub fn inspect(&self) -> Value                          // inspect.rs:18
    pub fn create(&self, name: &str) -> Value               // create.rs:17
    pub fn open(&self, estate_id: Uuid) -> Value            // open.rs:14
    pub fn migrate(&self, _plan_id: Uuid) -> Value          // migrate.rs:15
    pub fn recover(&self, _choice_id: &str) -> Value        // recover.rs:13
    pub fn cancel(&self, operation_id: Uuid) -> Value       // cancel.rs:16
}
pub trait CommunityEstateOpener: Send + Sync {              // community_estate_opener.rs:13
    fn database_path(&self) -> PathBuf;                     // :15
    fn open_estate(&self) -> Result<Uuid, EstateOpenFailure>;   // :18
}
pub enum EstateOpenFailure { CorruptManifest, KeyMismatch, EstateLocked, AlreadyOpen, WalNotEmpty,
                             OtherDaemonError, EstateIntegrity, Storage, Unexpected,
                             UpgradeRequired { found: Option<EstateFormatVersion> }, FormatUnsupported }   // estate_open_failure.rs:7
impl EstateOpenFailure { pub fn diagnosis(&self) -> &'static str }                     // :22, a fixed sentence per case
```

Every endpoint returns the MCP result envelope around one state object. Rust behaviour:

| Endpoint | Behaviour |
|---|---|
| `inspect` | a stored migrating operation first, then `needsCreation` when the database file is absent, then what opening the estate reports: `ready`, an open refusal's state (below), or `corrupt` with a diagnosis sentence |
| `create` | creates the estate only when its database file is absent and writes `estate-metadata.json`; an existing file, damaged or not, is `blocked{action-refused}` <!-- external --> |
| `open` | an absent database or a different estate UUID is `blocked{estate-missing}`; an open refusal is its state (below) under the requested id; any other open failure is `corrupt` under the requested id |
| `migrate` | `blocked{migration-interrupted}`; Community builds have no migration source and nothing is persisted |
| `recover` | `blocked{authority-insufficient}` for every choice |
| `cancel` | marks the stored operation cancelled when its id matches (`operation-state.json`); an unknown id is `blocked{operation-cancelled}` <!-- external --> |

`inspect`, `create`, `open` and `cancel` hold one lock; `migrate` and `recover` take none.

`inspect` and `open` map an open failure through one mapping (Rust `refusal_state`, `refusal_state.rs:9`; Swift
`refusalState(for:estateID:)`, `CommunityEstateLifecycleCoordinator+OpenReport.swift:38`). GeniusLocusKit's
migration-required refusal (no format stamp, or a stamp older than this build: cause `formatStamp`)
(`UpgradeRequired`; Swift `CommunityEstateUpgradeRequired`) is `migrationRequired`, whose plan has a fresh id,
`sourceVersion` the stamp found (`none` when there is none), `targetVersion` this build's format, and
`expectedEffect` `Run mootx01 upgrade with the estate stopped; it brings the estate to this build's format.`
(`state/migration_required.rs:7`; Swift `LifecycleStateBuilder.upgradeRequired`). A stamp newer than this build,
or below the oldest format this build upgrades (`FormatUnsupported` from `UnsupportedFuture` or `BelowCompiledFloor`,
`community/glk_estate_opener.rs:41`; Swift `GLKMigrationCatalogError.unsupportedFuture` or `.belowCompiledFloor`,
`CommunityEstateLifecycleCoordinator+OpenReport.swift:62`), is `blocked{format-unsupported}`, never `corrupt`. Every other failure is `corrupt`. Rust's `diagnosis` for these two refusals is the unexpected-error sentence.

### § 13.5: Served-estate adapters

```rust
pub struct ServedEstate { pub coordinator: Arc<Mutex<EstateCoordinator>>,
                          pub handle: EstateHandle, pub database_path: PathBuf }   // served_estate.rs:17, Clone
pub struct GlkEstateOpener                                  // glk_estate_opener.rs:18
impl GlkEstateOpener { pub fn new(served: ServedEstate, clock: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self }   // :24
impl CommunityEstateOpener for GlkEstateOpener             // :34; open_estate runs run_migration_chain on the served handle at clock(), returns the handle's UUID
                                                            // MigrationRequired{FormatStamp} -> UpgradeRequired{the stamp read}, any other MigrationRequired -> UpgradeRequired{None},
                                                            // UnsupportedFuture or BelowCompiledFloor -> FormatUnsupported, any other error -> Unexpected (:37-45)
pub struct GlkReviewEstate                                  // glk_review_estate.rs:19
impl GlkReviewEstate { pub fn new(served: ServedEstate) -> Self }                  // :24
impl CommunityReviewEstate for GlkReviewEstate             // :29; expunge passes confirmation: true
pub struct GlkTransferEstate                                // glk_transfer_estate.rs:34
impl GlkTransferEstate { pub fn new(served: ServedEstate) -> Self }                // :39
impl CommunityTransferEstate for GlkTransferEstate         // :66
pub fn community_dispatch_for(served: ServedEstate, layout_dir: PathBuf) -> CommunityDispatch   // community_dispatch_for.rs:33
pub fn community_provider_state_for(handle: &EstateHandle) -> CommunityProviderState            // community_provider_state_for.rs:11
pub fn community_layout_dir() -> PathBuf                    // community_layout_dir.rs:14; path community::community_layout_dir::community_layout_dir
pub struct ServedCommunityHandler                           // served_community_handler.rs:18; path community::served_community_handler
impl ServedCommunityHandler {
    pub fn new(layout_dir: PathBuf, database_path: PathBuf) -> Self                // :27
    pub fn attach(&self, coordinator: Arc<Mutex<EstateCoordinator>>, handle: EstateHandle)   // :33
    pub fn attached(&self) -> Option<&CommunityDispatch>   // :43
}
// behind `amk-community-hook`:
impl CommunityToolHandler for ServedCommunityHandler        // served_community_handler_tool_handler.rs:16
// in commands, behind `amk-community-hook`:
pub fn served_community_handler_for(serve_is_resident_on_disk: bool, database_path: &Path,
                                    layout_dir: &Path)
    -> Result<Option<Arc<dyn CommunityToolHandler>>, (PathBuf, io::Error)>   // commands/served_community_handler_for.rs:23
```

`ServedCommunityHandler` holds the layout directory and database path and builds its `CommunityDispatch` in `attach`, once the
runtime has opened the served estate; only the first `attach` builds it, and `attached` is `None` before it. Its
`CommunityToolHandler` impl: `attach_estate` calls `attach`; `is_community_tool` is the `moot_community_` prefix, attached or
not; `community_tool_list` is empty before the attach; `dispatch` before the attach is an internal error (`community estate not
attached`). `served_community_handler_for` returns `None` unless the serve is the resident on-disk SQLite serve, creates
`layout_dir` first, and returns the folder and its io error when it cannot be created; with no handler built it does not touch `layout_dir`.

`ServedEstate`, `GlkEstateOpener`, `GlkReviewEstate`, `GlkTransferEstate`, `community_dispatch_for` and
`community_provider_state_for` are re-exported from `community` (`mod.rs`). `community_dispatch_for` builds the identity,
lifecycle, review, transfer and LAN tools over one served estate, the lifecycle, review and transfer coordinators keeping their
sidecars in `layout_dir`, which must exist, and the LAN coordinator counting the capture ledger there. The review and transfer
coordinators read the system time in epoch milliseconds; the transfer coordinator reads it once per endpoint call and passes
that instant to the transfer estate. Transfer jobs run on
`ThreadJobRunner`. It always sets the transfer and LAN coordinators, as Swift's daemon does (`CommunityResidentMain+MakeCommunityDispatch.swift:92`,
`:101`). Only a build with `vault-resident-hook` also sets the Obsidian coordinator, over `ResidentVaultSync` with its
sidecars in `layout_dir`, the system clock in epoch milliseconds and a 30 s vault health check, and calls its
`resume_if_enabled` once (`community_dispatch_for.rs:51-52`, `:59-72`); without the feature the Obsidian tools are unlisted and give the
no-coordinator answers (§ 13.2). A poisoned coordinator lock in `GlkReviewEstate` or `GlkTransferEstate` is returned as an error, never a panic.
`GlkTransferEstate` holds the coordinator lock for a whole import or export, so the other community tools wait for it. An expunge that
GeniusLocusKit refuses with `VerbError::EverAcceptedRefused` is classified by that typed case, never by its text.

Sidecars (S-531): `estate-metadata.json`, `operation-state.json`, `review-state.json`, `transfer-jobs.json`, <!-- external -->
`obsidian-authorization.json` and `obsidian-state.json` live in <!-- external -->
`EstateCatalog::configuration_directory()/community-daemon` (`storage::COMMUNITY_DAEMON_FOLDER`, beside `estatecatalog.json`), <!-- external -->
the rule MOOTX01_CLI_SPEC states for Swift. `community_layout_dir` returns that path and does not create it (it is `community_layout_dir_under` over the catalog's configuration directory; `community_layout_dir_under(&Path)`, `community/community_layout_dir_under.rs`, returns the folder inside any given directory); a serve built with `amk-community-hook` creates it for the resident on-disk SQLite serve (§ 13.1).

### § 13.6: Review (`review/`)

```rust
pub struct CommunityReviewCoordinator { /* estate, layout_dir, clock, serial lock */ }          // review/community_review_coordinator.rs:17
impl CommunityReviewCoordinator {
    pub fn new(estate: Arc<dyn CommunityReviewEstate>, layout_dir: PathBuf,
               clock: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self                                // :27; clock is epoch ms
    pub fn dashboard(&self, unlock: &CommunityReviewUnlock) -> Value                            // dashboard.rs:22
    pub fn review_session(&self, kind: ReviewKind, unlock: &CommunityReviewUnlock) -> Value     // review_session.rs:35
    pub fn apply_action(&self, action_id: Uuid, session_id: Uuid, unlock: &CommunityReviewUnlock) -> Value     // apply_action.rs:15
    pub fn reverse_action(&self, action_id: Uuid, session_id: Uuid, unlock: &CommunityReviewUnlock) -> Value   // reverse_action.rs:15
    pub fn resolve_duplicate(&self, group_id: Uuid, choice_id: Uuid, session_id: Uuid,
                             unlock: &CommunityReviewUnlock) -> Value                           // resolve_duplicate.rs:25
    pub fn complete_session(&self, session_id: Uuid, unlock: &CommunityReviewUnlock) -> Value   // complete_session.rs:18
}
pub trait CommunityReviewEstate: Send + Sync {                                                   // community_review_estate.rs:14
    fn database_exists(&self) -> bool;
    fn all_drawers(&self) -> Result<Vec<Drawer>, String>;
    fn expunge(&self, row_id: &str, reason: &str, sensitivity_ceiling: AdjectiveSensitivity,
               exportable_only: bool, now_ms: i64) -> Result<ReviewExpungeOutcome, ReviewExpungeError>;
}
pub struct CommunityReviewUnlock { pub maximum_sensitivity: AdjectiveSensitivity, pub exportable_only: bool }   // community_review_unlock.rs:11
impl CommunityReviewUnlock {
    pub fn new(maximum_sensitivity: AdjectiveSensitivity, exportable_only: bool) -> Self       // :17
    pub fn sidecar_scope(&self) -> String                                                      // :22, `16` or `16-exportable`
    pub fn admits(&self, drawer: &Drawer) -> bool                                              // :30
}
pub enum ReviewExpungeError { EverAcceptedRefused, Other(String) }                              // review_expunge_error.rs:8
pub struct ReviewExpungeOutcome { pub tombstoned_count: usize, pub refused_sibling_ids: Vec<String>,
                                  pub skipped_above_unlock: usize, pub skipped_not_exportable: usize }   // review_expunge_outcome.rs:9
// behind `amk-community-hook`:
impl From<FirstPartyRecallPolicy> for CommunityReviewUnlock                                     // community_review_unlock_from_policy.rs:9
```

Review behaviour held by the code: sessions are kept in `review-state.json` keyed `<session id>@<unlock scope>`, so callers at <!-- external -->
different unlocks never share a session. A review call never creates the estate database. The review reads only the drawers the
unlock admits (its tier, read up, within `maximum_sensitivity`; public only when `exportable_only`). `resolve_duplicate` tombstones
under the caller's unlock: a record above it is skipped and counted, never tombstoned, and an ever-accepted record is kept.
`review_session` replaces an in-progress session whose drawers changed since it was generated (its rebuilt fingerprint
differs from the stored one), or whose stored `generatedAt` cannot be read, with a new session generated now. Apply
fingerprints the drawers with the same filter as the session (not tombstoned, not `system:`). An action is valid only for the drawers the session offers
actions for: the active ones, by id, the first 20 (`review::offered_action_drawers`). A sidecar write that fails
answers `failed` with reason `unexpected-failure` from `apply_action`, `reverse_action`, `resolve_duplicate` and
`complete_session`, and `blocked` with that reason from `review_session`; none answers as written.

### § 13.7: LAN (`lan/`)

```rust
pub struct CommunityLanCoordinator { /* layout_dir, policy-forbids-refresh flag */ }   // lan/community_lan_coordinator.rs:27
impl CommunityLanCoordinator {
    pub fn new(layout_dir: PathBuf) -> Self                 // :35
    pub fn status(&self) -> Value                           // :40
    pub fn policy(&self) -> Value                           // :45
    pub fn start(&self) -> Value                            // :52
    pub fn stop(&self) -> Value                             // :57
    pub fn refresh_eligibility(&self) -> Value              // :63
}
pub fn lan_tool_specs() -> Vec<CommunityToolSpec>           // lan/lan_tool_specs.rs:11; Swift's five, in its order
```

Also public in `lan`: the result models `LanStatus`, `LanPolicy`, `LanStartOutcome`, `LanStopOutcome`,
`LanEligibilityOutcome` and `LanAuthentication` (each with the JSON shape of fixtures/lan.json), `LanLedgerEntry` (one
capture-ledger entry, in Swift's `LANLedgerEntry` keys), the eligibility engine `is_lan_eligible`, `read_lan_ledger` and `lan_eligibility_counts`, and the constants
`LAN_POLICY_DESCRIPTION` and `CAPTURE_LEDGER_FILE`.

Every LAN endpoint returns its bare result object, with no MCP result envelope, as Swift's LAN endpoints do. Rust behaviour:

| Endpoint | Behaviour |
|---|---|
| `status` | always `stopped` |
| `policy` | the eligible and ineligible counts of `capture-ledger.json` in the layout directory, read at each call, and the policy description; an absent or undecodable ledger counts `0/0` <!-- external --> |
| `start` | always `denied{lan-authority-missing}`, as production Swift answers: its daemon builds the coordinator without LAN authority (`CommunityResidentMain+MakeCommunityDispatch.swift:101-106`) |
| `stop` | always `stopped` |
| `refresh_eligibility` | `updated` with the ledger's counts read now; `refused{lan-policy-forbidden}` only when a test sets the flag |

A record is eligible when its sensitivity is normal or elevated and it is export-eligible and LAN-eligible. No Rust code writes
the capture ledger, so the daemon's `policy` and `refresh_eligibility` count `0/0`. Rust has no LAN listener: no socket, bind or
HTTP serving. The listener follows OAuth (R-95, R-98), and the 20 Swift tests that exercise it (`Tests/Integration/MootCommunityDaemonIntegrationTests/CommunityLANTests.swift` and its `CommunityLANTests+*.swift` extensions:
E8-T5 to E8-T16, F7-T1, F7-T2, the concurrent-start and stopped-listener fd tests, and F8-T1; and the three in
`CommunityLANDeadlineTests.swift`) have no Rust twin.
Because nothing serves, a new coordinator is stopped, and serving is never restored on restart.

### § 13.8: Transfer (`transfer/`)

```rust
pub struct CommunityTransferCoordinator { /* estate, runner, layout_dir, clock, state lock */ }   // transfer/community_transfer_coordinator.rs:26, Clone
impl CommunityTransferCoordinator {
    pub fn new(estate: Arc<dyn CommunityTransferEstate>, runner: Arc<dyn TransferJobRunner>,
               layout_dir: PathBuf, clock: Arc<dyn Fn() -> i64 + Send + Sync>) -> Self      // :37; loads transfer-jobs.json; clock is epoch ms
    pub fn import_source(&self, bookmark: &[u8], _display_name: &str) -> Value                // import_source.rs:21
    pub fn import_plan(&self, bookmark: &[u8]) -> Value                                       // import_plan.rs:29
    pub fn import_execute(&self, plan_token: &str) -> Value                                   // import_execute.rs:17
    pub fn export_destination(&self, bookmark: &[u8], file_name: &str) -> Value               // export_destination.rs:22
    pub fn export_scopes(&self) -> Value                                                      // export_scopes.rs:21
    pub fn export_plan(&self, bookmark: &[u8], file_name: &str, scope_token: &str) -> Value   // export_plan.rs:31
    pub fn export_execute(&self, plan_token: &str) -> Value                                   // export_execute.rs:20
    pub fn job_status(&self, job_id: &str) -> Value                                           // job_status.rs:19
    pub fn job_cancel(&self, job_id: &str) -> Value                                           // job_cancel.rs:27
}
pub trait CommunityTransferEstate: Send + Sync {                                              // community_transfer_estate.rs:24
    fn occupied_lineage_ids(&self, now_ms: i64) -> Result<HashSet<Uuid>, String>;             // :30
    fn scope_sensitivities(&self, scope: VaultExportScope, now_ms: i64) -> Result<Vec<Sensitivity>, String>;   // :36
    fn import_seed(&self, path: &Path, now_ms: i64) -> Result<(usize, usize), String>;       // :40; (written, already present)
    fn export(&self, file: &Path, scope: VaultExportScope, now_ms: i64)
        -> Result<(usize, usize, usize), ExportFailure>;                                      // :46; (exported, secret, private)
}
pub enum ExportFailure { TargetExists, Estate }   // export_failure.rs:10, re-exported from `transfer`; why an export failed: an entry of any kind already at the target, a symbolic link included (`reason()` answers `destination-exists`), else an estate failure (`unexpected-failure`); `From<VaultKitError>` in export_failure_from_vault_kit_error.rs:8, `reason(&self) -> &'static str` in export_failure_reason.rs:10
pub trait TransferJobRunner: Send + Sync { fn run(&self, job: Box<dyn FnOnce() + Send>); }   // transfer_job_runner.rs:9
pub struct ThreadJobRunner;                                                                   // thread_job_runner.rs:7
impl TransferJobRunner for ThreadJobRunner                                                    // :9; one detached thread per job
pub fn transfer_tool_specs() -> Vec<CommunityToolSpec>                                        // transfer_tool_specs.rs:11; Swift's nine, in its order
pub const TRANSFER_TOOL_PREFIX: &str = "moot_community_transfer_";                            // transfer_constants.rs:7
pub const TRANSFER_JOBS_FILE: &str = "transfer-jobs.json";                                    // :10
```

Also public in `transfer`: the result models `TransferFormat`, `TransferCounts`, `TransferPlan`, `CancellationStage`,
`TransferJobState`, `ExportScope` and `ExportScopesResult`, and the outcome unions `SourceSelectionOutcome`,
`TransferPlanOutcome`, `ExportDestinationOutcome`, `TransferExecutionOutcome`, `JobStatusOutcome` and `JobCancelOutcome`
(each with the JSON shape of fixtures/transfer.json). Crate-visible: `transfer_dispatch` (`transfer_dispatch.rs:24`), the
nine tools' argument parsers and routes, which `CommunityDispatch::dispatch` calls for the `moot_community_transfer_` prefix.

Every transfer endpoint returns the MCP result envelope around its result, as Swift's transfer endpoints do. Plans live in
memory only. Execute answers `submitted{jobID}` and hands the job to the runner; a second execute with the same plan token
answers the same job id, across a restart too. Just before it writes, an export job checks again that the granted
directory still exists and is a directory, not a symlink (`run_export_job.rs`, through `is_real_export_directory.rs`; Swift
`isRealExportDirectory`); otherwise the job finishes `failed{permission-revoked}` and nothing is written, as Swift's does.
Execute itself still answers `submitted{jobID}`. Counts follow Swift's current form: `export_scopes` and `export_plan` count
every drawer the scope recalls at every tier, secret included, and `export_plan` excludes only restricted drawers, and only
when the scope has no private tier.

Job sidecar (S-531): `transfer-jobs.json` in the layout directory, saved after every job transition, in Swift's Codable form <!-- external -->
`{"jobs": {"<jobID>": job}}`. A job's keys are `kind` (`import` or `export`), `planToken`, `stateKind` (`queued`, `running`,
`waiting`, `completed`, `failed` or `cancelled`), `created` (ISO 8601 UTC to the second), `sourceURL`, `destURL` (the bookmark's `file:`
URL text), `destFileName`, `scopeToken`, `processed`, `total`, `countsTransferred`, `countsSkipped`, `countsConflicted`,
`countsExcluded`, `countsFailed`, `receipt`, `failedReason`, `cancelStage`, `cancelTransferred`, `cancelSkipped`,
`cancelConflicted`, `cancelExcluded`, `cancelFailed` and `waitingReason` (present when `stateKind` is `waiting`). `kind`, `planToken`, `stateKind` and `created` are required; every other
key is omitted when absent. A missing or undecodable sidecar loads as no jobs. A job stored as `running` loads as `waiting` with
`waitingReason` `job-interrupted` and no `processed` or `total`, and a `waiting` job without `waitingReason` answers
`failed{unexpected-failure}` (`load_jobs.rs`, `persisted_job.rs`; Swift `loadJobs`, `jobState`). Either port reads the other's sidecar.

Bookmarks (S-530): dispatch decodes the `bookmark` argument from base64 (`bookmark_argument.rs:12`), for the transfer tools and
for `moot_community_obsidian_select_vault`; each coordinator reads the bytes, through `resolve_bookmark`, as UTF-8 text holding
an absolute `file:` URL and uses its path (`resolve_bookmark.rs:16`, Swift `CommunityBookmarkResolution`'s second form). Rust
has no bookmark API, so Swift's first form, a real bookmark, does not exist in Rust.

### § 13.9: Not served yet

The Rust port serves no capture tool: capture waits on S-515, and every capture name answers -32601. The Obsidian tools take
the Windows and Linux bookmark form S-530 settled, the form the transfer tools take (§ 13.8); they are served by a coordinator
only in a build with `vault-resident-hook` (§ 13.1, § 13.11).

### § 13.10: Manager lane (`manager_lane/`)

`pub mod manager_lane` (`mod.rs:109`; module doc `manager_lane.rs:1-30`): the manager lane's gate, its loopback listener and
router, and the Rust-only setup-control port. Its behaviour, files and limits are § 5.6 ("Rust port"); its client is
`mootx01 manager-lane setup` (§ 2.3). Re-exported from `community::manager_lane` (`manager_lane.rs:110-135`):
`FileVerifierStore`, `InMemoryVerifierStore`, `LaneHttpRequest`, `LaneHttpResponse`, `make_verifier`, `ManagerLaneBackend`
(`handle(&self, request: Value) -> Option<JSONRPCResponse>`, the reply, `None` for a notification; `manager_lane_backend.rs:12`),
`ManagerLaneDispatch` (`authenticated(&self, request: &Value) -> Option<JSONRPCResponse>`, `hosted_estates(&self, id: &Value) -> JSONRPCResponse`
and `invalid_params(&self, id: &Value, message: &str) -> JSONRPCResponse`, each the reply, encoded once by the router (`route_rpc.rs:19`);
`manager_lane_dispatch.rs:10-12`), `DispatchManagerLaneBackend`, `AriaLaneDispatch` (with `amk-community-hook`), `ManagerLaneFileError`, `ManagerLaneGate`, `ManagerLaneListener`, `ManagerLaneRefusal`, `ManagerLaneRouter`,
`ManagerLaneScope`, `ManagerLaneVerifier`, `ManagerLaneVerifierStore`, `os_random_bytes`, `PRODUCTION_ITERATIONS`,
`ServerFinal`, `ServerFirst`, `SetupChallenge`, `setup_control_listener`, `SETUP_CONTROL_PORT_FILE_NAME` and
`SetupControlRouter`. `ManagerLaneRun` (`manager_lane_run.rs`) and `setup_control_enabled` (`setup_control_enabled.rs`) are public items of `community`; `serve` starts them with `amk-community-hook` (§ 5.6).

### § 13.11: Obsidian (`obsidian/`)

```rust
pub struct CommunityObsidianCoordinator { /* layout_dir, estate_id, sync, clock, health_check, state lock */ }   // obsidian/community_obsidian_coordinator.rs:31, Clone
impl CommunityObsidianCoordinator {
    pub fn new(layout_dir: PathBuf, estate_id: Uuid, sync: Arc<dyn VaultSync>,
               now: Arc<dyn Fn() -> i64 + Send + Sync>, health_check: Option<Duration>) -> Self   // :45; now is epoch ms; stopped
    pub fn status(&self) -> Value                                            // obsidian_reads.rs:23
    pub fn authorization(&self) -> Value                                     // obsidian_reads.rs:63
    pub fn select_vault(&self, bookmark: &[u8], display_name: &str) -> Value   // obsidian_switches.rs:21
    pub fn enable(&self) -> Value                                            // obsidian_switches.rs:45
    pub fn disable(&self) -> Value                                           // obsidian_switches.rs:67
    pub fn retry(&self) -> Value                                             // obsidian_recovery.rs:20
    pub fn resume_if_enabled(&self)                                          // obsidian_recovery.rs:47
    pub fn check_health(&self)                                               // obsidian_service.rs:24
}
pub trait VaultSync: Send + Sync {                                           // vault_sync.rs:10
    fn start(&self, vault: &Path) -> Result<(), String>;                     // the startup resync, then the watcher
    fn stop(&self);
}
pub fn count_vault_notes(vault: &Path) -> i64                                // count_vault_notes.rs:11
pub fn obsidian_tool_specs() -> Vec<CommunityToolSpec>                       // obsidian_tool_specs.rs:13; Swift's six, in its order
pub enum ObsidianAuthorization { Missing, Valid { vault_url, display_name },
                                 NeedsRenewal { vault_url, display_name, reason } }   // obsidian_authorization.rs:10
pub enum VaultSelectionOutcome { Selected { vault_url, display_name }, Denied { reason } }   // vault_selection_outcome.rs:10
pub enum ObsidianEnableOutcome { Enabled, Refused { reason }, Failed { reason } }            // obsidian_enable_outcome.rs:10
pub enum ObsidianDisableOutcome { DisabledOnly, DisabledAndRemoved, Failed { reason } }      // obsidian_disable_outcome.rs:10
pub enum ObsidianRetryOutcome { Restarted, Refused { reason }, Failed { reason } }           // obsidian_retry_outcome.rs:10
// in community, behind `vault-resident-hook`:
pub struct ResidentVaultSync                                                 // resident_vault_sync.rs:19
impl ResidentVaultSync { pub fn new(served: ServedEstate, now: ResidentClock) -> Self }   // :27
impl VaultSync for ResidentVaultSync                                         // :38
```

`pub mod obsidian` (`mod.rs:113`; module doc `obsidian.rs:1-21`) is the Rust twin of Swift's `Obsidian*.swift` model types and
`CommunityObsidianCoordinator`; it is not the library's `crate::obsidian` (§ 1.2), whose `ObsidianStatus` the status tool
answers in its canonical JSON. Each outcome enum's `to_json` returns the MCP result envelope, discriminated by `state`
(`ObsidianAuthorization`) or `outcome` (the other four). `DisabledAndRemoved` is never answered: the coordinator never removes
vault content. Crate-visible: `obsidian_dispatch` (`obsidian_dispatch.rs:33`), the six tools' argument checks and routes,
which `CommunityDispatch::dispatch` calls for the `moot_community_obsidian_` prefix, and their answers with no coordinator
(§ 13.2).

Each endpoint holds the coordinator's one state lock for its whole run, a sync start included, so `status` waits for a start
in progress. "Usable authorization" below means one this estate wrote, needing no renewal, whose URL names a folder path.

| Endpoint | Behaviour |
|---|---|
| `status` | in order: no authorization of this estate's is `blocked{vault-authorization-missing}` with no checkpoint; one needing renewal is `interrupted{vault-access-revoked, retryable}`; disabled is `paused`; a persisted interruption is `interrupted` with its reason and retryable; then the runtime phase: `starting`, `interrupted`, else `idle`. The checkpoint is re-encoded as Swift writes it (`.fffZ`) |
| `authorization` | `missing` with no authorization of this estate's; `needsRenewal{vaultURL, displayName, reason}` when it needs renewal and names a reason; else `valid{vaultURL, displayName}` |
| `select_vault` | `selected{vaultURL, displayName}` when the bookmark is UTF-8 text naming an existing directory: stores the authorization for this estate, `vaultURL` the bookmark text unchanged, the bytes in base64, no renewal; the state sidecar is untouched. Any other bookmark is `denied{vault-authorization-missing}` |
| `enable` | `refused{vault-authorization-missing}` with no usable authorization, or when its folder is not a directory, which marks the authorization needing renewal (`vault-access-revoked`); otherwise persists enabled with the interruption cleared and starts the sync: `enabled`, or `failed{unexpected-failure}` with `interrupted{vault-access-revoked, retryable}` persisted |
| `disable` | stops the sync and persists disabled, keeping the checkpoint, any interruption and the vault content: always `disabledOnly` |
| `retry` | `refused{sync-not-retryable}` unless the sync is enabled and retryably interrupted (persisted or at runtime) with a usable authorization; otherwise clears the interruption and starts the sync: `restarted`, or `failed{unexpected-failure}` with `interrupted{vault-access-revoked, retryable}` persisted |

A successful start writes the checkpoint: `checkpointAt` now and `recordCount` from `count_vault_notes` (every entry under the
vault named `*.md`, hidden entries skipped and not descended into, symlinks not followed). With `health_check: Some(every)`, a
thread runs `check_health` every `every` while that start is running; `check_health` stops a sync whose vault is no longer a
directory, persists `interrupted{vault-access-revoked, retryable}` and marks the stored authorization, whichever estate wrote
it, as needing renewal for the same reason. `resume_if_enabled` starts the sync when the state says enabled and the
authorization is usable; a failed start persists `interrupted{vault-access-revoked, retryable}`.

Sidecars (S-531), in the layout directory in Swift's Codable form, so either port reads the other's:
`obsidian-authorization.json` (`bookmarkData`, `displayName`, `estateID` as uppercase hyphenated text, `needsRenewal`, <!-- external -->
`renewalReason` omitted when absent, `vaultURL`) and `obsidian-state.json` (`checkpointAt`, `enabled`, `interruptedReason`, <!-- external -->
`interruptedRetryable`, `recordCount`; every key but `enabled` omitted when absent). A missing or unreadable state reads as
disabled, with no checkpoint and no interruption.

`ResidentVaultSync` holds one VaultKit `VaultResidentService` at a time over the served estate, built at each `start` with
Swift's default intervals (watcher poll 10 s, estate poll 60 s); a service that cannot start is dropped and its error text
returned (`resident_vault_sync.rs:44-55`).
