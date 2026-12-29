---
title: Mootx01-Setup Specification
version: 0.5.1
status: active
date: 2026-12-09
description: Behavioural contract of the macOS setup assistant (apps/Mootx01-Setup), the single-window app the .pkg installer launches to wire MCP clients through `mootx01 install`, including its background convergence of already-wired clients, which re-runs without prompting and reports the outcome in the window.
spec_type: app
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOTX01_SETUP_INTERFACE.md (launch contract, subprocess contract, files read, products, types, tests)
  - docs/reference/INSTALLER_INTERFACE.md (the `mootx01 install` command and the MootInstallerCore library the app is built on)
  - docs/start-here/INSTALL_SURFACE.md (the .pkg route and the install flags as a user sees them)
---

# Mootx01-Setup Specification

## 1. Purpose

Mootx01-Setup is the macOS setup assistant: a single-window SwiftUI app that
the `.pkg` installer launches for the user who owns the home directory once
the payload is placed. It does three things:

1. **Detect.** It lists every MCP client the installer supports, marking which
   are present on this machine and which are already wired: those that carry
   a direct mootx01 entry, and those whose mootx01 plugin owns the connection.
2. **Connect.** It lets the user choose clients and an integration depth, and
   runs `mootx01 install` for that choice.
3. **Converge.** It re-runs `mootx01 install`, without prompting, for every
   client that is already wired, at the depth that client already has: `plugin`
   where the mootx01 plugin owns its connection, `server` otherwise. The outcome
   is reported in the window, so an upgrade through the `.pkg` reaches
   convergence even when the user clicks Skip, and no client's depth is raised
   without the user being told.

The governing invariant, which every rule below serves:

> **The CLI does the work.** The app is a projection of `mootx01 install`. It
> carries no client-wiring, plugin, skill, permission or daemon logic of its
> own. Every write the app causes is made by the `mootx01` subprocess.

The code states this intent: "The CLI is the single source of truth for a
complete install … Do not reimplement those steps here: a copy drifts from the
CLI" (`SetupViewModel.swift:341-344`).

This SPEC states what the code does. Where the code states an intent of its
own, in a comment or in its structure, the SPEC cites that line. Where the
intended behaviour is not stated anywhere, the question is listed under
§ 10, Ruling needed, rather than written as a requirement.

The app is macOS only and has no Rust port. The Windows installer
(`distribution/windows/mootx01-setup.iss`) is the nearest counterpart and is
specified separately.

## 2. Launch

- **S-1.** The `.pkg` postinstall step places `Mootx01Setup.app` in
  `~/.mootx01/`, copying it as the installing user: the user who owns
  `$HOME`, or, only when that owner cannot be determined, the owner of
  `/dev/console`. It does not place the app when that user is empty or
  `root`, when the staged app is a symlink or not a directory, or when
  `~/.mootx01` or `~/.mootx01/Mootx01Setup.app` is a symlink or exists as
  something other than a directory. Root writes nothing in the home and runs
  no `chown` there: a leftover owned by another user is not repaired, and the
  step prints a notice naming the `chown` to run before installing again. It
  places the app independently of the CLI: the app is placed even when the
  CLI is not (see BUG-5). It then opens the app in the background, best
  effort, as the installing user. It opens the app only when the placed app
  directory exists and is not a symlink, and that user is not `root`. A
  failed launch does not fail the install; the user can run
  `mootx01 install` from a terminal instead.
- **S-2.** The app may also be opened by hand at any time. It takes no
  arguments and behaves identically however it was opened.
- **S-3.** The app opens one window. Detection (§ 3) starts when the window
  appears.

## 3. Detection

- **S-4.** Detection walks `MCPClients.supported` in registry order and
  produces one row per client, including clients that are not present.
- **S-5.** For each client it records two facts, both read from disk through
  MootInstallerCore and never written: **detected**
  (`MCPClient.isPresent(homeDirectory:)`) and **already wired**, decided by
  `SetupViewModel.isAlreadyWired(_:homeDirectory:)`. A client is already wired
  when either of two things holds:
  - its configuration file carries a **direct** `mootx01` server entry
    (`MCPClient.wired(homeDirectory:)`): the server key in a JSON config, the
    `[mcp_servers.<name>]` header in a TOML config, the server entry in a YAML
    config, or, for Continue, the existence of its per-server file; or
  - the mootx01 plugin owns its connection, by
    `PluginDetector.ownsConnection(clientID:homeDirectory:)`, the same predicate
    the convergence depth uses (S-11). The CLI writes no direct entry for such a
    connection, so the plugin is the only record of it.

  Detection and wiring are separate facts. A plugin-owned claude-code client
  whose `~/.claude.json` does not exist is not detected, yet it is already
  wired; the row shows Already connected and the Not found badge together.
  A plugin that is installed but disabled does not own the connection, so
  the client is not wired by it.
- **S-6.** **Pre-selection.** A client is selected on entry exactly when it is
  detected and not already wired (S-5). The code states the intent:
  "Builds rows from the supplied home, preselecting only detected clients
  without a direct entry or an owning plugin"
  (`clientItems(for:homeDirectory:)`, `SetupViewModel.swift:162-163`).
  A plugin-owned client is already wired, so it is not pre-selected.
- **S-7.** When detection finishes the window moves to selection (§ 5) and,
  in the same step, starts background convergence (§ 4).

## 4. Background convergence

- **S-8.** **Targets.** The convergence targets are the ids of every
  already-wired client (S-5), in registry order, regardless of selection or
  detection state. The decision is a pure function of the detected rows
  (`SetupViewModel.convergenceTargetIDs(for:)`), is test-pinned, and is the
  selection that `convergenceGroups` groups. A plugin-owned client is one of
  these targets, in the plugin group (S-11).
- **S-9.** When there are no targets (a first install), convergence does
  nothing.
- **S-10.** Otherwise the app groups the targets by depth (S-11) and runs
  `mootx01 install` subprocesses for them, one per non-empty group: the plugin
  group first, then the server group. The groups run one after the other, never
  concurrently, because concurrent installs would race on `settings.json`, the
  daemon plist and launchd (`SetupViewModel.swift:278-279`). The sequential loop
  is held by `runConvergence` (`SetupViewModel.swift:281-293`), which awaits
  each group's install before it starts the next. Each run is
  described in § 6. The run starts immediately and is independent of anything
  the user does next: Skip, Connect, or leaving the window open. The code
  states the purpose: "Refresh direct-entry and plugin-owned connections
  without prompting" (`SetupViewModel.swift:142`).
- **S-11.** **Depth per client, and what each run carries.**
  - **Depth.** Each target runs at the depth
    `SetupViewModel.convergenceDepth(forClientID:homeDirectory:)` returns. It
    reads only the disk:
    - `plugin` when `PluginDetector.ownsConnection(clientID:homeDirectory:)`
      (MootInstallerCore, `MCPEntryClassifier.swift`, exported as
      INSTALLER_INTERFACE 2.45.0) reports that the client's plugin owns the
      connection. The app calls the export and holds no copy of the
      client-to-plugin map (ruling S-53; per K-554).
    - `server` otherwise.
    - The same predicate decides whether a client is already wired at
      detection (S-5), so a client that converges at `plugin` is one the window
      showed as already connected.
    - `claude-code` is owned when the `mootx01@mootx01` plugin is both installed
      (`~/.claude/plugins/installed_plugins.json`, `PluginDetector.isPluginInstalled`)
      and enabled (`~/.claude/settings.json`, `enabledPlugins`,
      `PluginDetector.isPluginEnabled`). Both conditions are required because
      the CLI gates the same way (the `ownsConnection(clientID:)` check in
      `InstallCommand.run`): an installed plugin that is disabled does not own
      the connection, and a `plugin` reinstall would re-enable it.
    - `codex` is owned when `PluginDetector.ownsCodexConnection` reports that
      `~/.codex/config.toml` enables `mootx01@mootx01` (`isCodexPluginEnabled`)
      and that `~/.codex/plugins/cache` holds an installed manifest for it
      (`codexInstalledVersion`).
    - Every client the predicate does not own runs at `server`. The app never
      converges a client at `skills`. It cannot tell a `server` install from a
      `skills` install, so a client installed at `skills` is reinstalled at
      `server`. The ruling settles that as `server` (ruling R-94).
  - **Vault posture.** If the resident daemon's LaunchAgent plist records
    `MOOTX01_VAULT=0` under `EnvironmentVariables`, every background run passes
    `--vault-off`. A missing or unreadable plist, or any other value, is read
    as vault-on and no vault flag is passed. The code states the intent: "so
    convergence does not silently re-enable vault tools"
    (`SetupViewModel.swift:301-303`). The posture is read once, before the
    first group runs (`SetupViewModel.swift:304`).
  - **Trade-off of server depth.** At `server` the CLI does not refresh the
    plugin package or the canonical `SKILL.md`, because `server` is MCP wiring
    only (`apps/mootx01/Sources/MootInstallerCore/DepthInstaller+Apply.swift:54`).
    A client that stays at `server` keeps the payload it had.
  - **Plugin group scope.** Targets are the already-wired clients (S-8), and a
    plugin-owned client is already wired whether or not it keeps a direct entry.
    The plugin group therefore holds every target whose plugin owns its
    connection, and the server group holds the other targets.
- **S-12.** The convergence outcome is the typed `ConvergenceOutcome`, stored in
  `convergenceOutcome`, separate from the interactive outcome (§ 5), so the two
  never conflate. A run has failed when its failure lines are not empty. The
  outcome has three cases:
  - `.reinstalled`, one entry per client of every group, each with its display
    name and depth, in group order. It is produced when no run failed, and
    also when there are no runs.
  - `.issue`, the failure lines of § 6.4 of every failed run, in run order. It
    is produced when every run failed.
  - `.partial`, two lists. `reinstalled` holds the clients of each run that
    succeeded, in group order, with their depths. `issue` holds the failure
    lines of each failed run, in run order. It is produced when some runs
    succeeded and some failed (ruling S-54, settled by the documents).

  Convergence never changes the window's phase.
- **S-13.** The convergence outcome is shown in the window, on the selecting
  screen and on the complete screen. `SetupView` renders the lines of
  `SetupViewModel.convergenceMessage` in `convergenceMessageView`, shown at
  `SetupView.swift:115-118` and `:195-197`, and only when there are lines.
  - **Success:** `reinstalled match existing settings: <list>`, where `<list>`
    is each client as `<name> (<depth>)` joined by a locale-aware
    `ListFormatter`, followed by `run mootx01 install to change settings level`.
  - **Issue:** `Could not reinstall existing connections:`, followed by the
    failure lines verbatim.
  - **Partial:** the Success lines for the reinstalled clients, followed by the
    Issue header and the failure lines of the failed runs. A window with a
    partial outcome shows both, so every client of a group that succeeded is
    named. A group whose subprocess exits non-zero is reported only through
    its failure lines.
  - Full success shows only the Success lines; full failure shows only the Issue
    lines.
  - **Localization.** Every label in the window is read through `SetupText`
    (`Sources/Mootx01Setup/SetupText.swift`). Each case resolves a key in
    `Sources/Mootx01Setup/Resources/en.lproj/Localizable.strings` with
    `String(localized:defaultValue:bundle:locale:)`. The convergence lines use
    the `setup.convergence.*` keys in the same table. The footer's client count
    is the one plural, `setup.selecting.detected`, in
    `Resources/en.lproj/Localizable.stringsdict` (S-16). The quoted wording in
    Success and Issue is the English text of those keys. Client names are not
    localized; they come from the client's display name.
    The keys resolve through `SetupStrings.bundle` (`SetupStrings.swift:24-27`), not
    `Bundle.module`: the native accessor fatal-errors when its probes miss, so
    the app searches its own `Resources` first and falls back to the main bundle
    (`SetupStrings.swift:19-23`). `distribution/macos/build-pkg.sh:312-315` copies
    the SwiftPM resource bundle into `Contents/Resources`. The locale is passed
    in: `convergenceMessage` supplies `.current`, and `SetupText.resolve` and
    `SetupText.detectedClients` default to `.current` when the views call them.
  - **Log.** A failure is also written to the OSLog log, subsystem
    `com.mootx01.kit`, category `Mootx01Setup` (`SetupViewModel.swift:106`,
    `:313-314`). The failure lines are interpolated with default OSLog
    privacy, so a shipped log shows them redacted as `<private>`; CLI output can
    carry home-directory paths. The window shows the lines in full.

## 5. Selection and Connect

- **S-14.** The selection screen shows every row. Undetected rows are dimmed.
  A row shows **Installed** or **Not found**, plus **Already connected** when
  wired (S-5). The badge text is read through `SetupText` (`setup.client.*`);
  the bold words are its English text. Clicking a row toggles its selection;
  undetected rows remain toggleable.
- **S-15.** The user picks one integration depth for the whole run from
  **Server only**, **Skills** and **Full plugin**, mapped to `--mode server`,
  `--mode skills` and `--mode plugin`. The picker's heading (**Integration**)
  and its three choices are read through `SetupText` (`setup.selecting.integration`,
  `setup.selecting.depth.*`). The explanation shown under the picker is the
  `SetupText` hint for the chosen depth (`setup.selecting.hint.*`). The initial value is
  `InstallDepth.default`, which is `plugin`. The code states it so: "The
  picker preselects the fullest integration (`InstallDepth.default`) and the
  user confirms or changes it before Connect installs anything"
  (`SetupViewModel.swift:72-75`).
- **S-16.** The footer counts detected clients, or says none were detected.
  The count is `SetupText.detectedClients`, whose plural comes from the
  `one` and `other` forms of `setup.selecting.detected` in
  `Localizable.stringsdict` (1 client detected; 2 clients detected). Zero
  detected shows `setup.selecting.noneDetected` (**No AI clients detected**)
  instead.
- **S-17.** **Skip** quits the app. It does not cancel background
  convergence that is already running as a separate process.
- **S-18.** **Connect** is enabled when at least one row is selected. It moves
  the window to the installing phase and runs one `mootx01 install`
  subprocess (§ 6) for every selected client at the chosen depth. Selecting
  an already-wired client re-wires it at that depth; that is the user's
  explicit choice.
- **S-19.** **Vault posture on Connect.** The interactive run never passes
  `--vault-off` (`SetupViewModel.swift:354-355`), whatever the daemon plist
  records. The observable effect is BUG-1: a vault-off user who clicks
  Connect is switched to vault-on. Whether Connect should carry the recorded
  posture as convergence does is open: § 10, R-1.
- **S-20.** When the run returns, the window shows the completion screen,
  titled **Setup Complete** with a green checkmark: the display names § 6.4
  returned, or the failure lines of § 6.4, then a reminder to restart the AI
  clients. **Done** quits.
- **S-21.** **Error phase.** The app has an error phase,
  `SetupPhase.error(String)` (`SetupViewModel.swift:21`), with its own screen
  and a **Close** action (`SetupView.swift:235-266`). Nothing assigns it: the
  phase is never entered, and a run that connected nothing also lands on
  **Setup Complete** (BUG-3). What should enter the error phase is open:
  § 10, R-3.

## 6. The `mootx01 install` subprocess

The flag semantics belong to the CLI; see INSTALLER_INTERFACE.md for the
command surface and INSTALL_SURFACE.md for the flags as a user sees them.
This section states only how the app uses them.

### 6.1 Which binary

- **S-22.** The app resolves the CLI at
  `MootPaths.installedBinaryURL(homeDirectory:)` (`~/.mootx01/bin/mootx01`),
  which the `.pkg` normally places before it opens the app.
- **S-23.** The app must never execute a binary that is not the `mootx01`
  CLI; doing so is BUG-5. Grounding: "Wiring runs the CLI `mootx01 install` as
  a subprocess" (`SetupViewModel.swift:4-5`) and "The CLI is the single source
  of truth for a complete install" (`SetupViewModel.swift:341-342`). What the
  app should do when no CLI is at that path is open: § 10, R-4.

### 6.2 Arguments

- **S-24.** Every run, interactive or background, passes exactly:

  ```
  install --target <ids> --mode <server|skills|plugin> --yes [--vault-off]
  ```

  `<ids>` is the client ids joined with `,` and no spaces. `--yes` makes the
  run non-interactive. `--vault-off` is present only on the background run,
  under S-11. The app never passes `--vault-on`, `--location`, permission
  flags, `--subject-rider-off`, `--reuse-db`, `--replace-db`, or any daemon,
  manager, placement or encryption flag; those take the CLI's defaults.
  `--replace-db` is destructive: under `--yes` it would move an existing
  estate and its history to the Trash without asking, so the app passing it
  would delete the user's estate with no prompt.

### 6.3 Execution

- **S-25.** The subprocess never runs on the main actor: a blocking wait there
  froze the window for the length of the install
  (`SetupViewModel.swift:346-347`).
- **S-26.** Standard output and standard error share one pipe. The app reads
  the pipe to end of file before it waits for the process to exit, so a full
  pipe cannot deadlock the child (`SetupViewModel.swift:390-391`).
- **S-27.** No timeout is applied; the app waits for the CLI to exit.
- **S-28.** The interactive run and the background run are independent
  processes and the app does not serialise them. When the user selects an
  already-wired client, both runs target it at once; ordering between them
  is whatever the CLI does with concurrent installs.

### 6.4 Result

- **S-29.** Exit status 0 means the CLI finished, not that every client was
  wired. `mootx01 install` exits 0 when a client's wiring fails (the client is
  listed as skipped) and when a client's depth install fails (the failure is
  only printed). On exit 0 the result is the display names of every requested
  client, so a client the CLI skipped is reported as connected (BUG-6).
- **S-30.** Non-zero exit status `N`: nothing is reported as connected; the
  failure lines are `mootx01 install exited N` followed by the last six
  non-empty lines of the combined output.
- **S-31.** The process cannot be started: nothing is reported as connected;
  the failure line is `Could not run mootx01 install: ` followed by the
  system's description of the error.

## 7. Files read

- **S-32.** The app reads, and never writes:
  - the resident daemon LaunchAgent plist,
    `~/Library/LaunchAgents/<daemon label>.plist`, for `MOOTX01_VAULT`;
  - each supported client's detection path and configuration file, through
    `isPresent` / `wired`;
  - the existence of the placed CLI binary;
  - the CLI's ownership inputs, read through `PluginDetector` at detection, for
    the already-wired check (S-5), and again for convergence depth (S-11):
    `~/.claude/plugins/installed_plugins.json` and
    `~/.claude/settings.json` (`enabledPlugins`) for Claude Code;
    `~/.codex/config.toml` and the `~/.codex/plugins/cache` directory for Codex;
  - the resident daemon's port file, `daemon.port` in the product's
    Application Support directory, through
    `MootPaths.resolvedResidentPort(dataDir:)` (falls back to port 4242).
    Nothing uses the value: see Known defects, BUG-4.
- **S-33.** The daemon plist path is the one MootInstallerCore derives from
  the product identity, `MootPaths.daemonPlistURL(homeDirectory:)`. See
  Conformance note C-1.

## 8. Invariants

1. **The CLI does the work** (§ 1). Anything an install needs goes into
   `mootx01 install`, not into this app.
2. **Off the main actor** (S-25).
3. **Drain before wait** (S-26).
4. **Depth preservation** (R-94). Already-wired clients are never pre-selected
   (S-6) and are re-converged on every launch without prompting (S-8 to S-10),
   each at the depth its plugin ownership shows (S-11), at its recorded vault
   posture (S-11). A client counts as already wired when it has a direct entry
   or its plugin owns its connection (S-5). No client is raised to `plugin`
   silently: a client gets `plugin` only where the plugin owns its connection,
   and the window states the depth it was given (S-13).
5. **Convergence carries the recorded vault posture** (S-11). Connect does
   not (S-19, R-1).
6. **Only the CLI is executed** (S-22, S-23), grounded in
   `SetupViewModel.swift:341-344` ("The CLI is the single source of truth for
   a complete install … Do not reimplement those steps here").
7. **Build and test through make.** `make test-one DIR=apps/Mootx01-Setup`
   and `make pkg`; see MOOTX01_SETUP_INTERFACE.md § 5.

## 9. Known defects

Each entry is a place where the code's behaviour contradicts an intent the
code itself states, cited, or tells the user something that is not so. Line
numbers are against `apps/Mootx01-Setup/Sources/Mootx01Setup/` unless a path
is given. Behaviour whose intent nobody has stated is not a defect; it is
listed in § 10.

- **BUG-1: Connect switches a vault-off user to vault-on.** `install()`
  calls `runInstall` without `vaultOff` (`SetupViewModel.swift:354-355`), so
  the parameter takes its default `false` (`SetupViewModel.swift:377`) and no
  `--vault-off` is passed. The CLI treats neither vault flag as vault-on, so
  a vault-off user who clicks Connect is switched to vault-on, the outcome
  the convergence comment exists to prevent ("so convergence does not silently
  re-enable vault tools", `SetupViewModel.swift:301-303`). Only the background
  pass reads the posture (`SetupViewModel.swift:304`). The intended Connect
  behaviour is R-1.
- **BUG-2: resolved by R-94; not a defect.** Convergence keeps each client at
  the depth its plugin ownership shows (S-11): `plugin` where the plugin owns
  the connection, `server` otherwise. The window reports the depth given
  (S-13). Ruling R-94 closes R-2.
- **BUG-3: The error phase is unreachable and a failed run reads as
  complete.**
  - `SetupPhase.error` (`SetupViewModel.swift:21`) is never assigned, so the
    error screen (`SetupView.swift:235-266`) is unreachable. A run that
    connected nothing still lands on **Setup Complete** with a green
    checkmark (`SetupView.swift:168-170`), with the failure lines beneath it
    (`SetupView.swift:185-193`).
    What should enter the error phase is R-3.
  - `selectAll()` (`SetupViewModel.swift:326-330`) has no caller; no control
    selects every detected client.
- **BUG-4: The daemon URL is resolved and never used.** `daemonURL`
  (`SetupViewModel.swift:105`) is built from the port file at init
  (`SetupViewModel.swift:127-131`) and never read. The comment at `:127-128`
  says it is stored and never read.
- **BUG-5: The CLI fallback executes the setup assistant itself, which
  recurses.** When `~/.mootx01/bin/mootx01` is absent, `init()` falls back
  to `Bundle.main.executablePath` (`SetupViewModel.swift:120-124`), which is
  the `Mootx01Setup` executable, not the CLI, in every build. `runInstall`
  then launches a second copy of the app with `install` arguments, which the
  app ignores, and waits on it without a timeout (S-27), so the run hangs
  until that copy quits. The child copy cannot find the CLI either, so its
  own `detect()` → `convergeAlreadyWired()` spawns a further copy whenever
  any client is wired, and so on. The path is reachable in production: the
  `.pkg` places and opens the app even when it skips placing the CLI, for
  example when the staged `bin/` is a symlink (S-1). The comment at
  `SetupViewModel.swift:121-123` states this: the fallback is "this app's own
  executable, not the CLI", and it names BUG-5 and R-4. Violates S-23.
- **BUG-6: Exit 0 reports every requested client as connected.** On exit 0
  `runInstall` returns every requested display name
  (`SetupViewModel.swift:395-396`). `mootx01 install` exits 0 when a client's
  wiring fails: the client goes to its skipped list
  (`apps/mootx01/Sources/mootx01/Commands/InstallCommand.swift:322-324`,
  printed at `:386-387`), and a depth failure is only printed (`:462-464`).
  A client the CLI skipped is shown on **Setup Complete** as connected.
- **BUG-7: A plugin-owned connection read as not wired. CLOSED by ruling S-53
  (version 0.4.0).** Found by reading the code; not reproduced by running it.
  `MCPClient.wired(homeDirectory:)` checks only the direct config entry
  (`apps/mootx01/Sources/MootInstallerCore/MCPClient+Config.swift:43-73`). When
  the mootx01 plugin owns the Claude Code or Codex connection, `mootx01 install`
  writes no direct entry and removes a prior default one through
  `Installer.dedupeDirectEntry` (outcome `.removedOursDefault`). A client whose
  connection the plugin owns was therefore read as unwired: it was pre-selected
  (S-6), it got no **Already connected** badge (S-14), and it was left out of
  convergence (S-8). That contradicted the app's own purpose, which is to show
  which clients are already wired (S-5, S-14) and to pre-select only
  detected clients that are not already wired.

  The closure: a plugin-owned client is already wired (S-5), by the same
  predicate convergence uses (S-11). It is not pre-selected, it shows
  **Already connected**, and it is a convergence target in the plugin group.
  `MCPClient.wired(homeDirectory:)` is unchanged, because it keeps its meaning
  for the CLI. The number BUG-7 is kept.

### Conformance note

- **C-1: Hand-built plist path.** `readDaemonVaultPosture(home:)` builds
  `Library/LaunchAgents/com.mootx01.daemon.plist` by hand
  (`SetupViewModel.swift:365-366`) instead of calling
  `MootPaths.daemonPlistURL(homeDirectory:)`
  (`apps/mootx01/Sources/MootInstallerCore/MootPaths+Daemon.swift:19`), which derives
  the label from `MootProductIdentity.Services.daemonLabel`
  (`MootPaths+Daemon.swift:13`). The two agree today; they diverge the day the label
  changes. S-33 names the derived path as the contract.

## 10. Ruling needed

Questions where the code does one thing and no comment, structure or record
states what it should do. Each needs a maintainer ruling before it can
become a requirement.

- **R-1: Vault posture on Connect** (S-19, BUG-1). Connect never passes
  `--vault-off`, so a vault-off user who clicks Connect becomes vault-on.
  Should the interactive run carry the recorded `MOOTX01_VAULT=0` posture as
  convergence does (`SetupViewModel.swift:301-304`), or is a Connect click
  meant to reset the posture to the CLI default?
- **R-2: Depth on convergence. Closed by R-94** (ruling R-94, Bob,
  2026-10-18). Convergence keeps each already-wired client at its plugin or
  server depth (S-11): `plugin` where the plugin owns the connection, `server`
  otherwise. The ruling gives `server` for a client that could be `server` or
  `skills`, since the CLI cannot tell them apart. The window states the depth
  each client was given and the hint to run `mootx01 install` to change it
  (S-13). The depth is read by `PluginDetector.ownsConnection(clientID:homeDirectory:)`,
  which is also the predicate that marks a client already wired (S-5), the
  seam through which BUG-7 is closed (ruling S-53).
- **R-3: Error phase trigger** (S-21, BUG-3). The error phase and its screen
  exist and nothing enters them. Which outcomes should: a non-zero exit, a
  process that cannot start, a run that connected nothing, a missing CLI?
- **R-4: Missing CLI** (S-23, BUG-5). When no CLI is at
  `~/.mootx01/bin/mootx01`, what should the app do: show an error and run
  nothing, look elsewhere, or something else?
