---
title: Mootx01-Setup Interface
version: 0.4.5
status: active
date: 2026-12-09
description: The surface of the macOS setup assistant (apps/Mootx01-Setup): launch contract, the `mootx01 install` subprocess contract, files it reads, SwiftPM products and targets, the types in Sources, and the test suite.
spec_type: app
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOTX01_SETUP_SPEC.md (behaviour, invariants, Known defects)
  - docs/reference/INSTALLER_INTERFACE.md (the `mootx01 install` command and MootInstallerCore)
  - docs/start-here/INSTALL_SURFACE.md (the .pkg route)
---

# Mootx01-Setup Interface

Behaviour, invariants and Known defects are in MOOTX01_SETUP_SPEC.md. This
document lists the surface. The app has no library API: nothing outside its
own test target imports it, so its contract is the launch, the subprocess it
runs, and the files it reads.

- Package: `apps/Mootx01-Setup` (`Package.swift`, swift-tools-version 6.2).
- Platform: macOS 27.0 floor, matching `apps/mootx01`.
- Language: Swift only. There is no Rust port.
- Default localization: `en`. User-facing text is localized: every view label through `SetupText`, and the convergence lines (§ 4, Strings).

## § 1: Launch contract

| Item | Value |
|---|---|
| Shipped as | `Mootx01Setup.app`, wrapped by `distribution/macos/build-pkg.sh` around the release `Mootx01Setup` executable, with `distribution/macos/Info.plist` (`CFBundleExecutable` `Mootx01Setup`, `CFBundleIdentifier` `com.codedaptive.mootx01.setup`; version stamped from the release). The script copies the resource bundle `Mootx01-Setup_Mootx01Setup.bundle` into `Contents/Resources` |
| Placed at | `~/.mootx01/Mootx01Setup.app`, by the `.pkg` postinstall step, copied as the installing user (the owner of `$HOME`, or of `/dev/console` only when that owner cannot be determined); not placed when that user is empty or `root`, when the staged app is a symlink or not a directory, or when `~/.mootx01` or the app's path is a symlink or exists as something other than a directory. Root writes nothing in the home and runs no `chown` there: a leftover owned by another user gets a notice naming the `chown` to run, not a repair. Placed independently of the CLI (SPEC S-1, BUG-5). |
| Launched by | the `.pkg` postinstall step, with `open`, in the background, best effort, as the user who owns `$HOME` (the owner of `/dev/console` only when that owner cannot be determined); only when the placed app directory exists, is not a symlink, and that user is not `root`. Or by hand with `open ~/.mootx01/Mootx01Setup.app` |
| Arguments | none; any are ignored |
| Entry point | `@main struct Mootx01SetupApp: App`, one `WindowGroup` containing `SetupView` |
| Window | hidden title bar, content-sized, default 520 × 560; the content is fixed at 520 wide, minimum 480 high |
| On appear | `SetupViewModel.detect()` |
| Quit | **Skip**, **Done** and **Close** call `NSApplication.shared.terminate(nil)` |

## § 2: `mootx01 install` subprocess contract

The app runs the CLI as a child process. The flags are defined by
`InstallCommand` (`apps/mootx01/Sources/mootx01/Commands/InstallCommand.swift`);
see INSTALLER_INTERFACE.md § 3 for the command surface.

| Item | Value |
|---|---|
| Executable | `MootPaths.installedBinaryURL(homeDirectory:)` (`~/.mootx01/bin/mootx01`) when a file exists there; otherwise `Bundle.main.executablePath` (SPEC Known defects, BUG-5) |
| Arguments | `install --target <ids> --mode <mode> --yes`, then `--vault-off` when requested |
| `<ids>` | `MCPClient.id` values joined with `,` |
| `<mode>` | `InstallDepth.rawValue`: `server`, `skills` or `plugin` |
| `--vault-off` | background convergence: when the daemon plist records `MOOTX01_VAULT=0`; interactive Connect: never (SPEC S-19, BUG-1, R-1) |
| Flags never passed | `--vault-on`, `--location`, `--grant-permissions`, `--no-permissions`, `--no-place`, `--no-manager`, `--no-daemon`, `--no-encrypt`, `--subject-rider-off`, `--reuse-db`, `--replace-db`. `--replace-db` under `--yes` would move an existing estate to the Trash without asking (SPEC S-24) |
| stdout, stderr | one shared `Pipe`, read to end of file before `waitUntilExit()` |
| Timeout | none |
| Threading | `runInstall` is `nonisolated static async`, awaited from a `Task`; background runs reach it through `runConvergence`, which takes it as the `install` parameter |

Result mapping, returned as `(results: [String], skipped: [String])`:

| Outcome | `results` | `skipped` |
|---|---|---|
| exit 0 (the CLI finished; a client it skipped still counts, SPEC S-29, BUG-6) | every requested client's `displayName` | `[]` |
| exit `N` ≠ 0 | `[]` | `"mootx01 install exited N"`, then the last 6 non-empty output lines |
| `Process.run()` throws | `[]` | `"Could not run mootx01 install: <localizedDescription>"` |

Call sites:

| Caller | Targets | Depth | Vault | Outcome written to |
|---|---|---|---|---|
| `install()` (Connect) | selected clients | `depth` at click time | not passed | `results`, `skipped`, then `phase = .complete` |
| `convergeAlreadyWired()` (on detect) | already-wired rows (direct entry or plugin-owned, SPEC S-5), in groups from `convergenceGroups(for:homeDirectory:)`, plugin group first, then server group | per group, from `convergenceDepth(forClientID:homeDirectory:)`: `plugin` where `PluginDetector.ownsConnection(clientID:homeDirectory:)` reports the client's plugin owns the connection, otherwise `server`; never `skills` (SPEC S-11, R-94) | from the daemon plist | `convergenceOutcome`, shown in the window (SPEC S-13) |

Background convergence runs through `runConvergence`, which awaits the injected
install once per group, one after another, so the subprocesses never overlap.
Production passes `runInstall`. A failure in one group does not stop the next;
the run list carries each group's failed lines. The outcome is `.reinstalled`,
`.partial` or `.issue` (§ 4; SPEC S-12).

## § 3: Files read

The app writes no file. Every write is made by the subprocess.

| File | Read by | Purpose |
|---|---|---|
| `~/Library/LaunchAgents/com.mootx01.daemon.plist`, key `EnvironmentVariables.MOOTX01_VAULT` | `readDaemonVaultPosture(home:)` | `"0"` means vault-off; any other value or a missing file means vault-on. Path built by hand (SPEC C-1) |
| `<Application Support>/daemon.port`, where `<Application Support>` is `MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory:)` | `MootPaths.resolvedResidentPort(dataDir:)`, from `init()` | resident daemon port, default 4242; the value is unused (SPEC BUG-4) |
| `~/.mootx01/bin/mootx01` (existence only) | `init()` | choose the executable (§ 2; SPEC BUG-5, R-4) |
| each supported client's detection path and config file | `MCPClient.isPresent(homeDirectory:)`, `MCPClient.wired(homeDirectory:)` | detection and the direct-entry half of `isAlreadyWired` (SPEC S-5) |
| `~/.claude/plugins/installed_plugins.json` and `~/.claude/settings.json` (`enabledPlugins`) | `PluginDetector.ownsConnection(clientID:homeDirectory:)` for `claude-code`, read by `isAlreadyWired` at `detect()` and again by `convergenceDepth(forClientID:homeDirectory:)` | claude-code plugin-owned: the plugin is installed and enabled (SPEC S-5, S-11, R-94) |
| `~/.codex/config.toml` and `~/.codex/plugins/cache` | `PluginDetector.ownsConnection(clientID:homeDirectory:)` for `codex`, which dispatches to `ownsCodexConnection`; read by `isAlreadyWired` at `detect()` and again by `convergenceDepth(forClientID:homeDirectory:)` | codex plugin-owned: the plugin is enabled in `config.toml` and a cached version is present (SPEC S-5, S-11, R-94) |

## § 4: Types

All types are internal to the `Mootx01Setup` executable target and reached
by the tests through `@testable import`.

### `SetupPhase`

`enum SetupPhase: Equatable`

| Case | Screen |
|---|---|
| `detecting` | progress, "Scanning for AI clients…" |
| `selecting` | client list, depth picker, Skip and Connect |
| `installing` | progress, "Connecting clients…" |
| `complete` | results and failure lines, Done |
| `error(String)` | message and Close; never entered (SPEC S-21, BUG-3; trigger is SPEC R-3) |

### `ClientItem`

`struct ClientItem: Identifiable`

| Member | Type | Meaning |
|---|---|---|
| `client` | `MCPClient` (let) | the registry entry |
| `isSelected` | `Bool` (var) | in the next Connect run |
| `isDetected` | `Bool` (let) | `client.isPresent(homeDirectory:)` at detect time |
| `isAlreadyWired` | `Bool` (let) | `SetupViewModel.isAlreadyWired(_:homeDirectory:)` at detect time: a direct entry exists, or the plugin owns the connection (SPEC S-5; BUG-7 closed by ruling S-53) |
| `id` | `String` (computed) | `client.id` |

`ClientItem` is view state built in memory per launch; it is never
persisted.

### Convergence types

Every type here is `Equatable, Sendable`.

| Type | Declaration | Members | Meaning |
|---|---|---|---|
| `ConvergenceGroup` | `struct` | `depth: InstallDepth`, `clientIDs: [String]`, `displayNames: [String]` | one `mootx01 install` run: the clients that share a depth |
| `ConvergedClient` | `struct` | `displayName: String`, `depth: InstallDepth` | one client re-converged at the depth it kept |
| `ConvergenceRun` | `struct` | `group: ConvergenceGroup`, `failed: [String]` | the result of one run: the group and the lines of its failure, if any |
| `ConvergenceOutcome` | `enum` | `.reinstalled([ConvergedClient])`, `.issue([String])`, `.partial(reinstalled: [ConvergedClient], issue: [String])` | the combined result of all runs. `.reinstalled`: no run failed, or there were no runs. `.issue`: every run failed; carries the failed lines of every run, in run order. `.partial`: some runs failed; `reinstalled` holds the clients of the ok runs in group order, `issue` the failed lines in run order (SPEC S-12, ruling S-54) |

### `SetupViewModel`

`@MainActor @Observable final class SetupViewModel`

State:

| Member | Type | Access | Meaning |
|---|---|---|---|
| `phase` | `SetupPhase` | var, initially `.detecting` | current screen |
| `clients` | `[ClientItem]` | var | one row per `MCPClients.supported` entry |
| `results` | `[String]` | var | interactive run: connected display names |
| `skipped` | `[String]` | var | interactive run: failure lines |
| `depth` | `InstallDepth` | var, initially `.default` (`.plugin`) | the picker; passed as `--mode` |
| `convergenceOutcome` | `ConvergenceOutcome?` | `private(set) var` | background run: `.reinstalled`, `.partial` or `.issue`; set when background convergence finishes; shown on the selecting and complete screens (SPEC S-13) |
| `convergenceMessage` | `[String]` | computed | the localized lines of `convergenceOutcome`, built with `SetupStrings.bundle` and `Locale.current`; empty when there is no outcome. Reading it never changes `phase` |
| `canInstall` | `Bool` | computed | at least one row selected |
| `detectedCount` | `Int` | computed | rows with `isDetected` |
| `home` | `URL` | private let | `FileManager.default.homeDirectoryForCurrentUser` |
| `binaryPath` | `String` | private let | the executable of § 2 (SPEC BUG-5) |
| `daemonURL` | `String` | private let | `http://127.0.0.1:<port>`; unread (SPEC BUG-4) |

Functions:

| Member | Signature | Behaviour |
|---|---|---|
| `init` | `init()` | resolves `home`, `binaryPath`, `daemonURL` |
| `detect` | `func detect()` | sets `.detecting`, builds `clients` by calling `clientItems(for: MCPClients.supported, homeDirectory:)`, sets `.selecting`, then calls `convergeAlreadyWired()` |
| `clientItems` | `nonisolated static func clientItems(for clients: [MCPClient], homeDirectory: URL) -> [ClientItem]` | pure: one row per client. `isDetected` is `client.isPresent(homeDirectory:)`; `isAlreadyWired` is `isAlreadyWired(_:homeDirectory:)`; `isSelected` is `isDetected && !isAlreadyWired`, so pre-selection is decided here. Called by `detect()` |
| `isAlreadyWired` | `nonisolated static func isAlreadyWired(_ client: MCPClient, homeDirectory: URL) -> Bool` | `client.wired(homeDirectory:) \|\| PluginDetector.ownsConnection(clientID: client.id, homeDirectory:)`. Called by `clientItems(for:homeDirectory:)` for `ClientItem.isAlreadyWired`. A plugin-owned claude-code client whose `~/.claude.json` is absent is not detected, yet is already wired |
| `convergenceDepth` | `nonisolated static func convergenceDepth(forClientID id: String, homeDirectory: URL) -> InstallDepth` | `.plugin` when `PluginDetector.ownsConnection(clientID: id, homeDirectory:)` reports that the client's plugin owns the connection (installed AND enabled for claude-code; enabled AND cached for codex); otherwise `.server`. Never `.skills`. The predicate is the MootInstallerCore export (INSTALLER_INTERFACE 2.45.0); the app holds no copy of the client-to-plugin map |
| `convergenceGroups` | `nonisolated static func convergenceGroups(for clients: [ClientItem], homeDirectory: URL) -> [ConvergenceGroup]` | pure: the rows that `convergenceTargetIDs` selects (already-wired), grouped by `convergenceDepth`, plugin group first, then server; empty groups are omitted; each group keeps the input order |
| `convergenceOutcome(from:)` | `nonisolated static func convergenceOutcome(from runs: [ConvergenceRun]) -> ConvergenceOutcome` | pure: a run failed when its `failed` lines are non-empty. No failed run (including zero runs) gives `.reinstalled` with each client and its group's depth, in group order. Every run failed gives `.issue` with every run's failed lines in run order. Otherwise `.partial`: the clients of the ok runs in group order, and the failed lines of the failed runs in run order |
| `convergenceMessageLines` | `nonisolated static func convergenceMessageLines(for outcome: ConvergenceOutcome, bundle: Bundle, locale: Locale) -> [String]` | pure: `.reinstalled` gives the summary line and the hint line; `.issue` gives the issue header followed by the CLI's failure lines verbatim; `.partial` gives the summary and hint lines, then the issue header and the failed lines. The injected `locale` also controls the list formatting. No new string keys |
| `convergenceTargetIDs` | `nonisolated static func convergenceTargetIDs(for clients: [ClientItem]) -> [String]` | pure: ids of rows with `isAlreadyWired`, in order. Called by `convergenceGroups`, which selects its rows through it; `SetupViewModelTests` also pins it directly |
| `runConvergence` | `nonisolated static func runConvergence(groups: [ConvergenceGroup], launchPath: String, vaultOff: Bool, install: @Sendable (String, String, String, [String], Bool) async -> ([String], [String])) async -> ConvergenceOutcome` | awaits `install` once per group, in the supplied order, each run finishing before the next starts. Each call receives the group's client ids joined with `,`, its depth raw value, its display names and `vaultOff`. The per-run failure lines are combined by `convergenceOutcome(from:)`. Production passes `runInstall`. Changes no phase |
| `convergeAlreadyWired` | `private func convergeAlreadyWired()` | no-op with no groups; otherwise reads the vault posture, then in one `Task` awaits `runConvergence` with `runInstall`, sets `convergenceOutcome`, and logs the failed lines of an `.issue` or `.partial`. Changes no phase |
| `toggle` | `func toggle(_ id: String)` | flips one row's `isSelected`; unknown id is a no-op |
| `selectAll` | `func selectAll()` | selects every detected row; no caller (SPEC BUG-3) |
| `install` | `func install()` | `.installing`, clears `results`/`skipped`; with nothing selected goes straight to `.complete`; otherwise `runInstall` for the selected rows, then `.complete` |
| `readDaemonVaultPosture` | `private static func readDaemonVaultPosture(home: URL) -> Bool` | `true` when the daemon plist records `MOOTX01_VAULT=0` |
| `runInstall` | `private nonisolated static func runInstall(launchPath: String, ids: String, mode: String, names: [String], vaultOff: Bool = false) async -> ([String], [String])` | § 2 |

Logging: the failure lines of a background `.issue` or `.partial` outcome are
logged with `Logger(subsystem: "com.mootx01.kit", category: "Mootx01Setup")`,
level `error`. The failure lines are interpolated with default privacy, so a
shipped log shows them as `<private>`; the window shows them in full (SPEC S-13).

### Views

| Type | Declaration | Role |
|---|---|---|
| `Mootx01SetupApp` | `@main struct Mootx01SetupApp: App` | entry point (§ 1) |
| `SetupView` | `struct SetupView: View` | the one screen; owns `@State private var viewModel = SetupViewModel()` and switches on `viewModel.phase`. Renders every label through `SetupText` (§ 4, SetupText). Shows `convergenceMessage` on the selecting screen and on the complete screen, in one shared view |
| `ClientRowView` | `struct ClientRowView: View`, members `let item: ClientItem`, `let onToggle: () -> Void` | one row: selection mark, display name (not localized), and the badges **Installed** / **Not found** and **Already connected**, whose text comes from `SetupText.badgeInstalled`, `badgeNotFound` and `badgeConnected`; dimmed to 50 % when not detected; the whole row is a plain button calling `onToggle` |
| `StatusBadge` | `private struct StatusBadge: View`, members `text`, `color` | pill-shaped badge used by `ClientRowView` |

### SetupText

| Member | Declaration | Role |
|---|---|---|
| `SetupText` | `enum SetupText: CaseIterable, Sendable` | typed display text of the setup views. Twenty-two cases, one per label: `headerTitle`, `headerSubtitle`, `detectingProgress`, `selectingIntegration`, `depthServer`, `depthSkills`, `depthPlugin`, `hintServer`, `hintSkills`, `hintPlugin`, `noneDetected`, `skip`, `connect`, `installingProgress`, `completeTitle`, `completeRestart`, `done`, `errorTitle`, `close`, `badgeInstalled`, `badgeNotFound`, `badgeConnected` |
| `key` | `var key: String` | the `Localizable.strings` key the case resolves (§ 4, Strings) |
| `resolve(bundle:locale:)` | `nonisolated func resolve(bundle: Bundle = SetupStrings.bundle, locale: Locale = .current) -> String` | the value in `locale` from `bundle`'s table, or the English `defaultValue` when the key is absent |
| `detectedClients(_:bundle:locale:)` | `nonisolated static func detectedClients(_ count: Int, bundle: Bundle = SetupStrings.bundle, locale: Locale = .current) -> AttributedString` | the `setup.selecting.detected` plural for a count, read as `AttributedString(localized:defaultValue:bundle:locale:)`. Its default is `^[N client](inflect: true) detected`, so English singular and plural render without the stringsdict. `SetupView` handles zero with `noneDetected` and does not call this for zero |

### Strings

| Member | Declaration | Role |
|---|---|---|
| `SetupStrings` | `enum SetupStrings` | owns the resource bundle lookup |
| `bundleName` | `static let bundleName = "Mootx01-Setup_Mootx01Setup.bundle"` | the SwiftPM resource bundle name |
| `locate(candidates:)` | `nonisolated static func locate(candidates: [URL?]) -> Bundle?` | the first candidate that is an existing bundle; `nil` candidates and missing paths are skipped |
| `bundle` | `static let bundle: Bundle` | `locate` over `Bundle.main.resourceURL` and `Bundle.main.bundleURL`, each with `bundleName` appended; falls back to `Bundle.main`. Not `Bundle.module`, because the packaged `.app` carries the bundle in `Contents/Resources` |

Localized strings, in `Sources/Mootx01Setup/Resources/en.lproj/Localizable.strings`,
and one plural, in `Sources/Mootx01Setup/Resources/en.lproj/Localizable.stringsdict`.
Each `.strings` key is read with `String(localized:defaultValue:bundle:locale:)`, so the
`defaultValue` is the English text when the key is absent. The view keys are read by
`SetupText.resolve` (§ 4, SetupText); the convergence keys by `convergenceMessageLines`.
The plural is read by `SetupText.detectedClients`:

| Key | English text | Used by |
|---|---|---|
| `setup.convergence.reinstalled` | `reinstalled match existing settings: %@` | summary line, `.reinstalled` |
| `setup.convergence.client` | `%1$@ (%2$@)` | one client entry: display name and depth |
| `setup.convergence.depth.plugin` | `plugin` | depth word |
| `setup.convergence.depth.server` | `server` | depth word |
| `setup.convergence.depth.skills` | `skills` | depth word; not produced by convergence (§ 2), kept for the exhaustive switch |
| `setup.convergence.hint` | `run mootx01 install to change settings level` | hint line, `.reinstalled` |
| `setup.convergence.issue` | `Could not reinstall existing connections:` | issue header, `.issue` |
| `setup.install.exited` | `mootx01 install exited %@` | § 2 result mapping, exit `N` |
| `setup.install.couldNotRun` | `Could not run mootx01 install: %@` | § 2 result mapping, launch failure |
| `setup.header.title` | `MOOTx01 Setup` | `SetupText.headerTitle`, window heading |
| `setup.header.subtitle` | `Connect your AI clients to MOOTx01` | `SetupText.headerSubtitle`, introduction |
| `setup.detecting.progress` | `Scanning for AI clients…` | `SetupText.detectingProgress`, detecting phase |
| `setup.selecting.integration` | `Integration` | `SetupText.selectingIntegration`, picker heading and accessibility label |
| `setup.selecting.depth.server` | `Server only` | `SetupText.depthServer`, picker choice |
| `setup.selecting.depth.skills` | `Skills` | `SetupText.depthSkills`, picker choice |
| `setup.selecting.depth.plugin` | `Full plugin` | `SetupText.depthPlugin`, picker choice |
| `setup.selecting.hint.server` | `MCP server only — tools available to clients.` | `SetupText.hintServer`, hint under the picker |
| `setup.selecting.hint.skills` | `Server + the mootx01-memory skill.` | `SetupText.hintSkills`, hint under the picker |
| `setup.selecting.hint.plugin` | `Server + native plugin (skill + commands) — fullest integration.` | `SetupText.hintPlugin`, hint under the picker |
| `setup.selecting.noneDetected` | `No AI clients detected` | `SetupText.noneDetected`, footer when zero clients are detected |
| `setup.selecting.skip` | `Skip` | `SetupText.skip`, action |
| `setup.selecting.connect` | `Connect` | `SetupText.connect`, action |
| `setup.installing.progress` | `Connecting clients…` | `SetupText.installingProgress`, installing phase |
| `setup.complete.title` | `Setup Complete` | `SetupText.completeTitle`, completion heading |
| `setup.complete.restart` | `Restart your AI clients to start using MOOTx01.` | `SetupText.completeRestart`, completion instruction |
| `setup.complete.done` | `Done` | `SetupText.done`, action |
| `setup.error.title` | `Something went wrong` | `SetupText.errorTitle`, error heading |
| `setup.error.close` | `Close` | `SetupText.close`, action |
| `setup.client.installed` | `Installed` | `SetupText.badgeInstalled`, row badge |
| `setup.client.notFound` | `Not found` | `SetupText.badgeNotFound`, row badge |
| `setup.client.connected` | `Already connected` | `SetupText.badgeConnected`, row badge |
| `setup.selecting.detected` | `%lld client` (`one`), `%lld clients` (`other`), in `Localizable.stringsdict` | `SetupText.detectedClients`, footer count when one or more clients are detected |

## § 5: Packaging, build and test

SwiftPM products and targets:

| Target | Kind | Path | Depends on |
|---|---|---|---|
| `Mootx01Setup` | executable (the only product) | `Sources/Mootx01Setup`; resources `Resources` (`.process`), so SwiftPM emits `Mootx01-Setup_Mootx01Setup.bundle` | `MootInstallerCore` (package `mootx01`, `apps/mootx01`), `MootProductIdentity` (`packages/libs/MootProductIdentity`) |
| `Mootx01SetupTests` | test | `Tests/Mootx01SetupTests` | `Mootx01Setup`, `MootInstallerCore` |

`Package.swift` sets `defaultLocalization: "en"`, which makes SwiftPM treat
`en.lproj` as the base localization.

From MootInstallerCore the app uses `MCPClient` (`id`, `displayName`,
`isPresent(homeDirectory:)`, `wired(homeDirectory:)`), `MCPClients.supported`,
`InstallDepth` (`server`, `skills`, `plugin`, `default`),
`MootPaths.installedBinaryURL(homeDirectory:)`,
`MootPaths.resolvedResidentPort(dataDir:)`, and `PluginDetector`
(`ownsConnection(clientID:homeDirectory:)`, the export that decides both the
already-wired check and the convergence depth).
From MootProductIdentity it uses
`MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory:)`.

Build and test through make:

| Command | What it does |
|---|---|
| `make test-one DIR=apps/Mootx01-Setup` | this package's tests |
| `make build-one DIR=apps/Mootx01-Setup` | build only |
| `make test-product-swift` | every Swift product package, this one included; the default `make test` does not cover it |
| `make pkg` | host-architecture `.pkg`, building `Mootx01Setup` in release and wrapping it as `Mootx01Setup.app` |

Test suites, Swift Testing:

- `Tests/Mootx01SetupTests/ConvergenceDepthTests.swift`, suite
  `"SetupViewModel convergence depth"`, 34 tests. They pin `isAlreadyWired`,
  `clientItems(for:homeDirectory:)`, `convergenceDepth`, `convergenceGroups`,
  `convergenceOutcome(from:)`, `runConvergence`,
  `convergenceMessageLines(for:bundle:locale:)`, the `en.lproj` keys, and
  `SetupStrings.locate(candidates:)`. Plugin state is read from a temporary
  home directory that each test creates, so no test reads the real `~/.claude`
  or `~/.codex`. None spawns `mootx01`: the `runConvergence` tests inject a
  recording install.

| Test method | Pins |
|---|---|
| `directClaudeEntryAloneIsAlreadyWired` | `isAlreadyWired`: claude-code with a direct entry and no plugin is already wired |
| `pluginOwnedClaudeCodeIsAlreadyWired` | `isAlreadyWired`: claude-code plugin installed and enabled, no direct entry |
| `emptyHomeIsNotAlreadyWired` | `isAlreadyWired`: neither signal, so claude-code and codex are not already wired |
| `pluginOwnedClientItemIsAlreadyWiredAndDeselected` | `clientItems`: a plugin-owned row is already wired and not preselected |
| `detectedUnwiredClientItemIsSelected` | `clientItems`: a detected row with no direct entry or owning plugin is preselected |
| `claudeCodePluginInstalledAndEnabledIsPlugin` | `convergenceDepth`: claude-code plugin installed and enabled gives plugin depth |
| `emptyHomeIsServerForClaudeCodeAndCodex` | `convergenceDepth`: empty home gives server depth for claude-code and codex |
| `groupsPutPluginFirstAndExcludeUnwired` | `convergenceGroups`: plugin group first, then server group; an unwired client is excluded |
| `serverGroupKeepsClientOrderAndPluginGroupOmitted` | `convergenceGroups`: input order kept within a group; no plugin group when no client is plugin-owned |
| `serverGroupOmittedWhenEmpty` | `convergenceGroups`: only plugin-owned clients wired, so the server group is omitted |
| `pluginOwnedOnlyClientIsTargetInPluginGroup` | `convergenceTargetIDs` includes a plugin-owned client; `convergenceGroups` places it in the plugin group |
| `nothingWiredIsNoGroups` | `convergenceGroups`: nothing wired gives no groups |
| `everyRunOkIsReinstalledInGroupOrder` | `convergenceOutcome(from:)`: every run ok gives `.reinstalled`, clients in group order with their depths |
| `oneFailedRunIsIssue` | `convergenceOutcome(from:)`: one run, failing, gives `.issue` with its failed lines |
| `twoFailedRunsConcatenateInRunOrder` | `convergenceOutcome(from:)`: two runs, both failing, give `.issue` with the failed lines of each, in run order |
| `noRunsIsReinstalledWithNoClients` | `convergenceOutcome(from:)`: zero runs give `.reinstalled` with no clients |
| `pluginOkServerFailedIsPartial` | `convergenceOutcome(from:)`: plugin run ok, server run failed, gives `.partial` with the plugin client and the server lines |
| `pluginFailedServerOkIsPartial` | `convergenceOutcome(from:)`: plugin run failed, server run ok, gives `.partial` with the server clients and the plugin lines |
| `partialKeepsOkClientsInGroupOrderAndFailuresInRunOrder` | `convergenceOutcome(from:)`: `.partial` over three runs keeps ok clients in group order and failed lines of every failed run in run order |
| `convergenceRunsEachGroupsOwnDepthInOrder` | `runConvergence`: plugin group then server group, each with its own mode, ids and names |
| `convergencePassesVaultOffToEveryRun` | `runConvergence`: `vaultOff: true` reaches every injected install |
| `convergenceRunsGroupsSequentially` | `runConvergence`: each install's end comes before the next install starts |
| `convergenceInstallFailureBecomesIssue` | `runConvergence`: every injected install fails, giving `.issue` with the failure lines; the other group still runs |
| `convergencePluginOkServerFailedIsPartial` | `runConvergence`: plugin install ok, server install fails, in plugin-then-server order: `.partial` with the plugin client and the server lines |
| `convergencePluginFailedServerOkIsPartial` | `runConvergence`: plugin install fails, server install ok, in plugin-then-server order: `.partial` with the server clients and the plugin lines |
| `reinstalledTwoClientsRendersList` | `convergenceMessageLines`: reinstalled, two clients: names joined as a list with their depths, then the hint |
| `reinstalledOneClientRendersEntry` | `convergenceMessageLines`: reinstalled, one client: the single entry, then the hint |
| `reinstalledSkillsDepthRendersSkills` | `convergenceMessageLines`: reinstalled at skills depth renders the word skills in parentheses |
| `issueLinesPassThroughVerbatim` | `convergenceMessageLines`: issue, the header, then the CLI lines verbatim |
| `partialRendersReinstalledThenIssue` | `convergenceMessageLines`: `.partial`, the reinstalled summary and hint, then the issue header and lines |
| `missingStringTableUsesEnglishDefaults` | `convergenceMessageLines`: a bundle without `Localizable.strings` renders the English success and issue defaults |
| `everyKeyResolvesInEnglishTable` | every convergence, install and setup key resolves in `en.lproj/Localizable.strings`; `setup.selecting.detected` is present in `en.lproj/Localizable.stringsdict` |
| `locateReturnsFirstExistingBundle` | `SetupStrings.locate`: skips nil and missing candidates and returns the first real bundle |
| `locateReturnsNilWhenNothingExists` | `SetupStrings.locate`: `nil` when no candidate exists |

- `Tests/Mootx01SetupTests/SetupViewModelTests.swift`, suite
  `"SetupViewModel convergence targeting"`, seven tests, all on
  `convergenceTargetIDs(for:)`. None spawns `mootx01`.

| Test method | Pins |
|---|---|
| `alreadyWiredIncludedRegardlessOfSelection` | already-wired rows are targeted, selected or not |
| `newUnselectedClientNotIncluded` | a detected, unwired, unselected row is not targeted |
| `selectedButNotYetWiredClientNotIncluded` | a selected, unwired row is left to Connect |
| `nothingDetectedConvergesNothing` | no detected rows, no targets |
| `mixedFixtureTargetsOnlyAlreadyWired` | only already-wired rows in a mixed list |
| `multipleAlreadyWiredClientsAllTargeted` | every already-wired row, in order |
| `emptyClientListConvergesNothing` | empty input, empty output |

- `Tests/Mootx01SetupTests/SetupTextTests.swift`, suite
  `"SetupText display strings"`, five tests, all on `SetupText`. Fixture
  bundles are temporary directories that each test creates and removes.

| Test method | Pins |
|---|---|
| `eachCaseResolvesItsOwnKey` | all 22 cases read their own key from a fixture table |
| `emptyBundleRendersEnglishDefaults` | the English defaults when the bundle has no table; each `en.lproj` value equals its default; the vector table lists every case |
| `stringsdictRendersEnglishPlurals` | the shipped stringsdict drives `1 client detected` and `2 clients detected` |
| `detectedClientsReadsStringsdict` | a fixture stringsdict's distinct one and other forms drive the render |
| `noStringsdictPluralRendersEnglish` | with no stringsdict the plural still renders English |

Together the three suites hold 46 tests (34 in `ConvergenceDepthTests`, 7 in
`SetupViewModelTests`, 5 in `SetupTextTests`).

`runConvergence` is covered with an injected install, so the run loop's
per-group mode, order, vault flag, sequential completion and failure handling
are pinned. No test covers real subprocess execution, `runInstall`,
`readDaemonVaultPosture` (the plist read), `convergeAlreadyWired` (the Task,
the outcome assignment, the logging and its phase behaviour), `install()`, or
any view.
