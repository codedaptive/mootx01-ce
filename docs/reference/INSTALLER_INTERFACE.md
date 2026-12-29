---
title: Installer Interface
status: draft
version: 30.0.0
date: 2026-12-28
description: Public API surface of the MootInstallerCore and MootEstateOpen libraries (Swift) and their Rust twin modules, plus the install-family command contracts (install, uninstall, upgrade, enable/disable, db, models) of the mootx01 CLI.
spec_type: kit
authors: MOOTx01 maintainers
package: Installer
languages: [swift, rust]  # MootInstallerCore is a Swift library; its Rust twins are modules under apps/mootx01/rust/src/core and rust/src/commands
relates_to:
  - docs/reference/MOOTX01_CLI_SPEC.md
  - docs/reference/MOOTX01_CLI_INTERFACE.md
  - docs/reference/GENIUSLOCUSKIT_INTERFACE.md
purpose: |
  Public API surface of the installer: the MootInstallerCore library
  (type signatures, method shapes, error enums), MootEstateOpen, their
  Rust twin modules, and the install-family `mootx01` command
  contracts. The companion SPEC document is MOOTX01_CLI_SPEC.md, which
  carries the behavioral contracts; the full command registry, argv
  dispatch, exit codes and the daemon executables are in
  MOOTX01_CLI_INTERFACE.md.
---

# Installer Interface

## Provider and worker preferences

The existing `mootx01 preference list/get/set` route accepts the typed
`runtime_memory_budget_bytes`, `feature_preference.<taskId>` and
`device_execution.<deviceId>.<taskId>` keys alongside legacy preferences.
The last two, like the switches, are rows of the estate preferences table
(2.37.0); `runtime_memory_budget_bytes` is a device file.
The GLK preference catalog owns validation and serialized values; callers do
not construct unvalidated provider-family configuration. Feature enablement is
shared policy, while local execution (`auto`, `local`, `defer`) and memory
allowance govern the device. Settings are observed through the existing duty
and activation paths. Public GLK `localWorkerChoices` discovery filters accepted
profiles against installed providers and local resource eligibility.

Model assets remain external to compiled binaries. App/CLI activation injects
supported providers and the common runtime; registry and result-receipt handling
do not download model weights. Worker selection uses accepted profiles rather
than parameter count. Receiving accepted facts or filing suggestions does not
require the producing model. The first-party daemon and Apple app compose the
derived-result sync storage and authenticated transport after schema admission.

A graphical cost/quality preset picker, automatic new architecture support,
qualified model download packages and real iOS/CloudKit deployment are not part
of this interface promotion. Native worker-child hosting is not an iOS option.
See the [GLK interface](GENIUSLOCUSKIT_INTERFACE.md) for typed values.

## § 1: Package layout

**Swift:** `apps/mootx01/`

`Package.swift` declares ten products:

| Product | Kind | Target | What it is |
|---|---|---|---|
| `MootEstateOpen` | library | `Sources/MootEstateOpen/` | The estate-open funnel (`EstateOpen`), shared by `MootInstallerCore`, `mootx01` and `MootCommunityDaemon` |
| `MootInstallerCore` | library | `Sources/MootInstallerCore/` | Install/uninstall logic, client detection and wiring, paths, permissions, harness and Codex memory, the daemon-bundle installer, the one-shot MCP transport (§ 2) |
| `mootx01` | executable | `Sources/mootx01/` | The CLI (`MootMain.swift` root command, `Commands/`) |
| `MootDaemonProvider` | library | `Sources/MootDaemonProvider/` | The edition-neutral signed daemon-provider substrate the daemon shells link |
| `MootCommunityDaemon` | library | `Sources/MootCommunityDaemon/` | The Community resident composition |
| `mootx01-daemon` | executable | `Sources/mootx01-daemon/` | The thin direct daemon shell over `MootDaemonProvider` |
| `mootx01-daemon-contract-host` | executable | `Sources/mootx01-daemon-contract-host/` | The headless contract-test daemon host; takes its root only in a debug build; a release build exits 1 |
| `mootai` | executable | `Sources/mootai/` | The model worker program |
| `MootDaemonFederation` | library | `Sources/MootDaemonFederation/` | Federation and sync service module. Pro/Enterprise only; absent from Community builds |
| `MootProductDock` | library | `Sources/MootProductDock/` | Resident ProductDock host. Pro/Enterprise only; absent from Community builds |

Two further targets are internal (no product): `MootAIProgram` and
`MootFactExtractorActivation`. The daemon products, the daemon bundle's shell
modes and `MootMain`'s full command registry are specified in
[MOOTX01_CLI_INTERFACE](MOOTX01_CLI_INTERFACE.md); this document covers
`MootInstallerCore`, `MootEstateOpen` and the install-family commands.

`MootInstallerCore` depends on `MootProductIdentity`, `EstateEncryption`,
`AriaMCP` (AriaMcpKit), `ServingLib` and `MootDaemonProvider`. `MootEstateOpen` depends on
`GeniusLocusKit`. The `mootx01` executable depends on swift-argument-parser
(CLI app exception: not a kit) plus in-repo products.

`MootInstallerCore` source files: `Installer.swift`, `Paths.swift`
(`MootPaths`, `DaemonBundle`), `ClientConfig.swift`, `AgentPicker.swift`,
`PermissionsWriter.swift`, `PermissionRepairHint.swift`, `HarnessMemory.swift`,
`CodexMemoryDisable.swift`, `CodexMemoryDisable+Outcome.swift`,
`CodexMemoryDisable+Failure.swift`, `CodexPluginInstaller.swift`, `InstallDepth.swift`,
`MCPEntryOwnership.swift`, `ClaudeDesktopExtension.swift`, `LaunchAgent.swift`,
`LaunchAgent+RestartEach.swift`, `LaunchAgent+StopJob.swift`,
`LaunchAgent+StopDaemonBundle.swift`, `UpgradeAgentsHold+Bundle.swift`,
`UpgradeAgentsHold+Launchd.swift`,
`PermissionsWriter+MigrationTarget.swift`,
`ProviderOwnershipProbe.swift`, `ProviderLastExit.swift`, `ProcessIdentity.swift`,
`ResidentMarker.swift`, `ResidentFinding.swift`, `ResidentDaemonQuiesce.swift`,
`UpgradeAgentsHold.swift`, `ServePortHunt.swift`,
`ArgvDispatch.swift`, `BotLink.swift`, `McpOneShot.swift`, `DataRetention.swift`,
`ReleaseDownloader.swift`, `UpdateAdvisor.swift`, `EstateEncryptionAliases.swift`,
and `Generated/` (`EmbeddedArtifactsV2`, `RequiredModelsList`).

Tests: `Tests/MootInstallerCoreTests/` (library), `Tests/Mootx01CLITests/`
(executable), plus one test target per daemon library.

**Rust:** `apps/mootx01/rust/`, the Rust vertical that ships on Linux and
Windows. It reimplements the same `mootx01` CLI natively (no FFI), including
`install`/`uninstall` (`src/commands/install.rs`, `src/core/clients.rs`), and
wires the **same 12 MCP clients** with the same behavior as the Swift port
(detect each client, write its MCP config, grant tool permissions, back up
first). There is no Rust library named `MootInstallerCore`: each Swift type's
twin is a module under `src/core/` (or, for command-scoped logic, under
`src/commands/`), named beside the type in § 2. A type marked "Swift only" is
macOS host glue (launchd, code signing, the daemon bundle) with no Linux or
Windows counterpart; the Rust service registration is `core::service`
(systemd user units on Linux, scheduled tasks on Windows).
There is no conformance-vector gate here: this is OS host glue (client-config
wiring), not deterministic substrate compute (the same carve-out as LoopbackHTTP).
`moot-mgr` (the observer/manager console) ships in both ports: the **macOS** build is a SwiftUI
app, and the **Rust** build (`apps/moot-mgr/rust`, headless, shipping on Linux and Windows) is a
complete vertical that serves the same loopback web dashboard, read-API, and control channel. The
control channel is a Unix-domain socket (chmod 0600) on Linux/macOS and a named pipe (owner-only
ACL) on Windows. Only the macOS SwiftUI GUI is not ported: the headless host serves the same
language-neutral web dashboard assets on every platform.

## § 2: Public types

### `Installer`

Caseless-enum namespace for binary placement and for the install/uninstall
operations against an MCP client's config (JSON or JSONC, Codex TOML, Hermes
YAML, Continue's per-server YAML file).

`install` writes the client's entry. `daemonURL` is the resident daemon's
loopback endpoint (`MootPaths.residentEndpointURL`): a client that supports a
local HTTP entry is pointed at it, Claude Desktop gets the `mootx01-proxy`
stdio bridge, and `directStdio: true` writes a stdio `mootx01 serve` entry
instead of any HTTP entry (the install with no daemon). `vaultOff: true`
carries the vault-off posture into the written entry. `dedupeDirectEntry`
removes a direct entry that a plugin connection now owns, only when the entry
classifies as ours (`MCPEntryClassifier`); `uninstall` removes only our own
entry and reports a foreign one as `retainedForeign`. `backupExisting` copies a
config before any write, beside itself, as `<name>.bak-<YYYYMMDD-HHMMSS>`, the time
in UTC, in both ports (ADR 0135). A missing config has nothing to copy. When a copy
of that name is already there, it is kept and no second copy is made. When the copy
cannot be made, the call fails and the write does not happen. Rust: `core::merge` (`merge_into_json_config`,
`merge_into_toml_config`, `merge_into_toml_stdio_config`,
`merge_into_hermes_yaml`, `merge_into_hermes_stdio_yaml`, `write_continue_yaml`,
`write_continue_stdio_yaml`, `dedupe_direct_entry`, `remove_from_json_config_owned`,
`remove_from_toml_config`, `remove_from_hermes_yaml`, `JsonOwnershipOutcome`),
`core::depth::backup_existing`, binary placement `core::release::place_binary`.

```swift
public enum UninstallOutcome: Equatable, Sendable {
    case notPresent
    case removed
    case retainedForeign(reason: String, path: String)
}

public enum DirectEntryDedupeOutcome: Equatable, Sendable {
    case none
    case removedOursDefault
    case retainedForeign(reason: String, path: String)
}

public enum Installer {
    @discardableResult
    public static func placeBinary(sourcePath: String, homeDirectory: URL,
                                   force: Bool = false) throws -> String
    @discardableResult
    public static func placeMgrBinary(sourceMgrPath: String?,
                                      homeDirectory: URL) throws -> String?
    @discardableResult
    public static func placeMootAIBinary(sourcePath: String,
                                         homeDirectory: URL) throws -> String?   // nil when sourcePath does not exist
    public static func removePlacedBinary(installTree: URL) throws -> [URL]   // the launcher paths left because they are directories

    public static func install(
        client: MCPClient,
        binaryPath: String,
        daemonURL: String,
        homeDirectory: URL,
        workingDirectory: URL,
        local: Bool,
        directStdio: Bool = false,
        vaultOff: Bool = false
    ) throws

    @discardableResult
    public static func dedupeDirectEntry(client: MCPClient, homeDirectory: URL,
                                         workingDirectory: URL,
                                         local: Bool) throws -> DirectEntryDedupeOutcome
    public static func parallConfigPaths(client: MCPClient,
                                         homeDirectory: URL) -> [URL]

    public static func writeMOOTmd(
        homeDirectory: URL,
        local: Bool,
        workingDirectory: URL
    ) throws

    @discardableResult
    public static func uninstall(
        client: MCPClient,
        homeDirectory: URL,
        workingDirectory: URL,
        local: Bool
    ) throws -> UninstallOutcome

    public static func mergeIntoJSONConfig(at configURL: URL, client: MCPClient,
                                           binaryPath: String, daemonURL: String,
                                           directStdio: Bool = false,
                                           vaultOff: Bool = false) throws
    public static func mergeIntoTOMLConfig(at configURL: URL, client: MCPClient,
                                           binaryPath: String, daemonURL: String,
                                           directStdio: Bool = false,
                                           vaultOff: Bool = false) throws
    public static func removeFromTOMLConfig(at configURL: URL, serverName: String) throws
    public static func mergeIntoHermesYAML(at configURL: URL, serverName: String,
                                           binaryPath: String, url: String?,
                                           vaultOff: Bool = false) throws
    public static func removeFromHermesYAML(at configURL: URL, serverName: String) throws
    public static func backupExisting(at configURL: URL) throws

    public enum CodexDirectEntryCleanupOutcome: Equatable, Sendable {
        case pluginNotOwner
        case notPresent
        case retainedForeign(reason: String)
        case failed(message: String)
        case removed
    }
    public static func cleanupRedundantCodexDirectEntry(
        pluginID: String = "mootx01@mootx01",
        homeDirectory: URL
    ) -> CodexDirectEntryCleanupOutcome

    // PermissionRepairHint.swift: the one-line repair hint for a
    // permission-denied error on an installer path, nil for any other error.
    public static func permissionRepairHint(for error: Error,
                                            homeDirectory: URL) -> String?
}
```

### `MootPaths`

Install-side path constants: installed binaries and symlinks, client config
locations, launchd labels and plists, the logs directory, the resident
daemon's port file and the moot-mgr stats store. Estates are not located
here: the estate catalog (GeniusLocusKit `EstateCatalog`, spec
§ ESTATE_CATALOG) names every estate directory, and
`EstateCatalog.configurationDirectory` is the `dataDir` the two helpers
below take.

```swift
public enum MootPaths {
    public static let defaultOwnerIdentifier: String   // "mootx01-user"
    public static func localMCPConfigURL(workingDirectory: URL) -> URL
    public static func globalClaudeSettingsURL(homeDirectory: URL) -> URL
    public static func localClaudeSettingsURL(workingDirectory: URL) -> URL
    public static func installedBinaryDirURL(homeDirectory: URL) -> URL
    public static func installedBinaryURL(homeDirectory: URL) -> URL
    public static func localBinDirURL(homeDirectory: URL) -> URL
    public static func binarySymlinkURL(homeDirectory: URL) -> URL
    public static func proxySymlinkURL(homeDirectory: URL) -> URL
    public static func botLinkSymlinkURL(homeDirectory: URL) -> URL
    public static func installedMgrBinaryURL(homeDirectory: URL) -> URL
    public static func mgrSymlinkURL(homeDirectory: URL) -> URL
    public static func logsDirURL(homeDirectory: URL) -> URL
    public static let launchAgentLabel: String           // "com.mootx01.mgr"
    public static func launchAgentPlistURL(homeDirectory: URL) -> URL
    public static let daemonLabel: String                // "com.mootx01.daemon"
    public static func daemonPlistURL(homeDirectory: URL) -> URL
    public static func daemonStatsStoreDefault(dataDir: URL) -> String
    public static func daemonStatsStorePath(dataDir: URL) -> String
    public static let defaultResidentPort: Int           // 4242
    public static var residentEndpointURL: String
    public static func daemonPortFileURL(in dataDir: URL) -> URL
    public static func resolvedResidentPort(dataDir: URL) -> Int
}
```

Rust: the port-file helpers are `core::paths` (`daemon_port_file`,
`mgr_port_file`, `read_port_file`, `write_port_file`) and the resident port is
`core::daemon_client` (`DEFAULT_PORT` = 4242, `resolved_port`, `port_from_url`).
The launchd labels and plist paths are Swift only. The daemon provider bundle's
paths are `DaemonBundle` (§ Daemon bundle below).

### `MootProductIdentity.Settings` (R6 (2026-09-09))

A product-wide settings reader that loads `<config-dir>/config.json` and
returns typed values with defaults. Both `AriaResident.statsStorePath` /
Rust `stats_store_path` and both `ManagerConfig` defaults read through this
reader so the daemon and moot-mgr always agree on the stats-store path.

`mootx01 install` and `mootx01 upgrade` call `seedDefaultsIfAbsent` (the install
routine's first step, § Install routine and required models) to write the
default into `config.json` when the key is absent. The call is idempotent: a
second run with the key already set leaves the file untouched. A missing
`config.json` is created. An existing file the seeder refuses (it cannot be read,
or it fails the config readability rule, Swift `ConfigJSONText.readable` / Rust
`config_json::is_readable`, which refuses empty or whitespace-only text, text that
is not strict JSON, UTF-16 or a byte-order mark, a control byte, a trailing comma, a
repeated key, nesting past 64, or a number literal outside the bounds both parsers
agree on; or its root, or its `daemon` value, is not a JSON object) is left with every byte it had and the call
reports failure; the seeder never writes over content it cannot keep.

JSON shape: `{"daemon": {"stats_store": "<absolute-path>"}}`. Unknown keys
are silently ignored. An empty string for `stats_store` is treated as absent.

```swift
// MootProductIdentity.Settings (Swift)
public struct Settings: Sendable {
    public let daemonStatsStore: String?    // nil means absent → caller uses default
    public static func load(configurationDirectory: URL = ...) -> Settings
    @discardableResult
    public static func seedDefaultsIfAbsent(
        defaultStatsStorePath: String,
        configurationDirectory: URL = ...
    ) -> Bool
}
```

```rust
// moot_product_identity::settings (Rust)
pub struct ProductSettings { pub daemon_stats_store: Option<String> }
pub fn load(config_dir: &Path) -> ProductSettings
pub fn seed_defaults_if_absent(config_dir: &Path, default_stats_store_path: &str)
    -> io::Result<bool>   // Ok(true) = key already present; Ok(false) = file written;
                          // Err = I/O failure, including an existing config.json that could not
                          // be read (left untouched) or that the seeder refuses
```

**Writer.** `writeValues(_:inSection:configurationDirectory:)` (Swift, a
`[String: Value]` for any `Value: SettingValueConvertible`, throws `Settings.WriteError`) and `write_values(config_dir,
section, values)` (Rust, `&[(String, V)]` for any `V: Clone + Into<SettingValue>`, `Result<(), String>`) merge every
value, a string as a JSON string or a boolean as JSON `true` / `false`, at `<section>.<key>` into `config.json` in one write, preserving every
other key, and write the file atomically (a temporary sibling, then a rename): every
value is written or the file is unchanged. A missing file is created as `{}` first. Like
the seeder, a file whose root, or whose `section`, is not a JSON object is refused
and left unchanged; the reasons are the same in both ports (`config.json is not a
JSON object`, `config.json <section> is not a JSON object`, `config.json is
unreadable`, `config.json could not be written: ...`). `mootx01 models install`
writes the `fact_extraction` package keys through it.

**Release catalog key.** `models.release_catalog`: the URL of the model release
catalog, which lists per model the current weights ID, the file URLs, their sha256
values and the minimum app version. Swift `Settings.modelsReleaseCatalogURL`, Rust
`ProductSettings::models_release_catalog`; absent or empty reads the default
`Settings.defaultModelsReleaseCatalogURL` / `DEFAULT_MODELS_RELEASE_CATALOG`,
`https://github.com/codedaptive/mootx01-ce/releases/download/models-catalog/catalog.json`.
Nothing reads it to fetch yet; it is the seam a later model update reads.

```swift
// MootProductIdentity.Settings (Swift), additions
public let modelsReleaseCatalogURL: String
public static let defaultModelsReleaseCatalogURL: String
public struct WriteError: Error, Equatable, Sendable, CustomStringConvertible { public let reason: String }
public enum SettingValue: Sendable, Equatable { case string(String); case bool(Bool) }
public protocol SettingValueConvertible: Sendable { var settingValue: SettingValue { get } }
public static func writeValues<Value: SettingValueConvertible>(_ values: [String: Value], inSection section: String,
                               configurationDirectory: URL = ...) throws
```

```rust
// moot_product_identity::settings (Rust), additions
pub models_release_catalog: String              // a ProductSettings field
pub const DEFAULT_MODELS_RELEASE_CATALOG: &str
pub enum SettingValue { String(String), Bool(bool) }
pub fn write_values<V: Clone + Into<SettingValue>>(config_dir: &Path, section: &str, values: &[(String, V)]) -> Result<(), String>
```

**Seeder return-value divergence (intentional).** The Swift and Rust signatures differ:
- Swift returns `Bool`: `true` means the key was already present **or** the file was written
  successfully; `false` means the write failed **or** an existing `config.json` was refused and
  left untouched (it could not be read, fails the config readability rule, or its root or
  `daemon` value is not a JSON object; see § MootProductIdentity.Settings). Callers check `false` to detect failure.
- Rust returns `io::Result<bool>`: `Ok(true)` = key already present (no write),
  `Ok(false)` = file written; `Err(e)` = I/O failure, including an existing `config.json` that
  could not be read or was refused (left untouched). Callers match `Err` to detect failure.

Both ports surface a non-fatal warning to stderr when the seed fails (`mootx01: warning: could
not seed config.json`). No migration or user-visible divergence follows from the difference:
the distinction between "already present" and "just wrote" is not observable by the caller.

`MootPaths.daemonStatsStoreDefault(dataDir:)` returns the pure computed
default path (`<config-dir>/moot-mgr/stats.sqlite`) with no settings lookup:
used by the install seeder to get the value to write without a circular read.
`MootPaths.daemonStatsStorePath(dataDir:)` checks `Settings.load` first and
falls back to `daemonStatsStoreDefault`.

### `EstateOpen`

The single entry point for opening the estate catalog in both ports. It is
its own library product, `MootEstateOpen`, so `MootInstallerCore`, `mootx01`
and `MootCommunityDaemon` share one funnel. Runs two steps in order: (a) Windows base-directory adoption (no-op on
Apple platforms: the step is present so both ports have an identical
funnel shape); (b) `EstateCatalog.open` or `EstateCatalog.open(selecting:)`
when a name or path is given.

```swift
public enum EstateOpen {
    public static let steps: [String]  // ["windows_base_adoption", "catalog_open"]
    public static func catalog(selecting db: String?) throws -> EstateCatalog
}
```

Rust twin: `core::estate_open::catalog(selecting: Option<&str>)` in
`apps/mootx01/rust/src/core/estate_open.rs`. Both ports declare `STEPS`
and read by the cross-port parity test via `estate_open_steps.json`.

### `ResidentDaemonQuiesce`

The one place `mootx01 upgrade` stops and restarts the resident daemon
around an estate migration step. The decision is the estate's own PID
marker (`EstateRecord.pidURL`, read once as a `ResidentFinding`): when it is
`.live`, a resident other than the caller serves this estate and the
step runs with the daemon stopped and restarted afterwards on every outcome;
otherwise the daemon is left running and the step prints the finding's
`ResidentFinding.notServingLine` (its held form when the public task-local
`agentsHeldByUpgrade` is true), which says why no resident serves the
estate (for example `resident check: estate.pid is absent; no resident serves
this estate, so the daemon was not stopped`). The Rust port prints the same
lines (`core::resident_finding::ResidentFinding::not_serving_line`). Every line
goes through the task-local `emit` (internal; tests bind it). Returns `nil`
when the daemon was running and would not stop: the work does not run, and the
upgrade fails on that run; it is not a skipped step that a later upgrade picks up.
The failure names where the quiesce was (MOOTX01_CLI_SPEC § 5.3): the route hold
fails as `estate-quiesce` (no step ran), the Swift flat-layout adoption, which
quiesces before the hold, fails as `flat-layout-adoption`, and the Rust
corpus-counts migration, which quiesces after the hold, fails as
`corpus-counts-migration`. Both ports print the same would-not-stop lines: `✗ estate migration
failed — the resident daemon would not stop, so no step ran` for the hold and
`✗ <step> failed — the resident daemon would not stop, so the step did not run`
per step. The flat-layout step passes
`residentServes: true` directly, because a pre-catalog estate has no marker
(GeniusLocusKit interface 3.7.0). A flat-layout refusal (two default estates, or a
catalog with no default record) moved nothing: it prints its own "nothing was
changed" line and no resume advice. Only an owner error, which can follow moves
already made, prints `✗ estate layout migration failed: <error>` and
`Completed moves remain in place. Run the command again to resume.`
(MOOTX01_CLI_SPEC § 5.3). `mootx01 install` runs the same adoption and ends a
failed one with exit 1 and no `Error:` line.

### `ResidentMarker`

The resident writer's marker, `estate.pid` in the estate directory it
serves, read by the T4 forward in `serve`, by `status`, and by the upgrade
quiesce. Three lines: the resident's pid, its start token
(`ProcessIdentity.startToken(of:)`, the instant the kernel started that
process, which with the pid names one process for the life of the machine),
and the loopback port it bound. A marker names a live resident
(`namesLiveResident`) only when the marker carries a token, a live mootx01
process other than the caller holds the pid, and that process started at
the token's instant: a pid the operating system reused, even by another
mootx01 process, is stale. A stdio `serve` that finds a live resident
forwards to the marker's port, never to the install's daemon port. A marker
with the pid line alone (written before 2.2.0) is stale whatever process
holds the pid (it cannot prove its writer) and the next resident open
rewrites it with a token. Rust:
`core::resident_marker::{ResidentMarker, process_start_token}`.

```swift
public struct ResidentMarker: Equatable, Sendable {
    public let pid: Int32
    public let startToken: UInt64?
    public let port: UInt16?
    public init(pid: Int32, startToken: UInt64?, port: UInt16?)
    public static func current(port: UInt16) -> ResidentMarker
    public static func parse(_ text: String) -> ResidentMarker?
    public static func read(at url: URL) -> ResidentMarker?
    public func write(to url: URL) throws
    public var fileText: String { get }
    public var namesLiveResident: Bool { get }
}
// ProcessIdentity.startToken(of:) is declared in the ProcessIdentity enum,
// shown with ResidentDaemonQuiesce below.
```

`hold` quiesces the daemon once around a whole sequence of steps: every step
inside it still calls `run`, finds the daemon already held down, and does its
work without a second stop or start (one stop and one start per upgrade).
`hold` returns `nil` only when the daemon would not stop, in which case nothing
in the sequence runs and the upgrade fails with `estate-quiesce`. A hold whose
sequence fails still restarts a daemon it stopped; no test in either port drives
that case (the hold tests cover success and refusal), which is an evidence gap
stated in MOOTX01_CLI_SPEC § 5.3. Rust: `commands/upgrade.rs`
(`hold_resident_daemon_quiesced`, `hold_resident_serving`, `resident_serves`,
crate-private). `ProcessIdentity` (`isLiveProcess`, `startToken(of:)`) has its
Rust twin in `core::resident_marker::process_start_token` and
`commands/upgrade.rs` `is_live_mootx01`.

```swift
public enum ProcessIdentity {
    public static func isLiveProcess(_ pid: Int32,
                                     executableNamedLike expectedPrefix: String = "mootx01") -> Bool
    public static func startToken(of pid: Int32) -> UInt64?
}

public enum ResidentDaemonQuiesce {
    @TaskLocal public static var agentsHeldByUpgrade: Bool  // default false
    public static func hold<T>(
        estatePIDURL: URL,
        daemon: EstateEncryptionMigrator.DaemonControl,
        sequence: () async -> T
    ) async -> T?
    public static func hold<T>(
        residentServes: Bool,
        finding: ResidentFinding? = nil,
        daemon: EstateEncryptionMigrator.DaemonControl,
        sequence: () async -> T
    ) async -> T?
    public static func run<T>(
        estatePIDURL: URL,
        step: String,
        daemon: EstateEncryptionMigrator.DaemonControl,
        work: () async -> T
    ) async -> T?
    public static func run<T>(
        residentServes: Bool,
        finding: ResidentFinding? = nil,
        step: String,
        daemon: EstateEncryptionMigrator.DaemonControl,
        work: () async -> T
    ) async -> T?
    public static func residentServes(pidURL: URL) -> Bool  // ResidentFinding.read(pidURL:).servesEstate
}
```

### `ResidentFinding`

What the estate's `estate.pid` says about a resident serving it, kept as the
reason so the upgrade can say why it left the daemon running. `classify`
decides from what was read: no file is `markerAbsent`; unreadable text, or
text `ResidentMarker.parse` rejects, is `markerUnreadable`; a marker with no
start token is `markerWithoutToken(pid:)`; otherwise `isLive` decides between
`live(pid:)` and `notLive(pid:)`. `read(pidURL:)` classifies the file with
`ResidentMarker.namesLiveResident` as `isLive`. `servesEstate` is true only for
`.live`. `notServingLine` gives the line `ResidentDaemonQuiesce` prints when no
resident serves the estate. With `heldByUpgrade` (the quiesce passes
`ResidentDaemonQuiesce.agentsHeldByUpgrade`, which the mootx01 target binds in
the convergence child the parent upgrade runs inside its `UpgradeAgentsHold`)
the finding phrase is followed by the held clause instead:

| Finding | Line |
|---|---|
| nil or `.live` | `  resident check: no live resident serves this estate, so the daemon was not stopped` |
| `.markerAbsent` | `  resident check: estate.pid is absent; no resident serves this estate, so the daemon was not stopped` |
| `.markerUnreadable` | `  resident check: estate.pid names no pid; no resident serves this estate, so the daemon was not stopped` |
| `.markerWithoutToken(pid: N)` | `  resident check: estate.pid names pid N with no start token, so it names no live resident; the daemon was not stopped` |
| `.notLive(pid: N)` | `  resident check: estate.pid names pid N, which is not a live mootx01 process with the recorded start token; no resident serves this estate, so the daemon was not stopped` |
| nil or `.live`, held | `  resident check: the upgrade stopped the daemon before placing binaries and restarts it when it finishes` |
| `.markerAbsent`, held | `  resident check: estate.pid is absent; the upgrade stopped the daemon before placing binaries and restarts it when it finishes` |
| `.markerUnreadable`, held | `  resident check: estate.pid names no pid; the upgrade stopped the daemon before placing binaries and restarts it when it finishes` |
| `.markerWithoutToken(pid: N)`, held | `  resident check: estate.pid names pid N with no start token; the upgrade stopped the daemon before placing binaries and restarts it when it finishes` |
| `.notLive(pid: N)`, held | `  resident check: estate.pid names pid N, which is not a live mootx01 process with the recorded start token; the upgrade stopped the daemon before placing binaries and restarts it when it finishes` |

Rust: `core::resident_finding::ResidentFinding`.

```swift
public enum ResidentFinding: Equatable, Sendable {
    case markerAbsent
    case markerUnreadable
    case markerWithoutToken(pid: Int32)
    case notLive(pid: Int32)
    case live(pid: Int32)
    public var servesEstate: Bool { get }
    public static func classify(fileExists: Bool, text: String?,
                                isLive: (ResidentMarker) -> Bool) -> ResidentFinding
    public static func read(pidURL: URL) -> ResidentFinding
    public static func notServingLine(_ finding: ResidentFinding?, heldByUpgrade: Bool = false) -> String
}
```

### `UpgradeAgentsHold`

Holds the resident daemon, the daemon provider bundle (when the hold covers
it) and the management console down while `mootx01 upgrade` places binaries
and converges. `around` prints `Stopping background services before placing
binaries…`, then always attempts every stop, in the order daemon, bundle,
manager, each with its line:

| Job | Stopped | Would not stop |
|---|---|---|
| daemon | `  ✓ resident daemon stopped (<MootPaths.daemonLabel>)` | `  ✗ resident daemon would not stop (<MootPaths.daemonLabel>)` |
| bundle | `  ✓ daemon provider bundle stopped (<DaemonBundle.launchAgentLabel>)` | `  ✗ daemon provider bundle would not stop (<DaemonBundle.launchAgentLabel>)` |
| manager | `  ✓ management console stopped (<MootPaths.launchAgentLabel>)` | `  ✗ management console would not stop (<MootPaths.launchAgentLabel>)` |

The bundle is covered only when `stopBundle` is set. If any stop refuses, the
jobs are restarted once, the body does not run, and `around` throws
`StopRefused` with the refused labels in stop order (daemon, bundle, manager),
described as `the background services would not stop (<labels joined ", ">),
so no binary was placed; they were restarted`. Otherwise the body runs and the
restart runs exactly once after it, whether it returned or threw; its value or
its error passes through unchanged. Either way the restart is `restartBundle`
(only when the bundle stop returned true) and then `restart`.

`launchd(homeDirectory:restart:)` (macOS) returns nil when
`LaunchAgent.launchctlPermitted` refuses the home, and makes no launchctl call;
otherwise it stops through `LaunchAgent.stopDaemon()`,
`LaunchAgent.stopDaemonBundle(homeDirectory:)` and
`LaunchAgent.stopManager(homeDirectory:)`. It covers the bundle only when the
installed bundle plist is byte for byte `LaunchAgent.makeDaemonBundlePlistEnabled`
and `ProviderOwnershipProbe` does not report a client-only install
(`bundleHoldApplies`, internal). Its `restartBundle` (internal
`restartBundle(registered:gate:bootstrap:emit:)`) does nothing when launchd
still has the bundle registered. Otherwise it reads
`BundleSignatureVerifier.production.gate(homeDirectory:)`:

| Gate | Action and line |
|---|---|
| `.verified` | bootstraps the EXISTING bundle plist (never rewritten), then `  ✓ daemon provider bundle restarted (<DaemonBundle.launchAgentLabel>)` or `  ✗ daemon provider bundle restart failed: <detail>` |
| `.unverified(userMessage:)` | `  ⚠ daemon provider bundle not restarted: <userMessage>`; no bootstrap |
| `.absent` | `  ⚠ daemon provider bundle not restarted: its executable is missing`; no bootstrap |

On `.unverified` or `.absent` the bundle stays stopped until the next upgrade.

A parent upgrade killed mid-hold leaves the stopped agents booted out:
`KeepAlive` does not bring back a job that was booted out. The next upgrade's
hold finds them already gone (a stop of an absent job succeeds) and its restart
bootstraps them again. `mootx01 upgrade --no-restart` places the binaries with
no hold.

The parent upgrade sets `childEnvironmentKey` (`MOOTX01_UPGRADE_AGENTS_HELD`) in
its convergence child's environment while the hold has the agents stopped.
Rust: `commands::upgrade_agents_hold::UpgradeAgentsHold` (daemon service only) and `commands::upgrade_agents_held::CHILD_ENV_KEY`.

```swift
public struct UpgradeAgentsHold: Sendable {
    public var stopDaemon: @Sendable () -> Bool
    public var stopBundle: (@Sendable () -> Bool)?
    public var stopManager: @Sendable () -> Bool
    public var restartBundle: (@Sendable () -> Void)?
    public var restart: @Sendable () -> Void
    public static let childEnvironmentKey: String  // "MOOTX01_UPGRADE_AGENTS_HELD"
    public init(stopDaemon: @escaping @Sendable () -> Bool,
                stopBundle: (@Sendable () -> Bool)? = nil,
                stopManager: @escaping @Sendable () -> Bool,
                restartBundle: (@Sendable () -> Void)? = nil,
                restart: @escaping @Sendable () -> Void)
    public struct StopRefused: Error, Equatable, CustomStringConvertible {
        public let labels: [String]
        public var description: String { get }
    }
    public static func launchd(homeDirectory: URL,
                               restart: @escaping @Sendable () -> Void) -> UpgradeAgentsHold?  // macOS
    public func around<T>(emit: (String) -> Void = { print($0) },
                          _ body: () async throws -> T) async throws -> T
}
```

### `MCPClient`, `MCPClients`

A supported MCP client and the registry of supported clients.

```swift
public struct MCPClient: Sendable, Equatable {
    public let id: String
    public let displayName: String
    public let configPath: String
    public let serverName: String
    public let detectPath: String?
    public let localConfigPath: String?
    public let supportsLocalHTTP: Bool      // accepts a native HTTP entry at the resident daemon
    public let httpEntryIncludesType: Bool  // HTTP entry carries "type": "http"
    public let useProxyBridge: Bool         // stdio entry bridged by mootx01-proxy (Claude Desktop)
    public var isHeadlessStdio: Bool { get }
    public var jsonServersKey: String { get } // "mcp" for opencode, "mcpServers" otherwise
    public init(id: String, displayName: String, configPath: String,
                serverName: String, detectPath: String? = nil,
                localConfigPath: String? = nil, supportsLocalHTTP: Bool = false,
                httpEntryIncludesType: Bool = false, useProxyBridge: Bool = false)
    public func isPresent(homeDirectory: URL) -> Bool
    /// Absolute config URL on this machine: `configPath`, except that opencode
    /// prefers `opencode.jsonc` when present and Hermes honours `HERMES_HOME`.
    public func resolvedConfigURL(homeDirectory: URL) -> URL
    /// Whether the config currently carries the mootx01 entry. Format-aware:
    /// JSON `<jsonServersKey>.<serverName>`, the TOML `[mcp_servers.<serverName>]`
    /// table, the Hermes YAML entry line, or Continue's per-server file.
    public func wired(homeDirectory: URL) -> Bool
}

public enum MCPClients {
    public static let serverName: String           // "mootx01" — DIRECT entries
    public static let pluginServerName: String     // "memory"  — PLUGIN packages
    public static let supported: [MCPClient]       // claude-desktop, claude-code,
                                                   // cursor, cline, continue,
                                                   // codex, opencode, hermes,
                                                   // gemini-cli, antigravity,
                                                   // kiro, grok
}
```

The two server-name keys are deliberately distinct and are not
interchangeable.

`serverName` is the key for a **direct** (non-plugin) MCP entry: the
one the installer merges into a client's own config file.

`pluginServerName` is the key inside a generated **plugin package**'s
MCP manifest. The host namespaces a plugin's servers under the plugin
id, so a plugin entry surfaces to the user as `plugin:mootx01:memory`.
A direct entry carries no such namespace, which is why it keeps
`mootx01`: and why the plugin-ownership hook can still distinguish a
competing direct entry from the plugin's own.

Code that reads a **generated plugin package** must use
`pluginServerName`; code that reads or writes a **client's own config**
must use `serverName`. The generated packages are the authority for
`pluginServerName`'s value; the constant mirrors them, and
`PluginPackageShapeTests` fails if the mirror drifts.

The Rust port carries the registry in `core::clients` (`McpClient` with
`supports_local_http`, `http_entry_includes_type`, `use_proxy_bridge` and a
`ConfigFormat` of `Json`, `Toml` or `Yaml`; `supported()` returns the same 12
ids in the same order) and the same server-name pair:

```rust
pub const SERVER_NAME: &str = "mootx01";         // DIRECT entries
pub const PLUGIN_SERVER_NAME: &str = "memory";   // PLUGIN packages
```

### `MCPServerEntry`, `MCPServerEntryBuilder`

The server-entry value written into each client's config, and its
builder.

```swift
public struct MCPServerEntry: Sendable, Equatable, Codable {
    public let command: String
    public let args: [String]
    public let env: [String: String]
    public init(command: String, args: [String] = [], env: [String: String] = [:])
}

public enum MCPServerEntryBuilder {
    public static func entry(binaryPath: String) -> MCPServerEntry
    public static func entryJSON(binaryPath: String) throws -> String
}
```

### `AgentPicker`

Selects which MCP clients to wire or unwire. `--target` validates and returns
the named clients. Otherwise `purpose` (`AgentPicker.Purpose`: `install`,
`uninstall`) gives the pre-checked set: `install` pre-checks the detected
clients, tagged ` (detected)`; `uninstall` pre-checks the wired clients, tagged
` (wired)`. Both ports use the same tags. `--yes` or a non-TTY stdin returns the
pre-checked set without a prompt, and so does an uninstall with no wired client.
A terminal gets a selection prompt that starts from the pre-checked set. Swift
shows an ANSI multiselect, with the numbered prompt as its fallback; Rust has
only the numbered prompt.

The numbered prompt is the same in both ports (ADR 0120). It prints
`Select agents to configure (numbers toggle, 'a' all, enter confirms):`, one row
per client (`   1. [x] Claude Code (detected)`: the number right-aligned in two
columns, `[x]` or `[ ]` for the current selection, the tag on each pre-checked
row), then `> `, and reads one line:

- numbers, separated by commas or spaces, toggle those clients; a number outside
  the list, or any other word, is ignored;
- a line that is `a` (either case) checks every listed client;
- an empty or blank line, the end of input, or a read that fails confirms the
  current selection (ADR 0121).

A line is read as UTF-8, with each byte that is not UTF-8 read as U+FFFD
(MOOTX01_CLI_SPEC § 5.26), so such a byte never ends the prompt: it is part of a
word, and the word is ignored. After a line that does not confirm, it prints the
list again and reads the next line.

`pickDepth` asks for the integration depth (§ `InstallDepth`) when `--mode` was
not given and `--yes` was not; an empty answer or a non-TTY returns
`InstallDepth.default` (`.plugin`). Rust, crate-private: `commands/install/`
(`resolve_targets`, `prompt_depth`), `commands/prompt_select.rs`
(`prompt_select`), and for uninstall `commands/uninstall/pick_wired.rs`, with
`commands/uninstall/wired_clients.rs` for the wired set.

```swift
public enum AgentPicker {
    public static func pick(
        yes: Bool,
        target: String?,
        purpose: Purpose,
        homeDirectory: URL
    ) throws -> [MCPClient]
    public static func pickDepth() -> InstallDepth

    public enum Purpose: Equatable, Sendable {
        case install
        case uninstall
    }
}
```

### `PermissionsWriter`

Writes the ARIA tool permission entries into a Claude settings file. The tool
list is injected by the caller (`toolNames:`), not held as a constant: both
production call sites (`install`, the install routine) pass the in-process
linked ARIA tool projection, so the granted set is exactly the tools the
linked server exposes. `retiredToolNames` is filtered out of whatever list is
injected. Entries are written under both the direct prefix
(`mcp__mootx01__`) and the plugin prefix (`mcp__plugin_mootx01_memory__`);
the pre-plugin-rename prefix is read for tier inheritance and stripped by
`remove`, never written.

`merge` is the allow-all writer and writes every authorized tool under both
write prefixes (`allPrefixes`); Rust `grant` likewise loops every write
prefix. `mergeTiered` places each
tool in `allow`, `ask` or `deny` by `classify`; `classify` follows
MOOTX01_CLI_SPEC § 5.24 ("Client permission tiers"):

- `deny`: the destructive tools (AriaMcpKit
  `ToolMutationInventory.destructiveTools`, which holds `moot_erase_memory`);
- `allow`: the reads, the additive writes, and five memory mutations,
  `moot_confirm_memory`, `moot_move_memory`, `moot_retire_fact`,
  `moot_update_memory` and `moot_withdraw_memory` (under both write prefixes,
  ten entries). The five stay in the kit's mutation table, so a frozen serve
  still refuses them; the installer allows them;
- `ask`: every other mutation, and any untriaged tool.

An entry already present in any
tier is kept where it is, and an entry absent under one prefix inherits its
twin's tier (most restrictive wins). `migrateTiers` (install and upgrade time) moves only
an entry in `ask`, onto `classify`'s current tier when that differs (so an
existing `ask` entry for the five moves to `allow`); an entry in `allow` or `deny` is never moved: an existing
allow grant, the user's or an earlier install's, outranks a later default and
is never tightened by a migration, and a deny is never loosened. Rust
`migrate_tiers` applies the same rule (`core::permissions_migration_target::migration_target`). All merges are additive and idempotent. Rust: `core::permissions`
(`grant`, `grant_tiered`, `migrate_tiers`, `revoke`,
`classify`, `Tier`, `has_any_moot_entries`, `explicitly_classified_tools`),
which builds the tool list from `aria_mcp::tool_list::build_tool_list()` itself.

```swift
public enum PermissionsWriter {
    public static let mcpPrefix: String               // "mcp__mootx01__"
    public static let pluginMcpPrefix: String         // "mcp__plugin_mootx01_memory__"
    public static let legacyPluginMcpPrefix: String   // "mcp__plugin_mootx01_mootx01__" (read and remove only)
    public static let allPrefixes: [String]           // [mcpPrefix, pluginMcpPrefix]: the write set
    public static let allReadPrefixes: [String]       // allPrefixes + legacyPluginMcpPrefix
    public static let retiredToolNames: Set<String>

    public enum Tier: String { case allow, ask, deny }
    public static var explicitlyClassifiedTools: Set<String> { get }
    public static func classify(_ tool: String) -> Tier
    @discardableResult
    public static func mergeTiered(into settingsURL: URL,
                                   toolNames: [String]) throws -> (allow: Int, ask: Int, deny: Int)
    @discardableResult
    public static func migrateTiers(at settingsURL: URL, toolNames: [String]) throws -> Int
    public static func hasAnyMootEntries(at settingsURL: URL) -> Bool

    public static func merge(into settingsURL: URL, toolNames: [String]) throws
    public static func remove(from settingsURL: URL) throws
}
```

### Harness Memory Mode types

The following types ship in `MootInstallerCore/HarnessMemory.swift` and are
used by the `enable harness-memory` / `disable harness-memory` CLI commands
and the `hook-capture` hook handler. Rust twin: `commands/harness_memory.rs`
(`enable`, `disable`, `hook_capture`, `merge_settings` / `unmerge_settings`,
`has_sentinel` / `install_sentinel` / `remove_sentinel`, `hook_script_content`,
`front_matter_inject` / `front_matter_strip` and their `_field` forms,
`parse_harness_path`, `extract_subject`, `IngestResult`, the `DaemonHttp` trait
with `LiveDaemon` and `HookLiveDaemon`, `DaemonCallError`, `read_settings`,
`remove_harness_state`).

```swift
/// Path constants for Harness Memory Mode files under ~/.mootx01/.
public enum HarnessMemoryPaths {
    public static func hooksDirURL(homeDirectory: URL) -> URL
    public static func hookScriptURL(homeDirectory: URL) -> URL
    public static func globalCLAUDEMDURL(homeDirectory: URL) -> URL
    public static func claudeProjectsURL(homeDirectory: URL) -> URL
}

/// Pure JSON transforms for Claude settings.json harness-memory toggles.
public enum HarnessMemorySettings {
    public static let autoMemoryKey: String  // "autoMemoryEnabled"
    public static func hookCommandPath(homeDirectory: URL) -> String
    @discardableResult  // true when the file changed
    public static func enable(settingsURL: URL, homeDirectory: URL) throws -> Bool
    @discardableResult
    public static func disable(settingsURL: URL, homeDirectory: URL) throws -> Bool
    /// The settings file's top-level object: `[:]` when the file is absent or holds JSON
    /// that is not an object. A leading UTF-8 byte order mark is skipped. A file that is
    /// not JSON throws `HarnessMemorySettingsParseError`. Rust twin: `read_settings`.
    public static func readSettingsStrict(at settingsURL: URL) throws -> [String: Any]
    // Module-internal helpers (not public API):
    static func hasHookEntry(in settings: [String: Any], commandPath: String) -> Bool
    static func addHookEntry(to root: [String: Any], commandPath: String) -> [String: Any]
    static func removeHookEntry(from root: [String: Any], commandPath: String) -> [String: Any]
    static func backupIfPresent(settingsURL: URL) throws
    static func writeSettings(_ root: [String: Any], to settingsURL: URL) throws
}

/// CLAUDE.md block management: merges / removes the sentinel-marked teaching block.
public enum HarnessMemoryCLAUDE {
    static let beginMarker: String  // "<!-- mootx01:harness-memory:begin -->" (module-internal)
    static let endMarker: String    // "<!-- mootx01:harness-memory:end -->" (module-internal)
    public static func hasBlock(in text: String) -> Bool
    public static func mergeBlock(into text: String) -> String   // idempotent
    public static func removeBlock(from text: String) -> String  // idempotent
    public static func enable(at url: URL) throws
    public static func disable(at url: URL) throws
}

/// Thin shell hook script lifecycle (install / remove). `remove` returns false and does
/// nothing when no file is at the path, and true when it removed the script. A directory
/// there is not the hook script mootx01 placed: `remove` leaves it and throws
/// `HarnessMemoryHookDirectoryError`, which carries the path; its message is the reason
/// alone, and the failed step's line puts the path before it (ADR 0143).
public enum HarnessMemoryHook {
    public static func scriptContent(binaryPath: String) -> String
    public static func install(at url: URL, binaryPath: String) throws
    @discardableResult
    public static func remove(at url: URL) throws -> Bool
}

public struct HarnessMemoryHookDirectoryError: Error, Equatable, Sendable, LocalizedError {
    public let path: String
    public init(path: String)
    public var errorDescription: String?  // "a directory, not the hook script mootx01 placed"
}

/// Describes a memory record in the estate relevant to ingest / restore.
public struct HarnessMemoryRecord: Sendable {
    public let id: String
    public let location: String
    public let content: String
    public let eventTime: Date
    public let isSuperseded: Bool
}

/// Protocol for daemon communication (JSON-RPC 2.0 over loopback HTTP).
/// Abstracted for testability — `MockDaemonClient` in tests; `LiveDaemonClient` in production.
public protocol DaemonClient: Sendable {
    func fileMemory(location: String, content: String, subject: String, eventTime: Date, kind: String?) async throws -> Bool
    /// Active records only, complete across every server page (the server never lists a superseded row).
    func listMemories(locationPrefix: String) async throws -> [HarnessMemoryRecord]
    /// nil when the server refuses with `memory_not_found` (unknown or superseded id); throws otherwise.
    func getMemory(id: String) async throws -> HarnessMemoryRecord?
    func ping() async -> Bool
}

/// Production daemon client: JSON-RPC 2.0 POST to http://127.0.0.1:<port>.
/// `listMemories` sends `{wing: "Agentic Memory", limit: 200}` (plus `room` for an
/// exact file location), follows `has_more` / `next_cursor` across pages, restarts
/// without a cursor on a `cursor_stale` or `cursor_expired` refusal (at most three
/// times), then fetches records with `moot_memory_get {memory_ids}` in chunks of 50.
/// A batch answering fewer records than asked throws `DaemonError.refused("memory_not_found")`.
public struct LiveDaemonClient: DaemonClient {
    public init(port: Int = MootPaths.defaultResidentPort)
    public init(port: Int, timeoutIntervalForRequest: Double,
                timeoutIntervalForResource: Double)
}

/// Byte-exact carrier for one `<key>: <value>` line under `metadata:` in a file's
/// front matter. Line-based, `\n` only, no regex, no YAML parser; `strip` is the
/// inverse of `inject` for the same key. Three cases: an existing block with a
/// `metadata:` line gains `  <key>: <value>` directly after it; a block without
/// `metadata:` gains `metadata:` plus the key line before the closing fence; a
/// file without a block gains a four-line block holding only `metadata:` and the
/// key line. Two keys ride on it: `moot_memory_id` (the estate row of a restored
/// file) and `moot_generated_index` (value `true`, marks the MEMORY.md restore
/// generates). The memory-id overloads are thin wrappers over the keyed forms.
public enum HarnessMemoryFrontMatter {
    public static let key: String                 // "moot_memory_id"
    public static let generatedIndexKey: String   // "moot_generated_index"
    public static func inject(_ content: String, key: String, value: String) -> String
    public static func strip(_ content: String, key: String) -> (value: String?, body: String)
    public static func inject(_ content: String, memoryId: String) -> String
    public static func strip(_ content: String) -> (memoryId: String?, body: String)
}

/// Path matching for Claude Code project memory files.
/// Matches paths of the shape `<any>/.claude/projects/<slug>/memory/<name>`.
public enum HarnessMemoryMatcher {
    public static func match(path: String) -> (projectSlug: String, fileName: String)?
    public static let teachingMessage: String
}

/// Result of ingesting one Claude Code project memory file into the estate.
public struct IngestResult: Sendable {
    public enum Outcome: Sendable {
        case filed              // posted to the estate, source removed
        case matched            // the file's moot_memory_id row already holds this content: source removed, row untouched
        case discardedIndex     // a restore-generated MEMORY.md (moot_generated_index: true, no id): source removed, no estate call
        case skipped(String)
        case failed(String)
    }
    public let filePath: String
    public let projectSlug: String
    public let fileName: String
    public let outcome: Outcome
}

/// Ingest scanner: MOVE semantics — reads on-disk memory files, files them in
/// the estate, then deletes the source. A file restored by `HarnessMemoryRestore`
/// carries its estate id in `moot_memory_id` front matter; the front matter is
/// stripped and the id is matched by `getMemory` to a row whose location is exactly
/// `harness-import/<slug>/<name>` or `harness/<slug>/<name>`, built from the file's own
/// project slug and file name. The location is compared as a string and never parsed, in
/// both ports, so a slug or name that restore skips (ADR 0146, ADR 0148) still matches its
/// row (ADR 0152). Status: Rust parses the row's location (`parse_restore_location`) and
/// files fresh a file whose row's slug or name it reads as unsafe, so a restored file
/// with a backslash or drive-letter name gains a new row where Swift matches it. Equal content →
/// `.matched`, row untouched. Changed content → `.filed`: the old row is left
/// untouched (never superseded, never revived) and the new body is filed fresh
/// at the row's own location, so the estate gains a second row for that
/// (slug, filename) pair. No id, an unknown id, or a row elsewhere → filed fresh at
/// `harness-import/<slug>/<name>`. A
/// `MEMORY.md` (case-insensitive) with no id and `moot_generated_index: true` is the
/// index restore generated: removed, `.discardedIndex`, no estate call. An authored
/// `MEMORY.md` without either key is filed with kind `list`.
public enum HarnessMemoryIngest {
    public static func scanProjects(homeDirectory: URL) -> [String: [URL]]
    public static func ingestFile(
        _ url: URL,
        projectSlug: String,
        daemon: some DaemonClient,
        now: Date = Date()
    ) async -> IngestResult
    public static func extractSubject(from content: String, fileName: String) -> String
    /// "filed N, matched N, discarded indexes N, removed N, skipped N": the Rust per-project line.
    /// filed = .filed; matched = .matched; removed = filed + matched + discarded; skipped = .skipped + .failed.
    public static func summaryLine(_ results: [IngestResult]) -> String
    public static func removeEmptyMemoryDir(projectSlug: String, homeDirectory: URL)
}

/// Result of restoring one memory from the estate back to disk.
public struct RestoreResult: Sendable {
    public enum Outcome: Sendable {
        case restored           // file written with moot_memory_id front matter; estate row untouched
        case skipped(String)
        case failed(String)
    }
    public let location: String
    public let filePath: String
    public let outcome: Outcome
}

/// Restore: writes every active `harness-import/<slug>/<name>` and
/// `harness/<slug>/<name>` row back to ~/.claude/projects/<slug>/memory/<name>
/// with `HarnessMemoryFrontMatter.inject(content, memoryId: id)`. Discovery is
/// one `listMemories(locationPrefix: "harness")` query; rows are deduplicated
/// by id, superseded rows and unsafe locations are skipped: a slug or name that
/// holds `..`, `/`, `\` or `:`, or starts with a dot, since each must be one
/// path segment, naming a plain file, on every OS (ADR 0146, ADR 0148).
/// Estate rows are never mutated or deleted. When
/// discovery throws, the result is exactly one `.failed` entry and nothing is
/// written: a refusal is a failure of the disable, never an empty wing.
/// For a slug with restored files and no captured MEMORY.md row, restore writes a
/// MEMORY.md with pinned bytes (both ports): a front matter block holding only
/// `moot_generated_index: true`, then `# Memory Index`, a blank line, and one
/// `- [<name>](<name>)` line per restored file, sorted by name in byte order.
/// For files a.md and b.md:
/// `---\nmetadata:\n  moot_generated_index: true\n---\n# Memory Index\n\n- [a.md](a.md)\n- [b.md](b.md)\n`.
/// Projects are taken in byte order of their slugs; `accept(slug, fileCount)` decides
/// each one, and a project it declines writes nothing.
public enum HarnessMemoryRestore {
    public static func restore(
        homeDirectory: URL,
        daemon: some DaemonClient,
        accept: (_ slug: String, _ fileCount: Int) -> Bool
    ) async -> [RestoreResult]
    /// The listing failure's reason when `results` is the one `.failed` entry a failed
    /// discovery gives, nil otherwise; the disable prints it as
    /// `  ✗ estate memories could not be listed: <reason>` (ADR 0146).
    public static func listingFailure(in results: [RestoreResult]) -> String?
    /// The disable's offer: with `noRestore`, writes `  Restore skipped (--no-restore).`
    /// and returns nil, with no daemon call; otherwise `restore`, accepting every project
    /// when `restoreAll` or `yes` and asking each project's question (§ CLI command
    /// surface) when neither.
    public static func restoreMemories(
        homeDirectory: URL,
        daemon: some DaemonClient,
        readLine: () -> String?,
        write: (String) -> Void,
        restoreAll: Bool,
        yes: Bool,
        noRestore: Bool
    ) async -> [RestoreResult]?
    // Module-internal (not public API): the per-project question.
    static func askRestoreProject(
        slug: String,
        fileCount: Int,
        readLine: () -> String?,
        write: (String) -> Void
    ) -> Bool
}

/// The `disable harness-memory` gate (ADR 0125). Calls `readSettings` (the command passes
/// `HarnessMemorySettings.readSettingsStrict`; what it throws, the gate throws);
/// with no entry for the hook, writes `notEnabledLine` and
/// returns `.notEnabled`; with `yes`, `.proceed`; otherwise writes `question`, reads one
/// answer, and on any answer but yes writes `cancelledLine` and returns `.cancelled`.
public enum HarnessMemoryDisableGate {
    public enum Decision: Equatable, Sendable { case notEnabled, cancelled, proceed }
    public static let notEnabledLine: String   // "Harness Memory Mode is not currently enabled — nothing to disable."
    public static let question: String         // "Disable Harness Memory Mode and restore auto-memory? [y/N] "
    public static let cancelledLine: String    // "Cancelled — no changes made."
    public static func decide(
        readSettings: () throws -> [String: Any], homeDirectory: URL, yes: Bool,
        readLine: () -> String? = { Swift.readLine() },
        write: (String) -> Void = { print($0, terminator: ""); fflush(stdout) }
    ) throws -> Decision
}

/// The `enable harness-memory` gate (ADR 0133). Calls `readSettings` (what it throws, the
/// gate throws, before anything is written), then writes `summary`, the list of changes;
/// with `yes`, returns `.proceed`; otherwise writes `question`, reads one answer, and on any
/// answer but yes writes `cancelledLine` and returns `.cancelled`.
public enum HarnessMemoryEnableGate {
    public enum Decision: Equatable, Sendable { case cancelled, proceed }
    public static let question: String         // "Proceed? [y/N] "
    public static let cancelledLine: String    // "Cancelled — no changes made."
    public static func decide(
        readSettings: () throws -> [String: Any], summary: String, yes: Bool,
        readLine: () -> String? = { Swift.readLine() },
        write: (String) -> Void = { print($0, terminator: ""); fflush(stdout) }
    ) throws -> Decision
}

/// The harness-memory step of `mootx01 uninstall` (§ Uninstall): the settings change,
/// then the hook script, then the CLAUDE.md block, as `disable harness-memory` takes them
/// out. Returns true when the hook script was removed. `afterStep` is called after each
/// step that succeeds (`disable harness-memory` prints its step line there). The first step
/// that fails throws `Failure`, naming its file and saying which earlier steps changed
/// something (`settingsRestored`, `hookRemoved`); the steps after it do not run (ADR 0143).
/// Rust twin: `remove_harness_state(home) -> Result<bool, HarnessStepFailure>`
/// (`path`, `reason`, `settings_restored`, `hook_removed`; displays `<path>: <reason>`),
/// with the steps in `disable_steps` and `HarnessStep` (`Settings`, `Hook`, `ClaudeMd`).
public enum HarnessMemoryUninstall {
    public enum Step: Equatable, Sendable { case settings, hook, claudeMD }
    public struct Failure: Error, CustomStringConvertible {
        public let path: String
        public let reason: String
        public let settingsRestored: Bool
        public let hookRemoved: Bool
        public init(path: String, reason: String, settingsRestored: Bool, hookRemoved: Bool)
        public var description: String { get }   // "<path>: <reason>"
    }
    @discardableResult
    public static func remove(homeDirectory: URL, afterStep: (Step) -> Void = { _ in }) throws -> Bool
}

/// One answer line read under the answer rules of MOOTX01_CLI_SPEC § 5.26 (ADR 0123):
/// trimmed of surrounding whitespace, in any case. `init(yesNo:)` is `.yes` for `y` or
/// `yes` and `.no` for anything else; `init(sweep:)` is `.all` for `all` and otherwise
/// reads as `init(yesNo:)`. Rust twin: `core::prompt_answer::PromptAnswer` (`yes_no`, `sweep`).
public enum PromptAnswer: Equatable, Sendable {
    case yes, no, all
    public init(yesNo line: String)
    public init(sweep line: String)
}

/// One project's step in the ingest sweep. `decide` returns the step and the `carriedAll`
/// the next project gets. With `carriedAll` (an earlier `all`, or `--ingest-all`) it is
/// `(.ingest, true)` without asking; otherwise it asks once: `all` is `(.ingest, true)`, yes
/// is `(.ingest, false)`, anything else is `(.skip, false)` (ADR 0144). Rust twin,
/// crate-private: `commands::harness_memory::SweepStep` (`Ingest`, `Skip`; `decide`
/// returns `(SweepStep, bool)`).
public enum SweepStep: Equatable, Sendable {
    case ingest, skip
    public static func decide(carriedAll: Bool, answer: () -> PromptAnswer) -> (step: SweepStep, carriedAll: Bool)
}

/// The Claude Code settings file is not JSON. `detail` is the parser's message; the
/// disable prints `Error: parse settings.json: <detail>` on stderr and exits 1. Rust:
/// the settings read fails with a message beginning `parse settings.json: `.
public struct HarnessMemorySettingsParseError: Error, Equatable, Sendable {
    public let detail: String
    public init(detail: String)
}
```

### Codex memory types

The `Codex*.swift` files of `MootInstallerCore` back `enable codex-memory` /
`disable codex-memory`, the hidden `codex-hook` handler and
`codex-memory doctor|import-chronicle`.
`CodexMemoryDisable.run(homeDirectory:environment:) throws -> CodexMemoryDisable.Outcome`
is the one restore used by `disable codex-memory` and `uninstall`. Outcomes:
`alreadyDisabled`, `disabled`, `restored(codexConfig:)`,
`codexConfigAbsent(codexConfig:)`, `snapshotMissing`. Failures, each naming its
file: `unreadableSnapshot`, `unreadableCodexConfig`, `unwritableCodexConfig`,
`writeFailed`.
`CodexConfigWriter.write` writes `~/.codex/config.toml` through a temporary
file and an atomic `rename(2)`, so the file is never absent mid-write.
`CodexNativeMemorySettings` snapshots, disables and restores only the
`managedKeys` of Codex's own memory settings (the `moot-only` mode); it never
restores the whole file over later user edits. Rust twin:
`commands/codex_memory.rs` (`run_hook`, `run_doctor`, `run_import_chronicle`,
`walk_markdown_files`, `toml_value`); `enable codex-memory` and its flags are
Swift only (§ 3).

```swift
public enum CodexMemoryMode: String, Codable, Sendable { case augment; case mootOnly = "moot-only" }

public struct CodexPriorSetting: Codable, Equatable, Sendable {
    public var existed: Bool
    public var rawValue: String?
    public init(existed: Bool, rawValue: String?)
}

public struct CodexMemoryConfiguration: Codable, Equatable, Sendable {
    public var schemaVersion: Int                 // 1
    public var enabled: Bool
    public var mode: CodexMemoryMode
    public var automaticRecall: Bool
    public var recallLimit: Int
    public var recallCharacterBudget: Int
    public var nativeMemorySnapshot: [String: CodexPriorSetting]?
    public var codexConfigBackupPath: String?
    public init(enabled: Bool = true, mode: CodexMemoryMode = .augment,
                automaticRecall: Bool = false, recallLimit: Int = 3,
                recallCharacterBudget: Int = 4_000,
                nativeMemorySnapshot: [String: CodexPriorSetting]? = nil,
                codexConfigBackupPath: String? = nil)
}

public struct CodexHookState: Codable, Equatable, Sendable {
    public var observedMOOTRead: Bool
    public var observedMOOTWrite: Bool
    public var stopGateUsed: Bool
    public var compacted: Bool
    public init()
}

public enum CodexMemoryPaths {
    public static func root(homeDirectory: URL) -> URL
    public static func configuration(homeDirectory: URL) -> URL
    public static func sessions(homeDirectory: URL) -> URL
    public static func chronicleIndex(homeDirectory: URL) -> URL
    public static func codexHome(homeDirectory: URL, environment: [String: String]) -> URL
    public static func codexConfig(homeDirectory: URL, environment: [String: String]) -> URL
    public static func chronicleRoot(homeDirectory: URL, environment: [String: String]) -> URL
    public static func stateFile(sessionID: String, homeDirectory: URL) -> URL
}

public enum CodexMemoryStore {
    public static func load(homeDirectory: URL) -> CodexMemoryConfiguration?
    public static func save(_ config: CodexMemoryConfiguration, homeDirectory: URL) throws
    public static func loadState(sessionID: String, homeDirectory: URL) -> CodexHookState
    public static func saveState(_ state: CodexHookState, sessionID: String, homeDirectory: URL) throws
    public static func removeState(sessionID: String, homeDirectory: URL)
}

public enum CodexConfigWriter {
    public struct WriteError: Error, Equatable { public let path: String; public let errno: Int32 }
    public static func write(_ text: String, to url: URL) throws
}

public enum CodexNativeMemorySettings {
    public static let managedKeys: [String]  // features.memories, memories.generate_memories, memories.use_memories
    public static func snapshot(in text: String) -> [String: CodexPriorSetting]
    public static func disableNativeMemories(in text: String) -> String
    public static func restore(_ snapshot: [String: CodexPriorSetting], in text: String) -> String
    public static func value(in text: String, table: String, key: String) -> String?
}

public struct CodexRecallClient: Sendable {
    public init(port: Int, requestTimeout: Double = 1.25, resourceTimeout: Double = 2.0)
    public func recall(query: String, limit: Int) async throws -> String?
}

public struct ChronicleImportIndex: Codable, Equatable, Sendable {
    public var hashes: [String: String]
    public init(hashes: [String: String] = [:])
}
public struct ChronicleImportSummary: Equatable, Sendable {
    public var imported: Int
    public var duplicates: Int
    public var failed: Int
    public init()
}
public enum CodexChronicleImporter {
    public static func markdownFiles(root: URL) -> [URL]
    public static func sha256(_ data: Data) -> String
    public static func run(root: URL, homeDirectory: URL, daemon: some DaemonClient,
                           now: Date = Date()) async -> ChronicleImportSummary
}
```

### `InstallDepth`, `DepthInstaller`, `InstallBundle`

The integration depth `install --mode` selects per client: `server` (MCP entry
only), `skills` (plus the canonical skill file) or `plugin` (the host's native
plugin package; a host with no plugin format falls back to skills and reports
`pluginFellBackToSkills`). `InstallBundle.embedded` decodes the install bundle
compiled into the binary (`Generated/EmbeddedArtifactsV2.installBundleJSON`):
the canonical skill, the host map and the pre-generated package trees.
`DepthInstaller.apply` backs up any file before writing it; `vaultOff` injects
`MOOTX01_VAULT=0` only into stdio-shaped entries the plugin package writes.
`CodexPluginInstaller.apply` installs or refreshes the Codex plugin through the
`codex` CLI; with `upgradeOnly` it touches only a registered, enabled plugin.
Rust twin: `core::depth` (`InstallDepth`, `DepthOutcome`, `InstallMapHost`,
`InstallBundle::embedded`, `apply`, `apply_codex_plugin`, `expand_tilde`,
`plugin_install_directory`, the `ClaudeCliRunning` and `CodexCliRunning` traits).

```swift
public enum InstallBundleError: Error, Equatable {
    case ariaReleaseMismatch(bundle: String, executable: String)
    case missingAriaBundleIdentity(version: String)
}

public protocol ClaudeCLIRunning: Sendable { func run(arguments: [String]) -> Bool }
public struct ProcessClaudeCLIRunner: ClaudeCLIRunning { public init() }

public enum InstallDepth: String, Sendable, CaseIterable {
    case server, skills, plugin
    public static let `default`: InstallDepth    // .plugin
    public init?(modeFlag: String)
}

public enum DepthOutcome: Equatable, Sendable {
    case server
    case skills(path: String)
    case plugin(path: String)
    case pluginFellBackToSkills(path: String, reason: String)
}

public struct InstallMapHost: Sendable, Equatable, Codable {
    public let id: String
    public let displayName: String
    public let family: String
    public let mcpMapKey: String
    public let mcpUserFormat: String
    public let mcpUserPath: String
    public let roadmap: String
    public let skillUserPath: String
    public var supportsPlugin: Bool { get }     // family == "manifestBundle"
    public var fallbackReason: String { get }
}

public struct InstallBundle: Sendable {
    public let ariaVersion: String
    public let ariaBundleIdentity: String
    public let skillMarkdown: String
    public let hosts: [String: InstallMapHost]
    public let packages: [String: String]
    public static let embedded: InstallBundle
    public init(json: String) throws
    public func host(forClientID id: String) -> InstallMapHost?
    public func skillMarkdown(forHostID id: String) -> String
    public func packageFiles(forHostID id: String) -> [String: String]
}

public enum DepthInstaller {
    public static func expandTilde(_ path: String, homeDirectory: URL) -> URL
    @discardableResult
    public static func apply(clientID: String, depth: InstallDepth, homeDirectory: URL,
                             binaryPath: String, vaultOff: Bool = false,
                             preserveRecordedPluginDisable: Bool = false,
                             claudeCLIRunner: ClaudeCLIRunning = ProcessClaudeCLIRunner()) throws -> DepthOutcome
    public static func pluginInstallDirectory(host: InstallMapHost, homeDirectory: URL) -> URL
    public static func hostsWithExistingPluginDirectory(homeDirectory: URL) -> [InstallMapHost]
}

public protocol CodexPluginCLIRunning: Sendable {
    func run(arguments: [String], homeDirectory: URL) -> String?
}
public struct ProcessCodexPluginCLIRunner: CodexPluginCLIRunning {
    public init()
    public func run(arguments: [String], homeDirectory: URL) -> String?
}
public enum CodexPluginInstaller {
    public static func apply(homeDirectory: URL, binaryPath: String, upgradeOnly: Bool,
                             vaultOff: Bool = false,
                             runner: CodexPluginCLIRunning = ProcessCodexPluginCLIRunner()) throws -> DepthOutcome
}

// Generated/: compiled-in artifacts.
public enum EmbeddedArtifactsV2 { public static let installBundleJSON: String }
public enum RequiredModelsList { public static let tsv: String }  // distribution/required-models.tsv
```

`RequiredModelsList.tsv` is the Swift copy of `distribution/required-models.tsv`
(§ Required models); Rust embeds the same file as
`commands/required_models.rs` `REQUIRED_MODELS_TSV`.

### `MCPEntryClassifier`, `PluginDetector`, `VersionSkewAdvisory`

`MCPEntryClassifier.classify` decides whether an existing config entry is ours
at its default shape (`oursDefault`, which the installer may replace or remove)
or anything else (`foreign`, which it never touches and names in its report).
`PluginDetector` reads the host plugin registries (Claude Code, Codex): whether
the mootx01 plugin is installed, enabled, owns the connection, its version, and
whether the user disabled it on record. `VersionSkewAdvisory.compute` returns
the direction-aware advisory line when the installed plugin's version differs
from the binary's (`mootx01 install` when the binary is newer, `mootx01
upgrade` when the plugin is newer), `nil` otherwise. Rust twin:
`core::mcp_ownership` (`McpEntryOwnership`, `classify`, `is_plugin_installed`,
`is_plugin_enabled`, `installed_version`, `is_codex_plugin_enabled`,
`codex_installed_version`, `owns_connection`, `recorded_plugin_disable`, `write_plugin_enabled`, `version_skew_advisory`,
`plugin_owned_clients() -> &'static [(&'static str, &'static str)]`,
`owns_codex_connection(plugin_id, home)`, `owns_connection_for_client(client_id, home)`).
Rust cannot overload `owns_connection`, so the per-client check is
`owns_connection_for_client`; the Swift `ownsConnection(clientID:)` is its twin.

```swift
public enum MCPEntryOwnership: Equatable, Sendable {
    case oursDefault
    case foreign(reason: String)
}
public enum MCPEntryClassifier {
    public static func classify(entry: [String: Any]) -> MCPEntryOwnership
}

public enum PluginDetector {
    /// client id → plugin registry id. Both shipped plugins own the same daemon
    /// connection and must not coexist with an installer-written direct entry.
    public static let pluginOwnedClients: [String: String]
    public static func ownsConnection(clientID: String, homeDirectory: URL) -> Bool
    public static func isCodexPluginEnabled(pluginID: String, homeDirectory: URL) -> Bool
    public static func codexInstalledVersion(pluginID: String = "mootx01@mootx01",
                                             homeDirectory: URL) -> String?
    public static func ownsCodexConnection(pluginID: String, homeDirectory: URL) -> Bool
    public static func isPluginInstalled(pluginID: String, homeDirectory: URL) -> Bool
    public static func isPluginEnabled(pluginID: String, homeDirectory: URL) -> Bool
    public static func ownsConnection(pluginID: String, homeDirectory: URL) -> Bool
    public static func installedVersion(pluginID: String, homeDirectory: URL) -> String?
    public static func recordedPluginDisable(pluginID: String, homeDirectory: URL) -> Bool
}

public enum VersionSkewAdvisory {
    public static func compute(pluginID: String, binaryVersion: String,
                               homeDirectory: URL) -> String?
}
```

### `ClaudeDesktopExtension`

Installs or refreshes the Claude Desktop extension (`.mcpb`) in the main Claude
data directory and in every Parall sandboxed instance; returns the directories
written (empty when Claude Desktop is absent). Every install path uses the one
stable `id` so Desktop shows a single entry. Rust twin: `core::desktop_ext`
(`EXTENSION_ID`, `install`).

```swift
public enum ClaudeDesktopExtension {
    public static let id: String   // "local.mcpb.codedaptive.mootx01"
    @discardableResult
    public static func install(binaryPath: String, version: String,
                               homeDirectory: URL) throws -> [String]
}
```

### `ArgvDispatch`

The one decision point for argv0-based and bare-invocation routing, called by
`MootMain` before argument parsing. Evaluated in order:

1. argv0's last path component is `mootx01-botLink` → prepend `botlink` to the
   arguments (a leading explicit `botlink` is not doubled). This applies to
   argument-carrying invocations too: the symlink is the `botlink` surface.
2. argv0's last path component is `mootx01-proxy` and there are no arguments
   → `proxy`.
3. Otherwise, no arguments and stdin is a pipe → `serve` (an MCP client config
   whose command is `mootx01` with no subcommand starts the server).
4. Otherwise the arguments are returned unchanged.

Rust twin: `cli::resolve_argv0_dispatch` (`rust/src/cli.rs:321-348`) with
`PROXY_INVOCATION_NAME` and `BOTLINK_INVOCATION_NAME`, rules 1 to 3 in the same
order on every OS; a bare Rust invocation on a terminal prints the root usage
and exits 0 (MOOTX01_CLI_SPEC § 5.1).

```swift
public enum ArgvDispatch {
    public static let proxyInvocationName: String    // "mootx01-proxy"
    public static let botLinkInvocationName: String  // "mootx01-botLink"
    public static func resolvedArguments(argv0: String, rawArgs: [String],
                                         stdinIsPipe: Bool) -> [String]
}
```

### `BotLink`, `McpOneShot`, `McpLoopback`

`BotLink` is the engine of `mootx01 botlink` (and the `mootx01-botLink`
symlink): a one-shot MCP transport for an agent whose only channel to the
machine is a one-shot shell. It is a local hop, not a server: it POSTs to the
loopback daemon or spawns a local `serve` subprocess, and nothing else.
`validateLoopbackHTTP` is the security gate: an `--http` value that is not
plain `http` to `127.0.0.1`, `localhost` or `[::1]`, that names any path below
the root, carries a query or fragment, or has a port outside 1–65535, is
refused before any request is built (exit 64, zero requests). The stdin frame
is capped at `maxStdinFrameBytes` (4 MiB). Each invocation writes exactly one
JSON value to stdout. Rust twin: `commands/botlink.rs` (`Outcome`, `Transport`,
`validate_loopback_http`, `parse_kv_arguments`, `ping_engine`, `list_engine`,
`call_engine`, `rpc_engine`, `serialize_stdout`, `MAX_STDIN_FRAME_BYTES`).

`McpOneShot.encodeFrame` returns one newline-free JSON-RPC 2.0 frame, or `""`
when `params` cannot be encoded (a non-JSON value, a non-finite number, or
nesting deeper than 127).
`McpOneShot.subprocessCall` spawns a short-lived `mootx01 serve`, performs the
MCP handshake, sends one frame, reads the matching response and closes stdin;
`query` and `botlink` both call it. `McpLoopback.daemonAlive` is a 250 ms TCP
probe of the loopback port (out-of-range ports return `false`). Rust:
`core::daemon_client::alive` and `post_frame`; the Rust subprocess path is
`commands/query.rs` (private), which sends `initialize` and the call without
the `initialized` notification.

```swift
public struct BotLinkOutcome {
    public let stdoutJSON: Any?
    public let exitCode: Int32
    public init(stdoutJSON: Any?, exitCode: Int32)
}
public struct BotLinkTransport {
    public let kind: String
    public let endpoint: String?
    public let send: (String, Any?) async throws -> [String: Any]?
    public init(kind: String, endpoint: String?,
                send: @escaping (String, Any?) async throws -> [String: Any]?)
}
public enum BotLink {
    public static let maxStdinFrameBytes: Int   // 4 * 1024 * 1024
    public static func validateLoopbackHTTP(_ urlString: String) -> URL?
    public static func readBoundedFrame(from handle: FileHandle,
                                        limit: Int = maxStdinFrameBytes) throws -> String?
    public static func parseArgsJSON(_ s: String) -> [String: Any]?
    public static func parseKVArguments(_ args: [String]) -> [String: Any]
    public static func overlayArguments(base: [String: Any],
                                        overlay: [String: Any]) -> [String: Any]
    public static func parsePong(_ text: String)
        -> (estate: String?, estateId: String?, build: String?, advisories: [String])
    public static func ping(transport: BotLinkTransport) async -> BotLinkOutcome
    public static func list(transport: BotLinkTransport) async -> BotLinkOutcome
    public static func call(verb: String, arguments: [String: Any],
                            transport: BotLinkTransport) async -> BotLinkOutcome
    public static func rpc(frame: String, transport: BotLinkTransport) async -> BotLinkOutcome
    public static func serializeStdout(_ json: Any) -> String
}

public enum McpOneShotError: Error, CustomStringConvertible {
    case noResponse
    case writeFailed(String)
}
public enum McpLoopback {
    public static func daemonAlive(port: Int) -> Bool
}
public enum McpOneShot {
    public static func encodeFrame(id: Int?, method: String, params: [String: Any]) -> String
    public static func subprocessCall(binaryPath: String, serveArgs: [String], frame: String,
                                      expectID: Any?, clientName: String) async throws -> [String: Any]?
}
```

### Serve helpers

The stdio-to-HTTP proxy's frame cap, concurrency gate, disposition and
request-id helpers are ServingLib's bridge core (SERVINGLIB_SPEC § 4 item 5);
`MootInstallerCore` holds none of them (MOOTX01_CLI_SPEC § 5.25).
`ServePortHunt` probes loopback ports for `serve --http auto`, up to
`huntRange` (100) ports above the base; Rust `commands/serve.rs` (private
`hunt`). `ResidentPortProbe` waits for the resident's port to listen after a
start; `ProviderLastExit` reads the daemon provider's last-exit log for the
status explanation. Both Swift only.

```swift
public enum ServePortHunt {
    public static let huntRange: UInt16   // 100
    public static func portIsAvailable(_ port: UInt16) -> Bool
    public static func hunt(from base: UInt16, range: UInt16 = huntRange) -> UInt16?
}

public enum ResidentPortProbe {
    public static func isListening(port: Int, timeoutMs: Int = 400) -> Bool
    public static func waitUntilListening(port: Int, deadlineMs: Int) -> Bool
}

public struct ProviderLastExit: Sendable, Equatable {
    public let outcome: String
    public let reason: String?
    public init(outcome: String, reason: String?)
    public static func logURL(homeDirectory: URL) -> URL
    public static func read(homeDirectory: URL) -> ProviderLastExit?
    public static func parse(_ text: String) -> ProviderLastExit?
    public static func explanationLines(homeDirectory: URL) -> [String]
}
```

### Daemon bundle

The macOS daemon provider ships as a signed app-like bundle,
`Mootx01DaemonProvider.app`, the packaged form of the `mootx01-daemon` shell
over `MootDaemonProvider`. `MootInstallerCore` owns only its placement,
registration and inspection; the shell's modes (`resident`, `self-report`,
`census`, `owner-status`), its exit codes (including the refusal of
`resident`) and the daemon's own contract are in
[MOOTX01_CLI_INTERFACE](MOOTX01_CLI_INTERFACE.md). Swift only: the Linux and
Windows daemon is registered by Rust `core::service`.
`core::service::RegisterOutcome` (`Registered(PathBuf)`,
`ManualInstructions(String)`, `SkippedNoBinary(String)`, `Failed(String)`) is
the public result of service registration (`register_task` on Windows);
`examples/svc_smoke.rs` matches on it. The other service helpers (`register`,
`restart`, `stop`, `systemd_available`, `systemd_user_dir`,
`task_launcher_path`, `repointed_text`, `repointed_task_actions`,
`repoint_task_launcher`, `read_task_actions`) are crate-internal.

- **Paths.** `DaemonBundle` is pure path math. The bundle is installed at
  `~/.mootx01/bin/Mootx01DaemonProvider.app`, inside the `bin/` payload tree so
  it rides the same placement as the CLI binaries. Its LaunchAgent label
  (`DaemonBundle.launchAgentLabel`) is its own, distinct from
  `MootPaths.daemonLabel`, and its `ProgramArguments` always name the bundle
  executable with the `resident` mode argument, never a raw binary.
  `ownedArtifactPaths` is everything the bundle installation owns and the only
  set uninstall may remove; estate databases, receipts, backups, key material
  and census candidates are never in it.
- **Install and activate.** `install` and `upgrade` call
  `LaunchAgent.activateDaemonBundleEnabled`: it writes the enabled plist
  (`RunAtLoad` and `KeepAlive` true), reads it back against the generator's
  bytes, confirms the label and executable, then bootstraps and starts the
  service. `installDaemonBundleEnabled` is the write-and-verify step alone
  (no launchctl). The disabled variant (`makeDaemonBundlePlist`,
  `installDaemonBundleDisabled`) writes the plist with `RunAtLoad` and
  `KeepAlive` false and never bootstraps.
- **Inspect.** `DaemonBundle.runReadOnlyMode` runs one read-only shell mode and
  returns its exit code and one-line JSON report; `install` and `upgrade` run
  `census` through it. `ProviderOwnershipProbe.detect` runs `owner-status`
  after `BundleSignatureVerifier` has checked the bundle executable's static
  code signature: a planted unsigned or wrong-identity binary is reported
  `unauthenticated` and is never executed. `assessDaemonBundleInstallation`
  checks plist, content and executable without launchd and returns a typed
  blocked reason. `observedServerStatus` composes the one status line from the
  registration, the port and the provider's own state; a listening port alone
  proves nothing about identity.
- **Uninstall.** `uninstallDaemonBundle` removes the registration and owned
  artifacts; `reportUninstallPreservation` reports the daemon configuration
  and the estate data separately, and the estate data is always retained by a
  standard uninstall.

```swift
public enum DaemonBundle {
    public static let bundleName: String            // "Mootx01DaemonProvider.app"
    public static let executableName: String        // "Mootx01DaemonProvider"
    public static let bundleIdentifier: String
    public static let launchAgentLabel: String
    public static let residentModeArgument: String  // "resident"
    public static func installedBundleURL(homeDirectory: URL) -> URL
    public static func bundleExecutableURL(homeDirectory: URL) -> URL
    public static func launchAgentPlistURL(homeDirectory: URL) -> URL
    public static func programArguments(homeDirectory: URL) -> [String]
    public static func runReadOnlyMode(_ mode: String,
                                       homeDirectory: URL) -> (code: Int32, output: String?)
    public static func ownedArtifactPaths(homeDirectory: URL) -> [String]
}

public enum LaunchAgent {
    public static let defaultDashboardPort: Int     // 4200
    public static var defaultDashboardURL: String { get }
    public static let providerStdoutLogName: String // "mootx01-provider.out.log"
    public static let providerStderrLogName: String // "mootx01-provider.err.log"

    public enum Status: Sendable, Equatable {
        case installed(plistPath: String, dashboardURL: String)
        case installedDisabled(plistPath: String)
        case binaryNotFound
        case launchctlFailed(String)
    }

    public static func makePlist(label: String, programArguments: [String],
                                 stdoutPath: String, stderrPath: String,
                                 environmentVariables: [String: String] = [:],
                                 runAtLoad: Bool = true, keepAlive: Bool = true) -> String
    public static func makeDaemonBundlePlist(homeDirectory: URL) -> String
    public static func makeDaemonBundlePlistEnabled(homeDirectory: URL) -> String
    public static func installDaemonBundleEnabled(homeDirectory: URL) -> Status
    public static func installDaemonBundleDisabled(homeDirectory: URL) -> Status
    public static func activateDaemonBundleEnabled(homeDirectory: URL) -> Status

    public enum InstallationAssessment: Sendable, Equatable {
        case ok(plistPath: String, executablePath: String)
        case blocked(reason: InstallationBlockedReason)
    }
    public enum InstallationBlockedReason: String, Sendable, Equatable {
        case missingPlist, plistContentMismatch, missingExecutable, executableNotExecutable
    }
    public static func assessDaemonBundleInstallation(homeDirectory: URL) -> InstallationAssessment

    public enum UninstallPreservation: String, Sendable, Equatable { case absent, retained, removed }
    public struct UninstallReport: Sendable, Equatable {
        public let daemonConfiguration: UninstallPreservation
        public let estateData: UninstallPreservation
        public init(daemonConfiguration: UninstallPreservation, estateData: UninstallPreservation)
    }
    public static func reportUninstallPreservation(homeDirectory: URL,
                                                   estateDatabaseURL: URL) -> UninstallReport

    public enum DaemonRegistrationObservation: String, Sendable, Equatable { case none, registered }
    public enum DaemonPortObservation: String, Sendable, Equatable { case unbound, answering }
    public static func observedServerStatus(registration: DaemonRegistrationObservation,
                                            port: DaemonPortObservation,
                                            providerReportedState: String?) -> String
    public static func authenticatedBundledOwner(outcome: OwnershipProbeOutcome) -> String?

    // The moot-mgr agent and the raw-serve daemon plist (MootPaths.daemonLabel).
    public static func install(mgrBinaryPath: String, homeDirectory: URL) -> Status
    public static func installDaemon(binaryPath: String, homeDirectory: URL,
                                     environment: [String: String]) -> Status
    // Restarts the daemon, then moot-mgr, each whose plist exists; a failed daemon
    // restart does not skip moot-mgr. .launchctlFailed names each failure:
    // "daemon: <d>", "moot-mgr: <m>" or "daemon: <d>; moot-mgr: <m>".
    public static func restart(homeDirectory: URL) -> Status
    public static func isDaemonRunning() -> Bool
    public static func stopDaemon() -> Bool
    public static func stopManager(homeDirectory: URL) -> Bool  // launchAgentLabel; false when refused
    public static func stopDaemonBundle(homeDirectory: URL) -> Bool  // DaemonBundle.launchAgentLabel; false when refused
    // Internal, not public: bootstrapJob(plistURL:label:homeDirectory:) (bootout,
    // bootstrap, verify, kickstart; also brings back a job already booted out),
    // bootstrapDaemonBundle(homeDirectory:) (bootstrapJob on the existing bundle
    // plist) and isDaemonBundleRegistered().
    public static func startDaemon(homeDirectory: URL) -> Bool
    public static func uninstall(homeDirectory: URL)
    public static func uninstallDaemon(homeDirectory: URL)
    public static func uninstallDaemonBundle(homeDirectory: URL)
}

public struct BundleSignatureVerifier: Sendable {
    public var verify: @Sendable (URL) -> Bool
    public static let production: BundleSignatureVerifier
    public static let alwaysValid: BundleSignatureVerifier   // tests only
    public func gate(homeDirectory: URL) -> BundleCensusGate
}
public enum BundleCensusGate: Sendable, Equatable {
    case absent
    case verified
    case unverified(userMessage: String)
}
public enum SecStaticBundleVerifier {
    public static func verify(executableURL: URL) -> Bool
}
public enum OwnershipProbeOutcome: Sendable, Equatable {
    case healthy(kind: ProviderKind, preferredKind: ProviderKind?)
    case absent
    case incompatible(verdict: VersionCompatibilityVerdict)   // ServingLib's verdict (SERVINGLIB_SPEC § 4 item 6)
    case unauthenticated
    public var requiresClientOnlyInstall: Bool { get }
    public var blocksInstallByVersionMismatch: Bool { get }
    public var normalInstallProceeds: Bool { get }   // true for .absent and .unauthenticated
}
public struct ProviderOwnershipProbe: Sendable {
    public init()
    public func detect(homeDirectory: URL) -> OwnershipProbeOutcome
}

// EstateEncryptionAliases.swift: the production daemon-control seam for
// ResidentDaemonQuiesce, launchctl through LaunchAgent.
public typealias EstateEncryptionMigrator = EstateEncryption.EstateEncryptionMigrator
extension EstateEncryptionMigrator.DaemonControl {
    public static func launchd(homeDirectory: URL) -> EstateEncryptionMigrator.DaemonControl
}
```

### `DataRetention`

The data-retention policy for `uninstall` and for `install` over an existing
estate. User data (estate databases and the moot-mgr history store) is removed
only behind an explicit typed `yes`, and removal moves it to the Trash, never a
hard delete. The decision matrices are pure functions over flags and prompt
closures. `uninstall --yes` without `--purge` never prompts and never reads
stdin, on a terminal or not: estate data stays in place and uninstall prints
`ⓘ estate data left in place (--yes without --purge; pass --purge --yes to remove): <path>`.
When stdin is not a terminal, the non-interactive line takes precedence.
`--purge --yes` moves the data to the Trash without prompting. The decision
lives in `commands/uninstall/decide_data_removal.rs` (Rust) and
`DataRetention.decideDataRemoval` (Swift). Rust: `commands/uninstall/`
(`data_inventory`, `trash_name`, `trash_data_directory`) and `commands/install.rs`
(`decide_existing_db`, `apply_replace`), crate-private. Uninstall's data removal
reaches the platform trash through `trash_data_directory(configuration,
registered_estate_files, trash: &TrashPath)`, the twin of Swift
`DataRetention.trashDataDirectory(_:registeredEstateFiles:using:)`. A reuse goes through
`commands::adopt_reused_estate::adopt_reused_estate` (Rust, public) and
`ReusedEstateAdoption.adopt` (Swift, module `mootx01`): each opens a non-empty
estate through PersistenceKit, gives a zero-length one only the pre-encryption
orphan check, and leaves an absent one alone (MOOTX01_CLI_SPEC 5.20); then it
trashes the moot-mgr store and activates the estate.

```swift
public enum DataRetention {
    public enum DataDecision: Equatable { case trash; case leave(String); case aborted }
    public static func decideDataRemoval(purge: Bool, yes: Bool, interactive: Bool,
                                         offer: () -> Bool, confirm: () -> Bool) -> DataDecision
    public enum ExistingDbChoice: Equatable { case reuse, replace }
    public enum DbDecision: Equatable { case untouched(String); case reuse; case replace; case aborted }
    public static func decideExistingDb(flag: ExistingDbChoice?, yes: Bool, interactive: Bool,
                                        choose: () -> Bool, confirm: () -> Bool) -> DbDecision
    public static func dataInventory(defaultDatabaseURL: URL?, namedDatabaseURLs: [URL],
                                     configurationDirectory: URL) -> String?
    public static func estateExists(databaseURL: URL) -> Bool
    public static func managerStoreDirectory(in configurationDirectory: URL) -> URL
    public typealias Mover = @Sendable (URL) throws -> Void
    public static let systemTrash: Mover
    public static var trashName: String { get }
    public static func trashDataDirectory(_ configurationDirectory: URL,
                                          registeredEstateFiles: [URL],
                                          using move: Mover = systemTrash) throws
    public static func externalEstateFiles(configurationDirectory: URL,
                                           registeredEstateFiles: [URL]) -> [URL]
    public static func applyReuse(configurationDirectory: URL, using move: Mover = systemTrash) throws
    public static func applyReplace(estateFiles: [URL], configurationDirectory: URL,
                                    using move: Mover = systemTrash) throws
}
```

### `ReleaseDownloader`, `UpdateAdvisor`

`ReleaseDownloader` backs `mootx01 upgrade` from a published release: it reads
the latest tag, downloads the archive, verifies its SHA-256 checksum and
minisign signature, refuses any tarball member whose name escapes the
extraction directory (`validateTarballMembers`) and replaces the placed binary.
`validateRegularMembers` (only regular files and directories) is applied by
`models install` to model tarballs, not by the binary upgrade. In the Rust port
the release asset is `mootx01-<version>-<os>-<arch>.zip` on Windows and
`mootx01-<version>-<os>-<arch>.tar.gz` on every other OS (`release_asset_name`);
`download_and_verify` downloads that asset and extracts it with `tar -xf` on
every OS, Windows included. `place_binary` places `mootx01` and, from the same
extracted archive, `mootai` beside it, and on Windows `DirectML.dll`
(`upgrade_placements`); a sibling the archive does not carry is not placed.
`UpdateAdvisor` caches one release probe for
`ttl` (24 h), bounds each probe by `probeTimeout`, and returns the newer-release
advisory line or `nil`; `MOOTX01_NO_UPDATE_CHECK` disables it. Rust twins:
`core::release` (`REPO`, `latest_version`, `latest_version_within`, `is_newer`,
`platform`, `release_asset_name`, `download_and_verify`, `verify_minisign_signature`, `sha256_hex`,
`place_binary`, `upgrade_placements`, `unsafe_member_reason`, `validate_tarball_members`,
`ReleaseError`) and `core::update_advisor` (`UpdateAdvisor::new`,
`with_parts`, `advisory`, `DEFAULT_TTL`).

Every `minisign` child that release verification spawns is bounded by 30 s:
the `--version` presence probe and the `-V` run in the Rust port
(`MINISIGN_TIMEOUT`), and the one `-V` run in the Swift port
(`ReleaseDownloader.minisignTimeout`); Swift has no presence probe. On expiry
the child is killed and given a 2 s grace to be reaped (`MINISIGN_REAP_GRACE`,
`minisignReapGrace`), after which the error is returned regardless. Verification
then fails closed as `ReleaseError::Checksum` (Rust) or
`UpgradeError.signatureVerificationFailed` (Swift), with a message that names the
child and the bound in milliseconds. An absent `minisign` gives the same
install-hint text in both ports (`MINISIGN_INSTALL_HINT`, `minisignInstallHint`):
`ReleaseError::Network` in Rust, `UpgradeError.signatureVerificationFailed` in
Swift. Swift runs `minisign` through `/usr/bin/env`, so an exit 127 from `env`
is the absent case and reports the same hint. Both ports stage the embedded
public key beside the signature file under a random name
(`mootx01-minisign-pub-<uuid>.pub`), created exclusively at mode 0600 (an
existing file or symlink at that path fails verification closed), and remove
it, and the stderr capture beside it, on every path including the timeout kill.

```swift
public struct ReleaseDownloader: Sendable {
    public let repo: String
    public let currentVersion: String
    public init(repo: String, currentVersion: String)
    public func latestTag() async throws -> String?            // nil unless strictly newer
    public func latestTagIgnoringOrder() async throws -> String?
    public static func isVersion(_ a: String, newerThan b: String) -> Bool
    public func download(tag: String) async throws -> URL
    @discardableResult
    public func replace(newBinary: URL, homeDirectory: URL) throws -> String
    public static func sha256Hex(fileURL: URL) throws -> String
    public static func validateTarballMembers(tarballURL: URL) throws
    public static func validateRegularMembers(tarballURL: URL) throws
}

public actor UpdateAdvisor {
    public init(installedVersion: String, ttl: TimeInterval = 24 * 60 * 60,
                probeTimeout: TimeInterval = 4,
                environment: [String: String] = ProcessInfo.processInfo.environment,
                now: @escaping @Sendable () -> Date = { Date() },
                latestNewerTag: @escaping @Sendable () async throws -> String?)
    public func advisory() async -> String?
}
```

## § 3: Public functions

No free function or global constant is public. Every operation is a static
member of a § 2 namespace.

### CLI command surface (`mootx01` executable)

The root command is `@main struct Mootx01: AsyncParsableCommand`
(command name `mootx01`). The full registry of both ports (every subcommand,
its platforms, argv dispatch and exit codes) is in
[MOOTX01_CLI_INTERFACE](MOOTX01_CLI_INTERFACE.md). The commands whose
contracts this document carries, plus the settings commands documented below:

| Subcommand | Command name | Swift registration | Shown in --help |
|---|---|---|---|
| `ServeCommand` | `serve` | macOS only | yes |
| `InstallCommand` | `install` | all | yes |
| `UpgradeCommand` | `upgrade` | macOS only | yes |
| `UninstallCommand` | `uninstall` | all | yes |
| `DbCommand` | `db` (subcommands: `create`, `register`, `unregister`, `list`, `open`, `delete`) | all | yes |
| `ModelsCommand` | `models` (subcommand: `install`) | all | yes |
| `RecallEffortCommand` | `recall-effort [LEVEL] [--db <name>\|<dir>/<name>]` | all | yes |
| `CandidatePickCommand` | `candidate-pick [PICK] [--db <name>\|<dir>/<name>]` | all | yes |
| `JevJudgeCommand` | `jev-judge [on\|off] [--key-stdin] [--clear-key] [--allow-plaintext-key] [--db <name>\|<dir>/<name>]` | all | yes |
| `StatusCommand` | `status` | all | yes |
| `QueryCommand` | `query` | all | yes |
| `EnableCommand` | `enable <feature>` (`memory-tool`, `harness-memory`, `codex-memory`) | all | yes |
| `DisableCommand` | `disable <feature>` (`memory-tool`, `harness-memory`, `codex-memory`) | all | yes |
| `CodexMemoryCommand` | `codex-memory` (subcommands: `doctor`, `import-chronicle`) | all | yes |
| `CodexHookCommand` | `codex-hook` | all | no (internal) |
| `HookCaptureCommand` | `hook-capture` | all | no (internal) |

"Swift registration" is where the Swift port registers the command: `serve`
and `upgrade` are registered only in the macOS build. The Rust port, which
ships on Linux and Windows, implements `serve` and `upgrade` natively.

`UninstallCommand` chooses its clients with a picker (Swift `AgentPicker`
with `purpose: .uninstall`; Rust `pick_wired` in `commands/uninstall/pick_wired.rs`,
which calls `prompt_select`), both ports: on a terminal the picker shows the
wired clients pre-checked; `--target` skips the picker; `--yes` or a non-TTY
stdin takes the wired clients without a prompt. A client is wired when its own
resolved config carries the server entry; a project `.mcp.json` does not count,
except in Rust under `--location local`, where the `claude-code` entry in the
project `.mcp.json` counts (Swift uninstall has no `--location`). An empty choice prints `No clients selected.` and exits 0. No
typed `yes` confirms the client choice, in either port.

The parser implies no subcommand of its own. Routing before parsing is `ArgvDispatch`
(§ 2): argv0 `mootx01-botLink` routes to `botlink`; a bare `mootx01-proxy`
routes to `proxy`; a bare `mootx01` with piped stdin routes to `serve`, so an
MCP client config whose command is `mootx01` with no arguments starts the
server. A bare `mootx01` on a terminal prints usage and exits 0. The Rust port
applies the same three routes on every OS; the Swift routing is macOS-only
(MOOTX01_CLI_SPEC § 5.1).

`DbCommand` subcommands, both ports: `db create <name>|<dir>/<name>` creates
an estate (a bare name at the default location, registered; `<dir>/<name>` at
that place, unregistered); `db register <name>|<dir>/<name>` registers an
existing estate in the catalog without touching its files; `db unregister
<name>` forgets a registered estate without touching its files (`--db
<dir>/<name>` still attaches it); `db list` lists the registered estates, active
first; `db open <name>` makes a registered estate the active one; `db delete
<name> [-y]` deletes a registered estate's files and record. Four refusals run before
owner authentication, each one line with exit 1 and its exact text in
MOOTX01_CLI_SPEC § 5.14: an unknown name, `default`, the active estate, and a
mounted estate, whose line is ``'<name>' is mounted; run `mootx01 db unmount <name>` first.``
Authentication is checked after those four and before the typed confirmation or any
file removal: the
secret-tier password on Rust, LocalAuthentication approval at tier `secret` on
Swift (macOS only; off macOS the command refuses). `-y` skips the typed
confirmation and never the authentication (MOOTX01_CLI_SPEC § 5.14). The live-resident
refusal is the last check, after authentication, the confirmation and the directory
guard (MOOTX01_CLI_SPEC § 5.14, step 8). It refuses with one line, both ports exit 1:
`cannot delete estate '<name>': mootx01 process <pid> is serving it; stop that process and rerun; nothing was removed`. Rust only:
`db set-password <restricted|secret>` sets or changes one tier's password for
the install, and `db create <name> --no-sensitive-tiers` creates an estate
without prompting for tier passwords (MOOTX01_CLI_SPEC § 5.15). Every
subcommand opens the catalog through `EstateOpen`.

`RecallEffortCommand` (`recall-effort`) and `CandidatePickCommand`
(`candidate-pick`), both ports (Rust `commands/recall_settings.rs`), read or
set the server recall settings (GENIUSLOCUSKIT_SPEC § Recall settings), the
`recall.effort` and `recall.candidate_pick` rows of the preferences table of
the estate `--db` names (default the active estate), opened the way
`preference` opens it:

```
recall-effort                 low (default)          the level in force; "(default)" when unset
recall-effort high            recall_effort high     set low|medium|high|ultra, print the read-back
candidate-pick                score (default)
candidate-pick legacy         candidate_pick legacy  set score|legacy, print the read-back
```

A value outside the set prints `recall.effort must be low, medium, high or
ultra` (`recall.candidate_pick must be score or legacy`) on stderr and exits 1
before the estate is opened; a set refused because the other row is refused
prints that row's reason the same way and writes nothing. The command writes
the row only: a running server reads it at its next start
(`moot_recall_effort_set` / `moot_recall_candidate_pick_set` set a running
server).

`JevJudgeCommand` (`jev-judge`), both ports (Rust `commands/jev_judge.rs`),
reads or sets the optional cloud fact judge (FACTEXTRACTIONKIT_SPEC § Jev
judge), the `fact_judge_jev.switch` and `fact_judge_jev.key` rows of the
preferences table of the estate `--db` names (default the active estate),
opened the way `preference` opens it:

```
jev-judge                     jev_judge off (default); key not set     the setting; never the key
jev-judge on                  jev_judge on (setting); key not set      turn it on or off, print the read-back
jev-judge --key-stdin         jev_judge off (default); key set         read the TypeSafe API key from stdin (one line)
jev-judge --clear-key         jev_judge on (setting); key not set      remove the key row
--allow-plaintext-key                                                   store a key on an estate that keeps its preferences in clear
```

This command is the only way to set the key or turn the judge on: the MCP
surface can only turn it off or clear the key (ruling J1 B; ARIA_MCP_SPEC
§ 8.5.2). On an estate that stores its preferences in clear (a plaintext
estate, transient estates included, or PostgreSQL without row encryption) a
key is refused unless `--allow-plaintext-key` is given (ruling J4 B): the
command prints `this estate stores its preferences in clear (a plaintext
estate, or PostgreSQL without row encryption), so the Jev key would be readable
on disk; pass --allow-plaintext-key to store it anyway` on stderr, exits 1 and
writes nothing. Benchmark estates, which are plaintext, opt in. Each write of
the switch or the key, and each clear, is audited without its value
(GENIUSLOCUSKIT_SPEC § Estate preferences table).

The key is read from standard input, never from the command line (the shell
history and the process table would keep it), stored trimmed, and never
printed: the output shows only whether a key is set. Off by default: nothing
leaves the machine until a key is set and the judge is on. A switch other than
`on` / `off` (`fact_judge_jev.switch must be on or off`), `--key-stdin` with
`--clear-key` (`set a Jev key or clear it, not both`) and a blank key line
(`the Jev key is empty`) print the reason on stderr and exit 1 before the
estate is opened; a key outside visible ASCII is refused the same way (`the
Jev key must be visible ASCII characters, with no spaces`) with nothing
written. On a terminal the key is typed with echo off after a prompt on
stderr; piped input is read as it comes. Turning the judge off or clearing the
key stops it at once in a running server (the judge reads the key in force
before each request); turning it on takes effect when the server next builds
its fact extractor (`moot_jev_judge_set` can turn a running server's judge off or clear its key). The tiered
permission default allows `moot_jev_judge_status` and asks for
`moot_jev_judge_set`.

`PreferenceCommand` (`preference`), both ports, also reads and sets the fact
chain's three preferences-table rows: `fact_extraction.judge` (`on`, `off`),
`fact_extraction.threshold_mode` (`bins`, `curves`) and (2.39.0)
`fact_extraction.extractor_unit` (`gpu`, `neural_engine`); `list` prints all three, an
unset row prints `default` (for the first two the installed package then
decides; the extractor unit is then `gpu`), and a value outside the row's set is refused (`invalid value '<v>' for '<key>'; allowed:
...`). They take effect when the server next builds its fact extractor.
It also turns fact extraction on or off for the estate, both ports: `preference set fact-extraction on|off`
writes the estate's `feature_preference.fact-extraction` row (enabled or not) through GeniusLocusKit's one writer
of that row, `setFactExtractionEnabled` / `set_fact_extraction_enabled` (ADR 0230), and prints `fact-extraction <on|off>`
read back; `preference get fact-extraction` prints the bare value `on` or `off`, as every other `preference get`
does, and prints `off` for an absent row; `list` prints it first.
This is the only product path that opens the fact-extraction gate (GENIUSLOCUSKIT_SPEC § FACT_EXTRACTION_DUTY,
*The gate (off by default)*; ADR 0224); a running server reads the row before each fact batch. A generic
`preference set feature_preference.fact-extraction <json>` that changes `enabled` is refused by GeniusLocusKit
(an absent row counts as disabled), and the command prints that refusal as its error; one that keeps `enabled` is
stored (ADR 0233). Status: the opt-in is not built; the generic refusal is built.
It also reads and sets the per-kind quality levels (2.35.0):
`preference get fact_extraction.level.<kind>` prints the level (`90` when
unset), `preference set fact_extraction.level.<kind> <95|90|85|80|75>` writes
it and prints `<key> <level>` read back, and `list` prints one
`fact_extraction.level.<kind> <level>` line per fact kind (the 39 finder
templates, `FactQualityLevelSetting.kinds`) after the stage rows. An unknown
kind (`unknown fact kind '<kind>'`) or level (`invalid level '<v>' for fact
kind '<kind>'; allowed: 95, 90, 85, 80, 75`) is refused before the estate is
opened, so a refusal creates nothing. A level takes effect when the server
next builds its fact extractor; the tiered permission default allows
`moot_fact_quality_level_status` and asks for `moot_fact_quality_level_set`.

`HookCaptureCommand` (`hook-capture`) is the PreToolUse hook handler
invoked by `~/.mootx01/hooks/capture-harness-memory.sh`. It is
registered in the subcommand list but hidden from `--help`
(`shouldDisplay: false`). It reads a Claude Code PreToolUse JSON event
from stdin and emits a JSON `permissionDecision` response to stdout.

`EnableCommand` (`enable harness-memory`) and `DisableCommand`
(`disable harness-memory`) accept the following flags:

```
enable harness-memory [-y/--yes] [--ingest-all]
  -y / --yes        Suppress all confirmation prompts.
  --ingest-all      Ingest all existing project memory files without per-project prompts.

disable harness-memory [-y/--yes] [--restore-all | --no-restore]
  -y / --yes        Suppress all confirmation prompts.
  --restore-all     Restore all estate memories to disk without per-project prompts.
  --no-restore      Skip the restore offer entirely.
```

`enable harness-memory` runs the same steps every time, in both ports, whether or
not Harness Memory Mode is already enabled (ADR 0133):

1. The resident daemon must answer. When it does not, the command refuses on
   stderr, changes nothing and exits 1.
2. It reads the Claude Code settings file. A file that is not valid JSON stops the
   command before it asks anything: an error on stderr names `settings.json` and
   the parse error, nothing changes, and the command exits 1.
3. It lists the changes it will make and asks `Proceed? [y/N]`. Any answer but yes
   (MOOTX01_CLI_SPEC § 5.26) prints `Cancelled — no changes made.`, changes nothing
   and exits 0. `--yes` answers this question and no other.
4. It makes the settings, hook script and CLAUDE.md changes. A change already in
   place is left as it is, and the hook script is written again, so running
   `enable` again puts a damaged setup right.
5. It runs the ingest sweep. With no project memory to ingest it says so and ends.
   Otherwise it asks once per project (MOOTX01_CLI_SPEC § 5.26); `--ingest-all`
   drops only those questions and ingests every project.

Before a command changes the Claude Code settings file for Harness Memory Mode
(`enable harness-memory`, `disable harness-memory`, and any other command that
turns the mode off), it copies the file beside itself as
`settings.json.mootx01-bak-<YYYYMMDD-HHMMSS>`, the time in UTC. The name is the
same in both ports (ADR 0134):

- A run that leaves the file's content as it is writes nothing and makes no copy.
  When there is no settings file, there is nothing to copy.
- When a copy of that name is already there, it is kept and no second copy is
  made.
- When the copy cannot be made, the command stops before it changes the file.

When Harness Memory Mode is not enabled (the Claude Code settings file holds no
entry for its hook), `disable harness-memory` prints
`Harness Memory Mode is not currently enabled — nothing to disable.` and stops:
it asks nothing, changes nothing, makes no restore offer and exits 0, in both
ports (ADR 0125). Otherwise it first asks
`Disable Harness Memory Mode and restore auto-memory? [y/N] `. Any answer but
yes (MOOTX01_CLI_SPEC § 5.26) prints `Cancelled — no changes made.`, changes
nothing and exits 0; `--yes` skips the question (ADR 0125).

After that, `disable harness-memory` takes the mode out in three steps, in this
order, in both ports, printing one line after each and a last line after them
(`<hook path>` is the hook script's absolute path):

```
  ✓ ~/.claude/settings.json restored (auto-memory re-enabled, hook removed)
  ✓ hook removed: <hook path>
  ✓ memory-governance block removed from ~/.claude/CLAUDE.md
  ✓ Harness Memory Mode disabled
```

The settings step takes out the hook entry and `autoMemoryEnabled` (below) and
writes the file only when that changes it. The hook step removes the hook script
when one is there. The CLAUDE.md step removes the memory-governance block when the
file holds it. Each line is printed whether or not its step had anything to change.
A step that fails stops the command with an error that names its file, and the
steps after it do not run. A directory at the hook path is not the hook script
mootx01 placed: the hook step leaves it and fails, naming the path, with the reason
`a directory, not the hook script mootx01 placed` (ADR 0143).

`enable harness-memory` sets `autoMemoryEnabled` to `false` in the Claude Code
settings file. `disable harness-memory`, and the harness-memory step of
`mootx01 uninstall` (Uninstall, below), remove that key only when its value is
`false`, which puts Claude Code's auto-memory back at its default. A `true`
there already has auto-memory on and is left as it is, in both ports (ADR 0138).

A settings file that is not valid JSON stops `disable harness-memory` before it
asks anything, in both ports: it prints `Error: parse settings.json: ` and the
parse error on stderr, changes nothing and exits 1.

The restore offer asks once per project, with a `[y/N]` answer (MOOTX01_CLI_SPEC
§ 5.26), unless a flag answers it: `--restore-all` and `--yes` restore every
project without asking, and `--no-restore` skips the offer (ADR 0124). It takes
the projects in byte order of their slugs and asks
`  Restore N memory file(s) to project '<slug>'? [y/N] `; a project declined
prints `  Skipped '<slug>'` (ADR 0125).

`--no-restore` answers the offer before the resident daemon is reached: the command
prints `  Restore skipped (--no-restore).` and makes no daemon call, whether the
daemon is up or down. Without `--no-restore`, a daemon that does not answer ends
the offer with these two lines, and the command exits 0 (ADR 0129):

```
Note: daemon not reachable — cannot offer estate restore.
Estate memories remain in the estate and can be recalled with moot_memory_search.
```

A blank line comes before the offer's first line. When the daemon answers, the
command prints `Checking estate for memories to restore...`, makes the offer, and
ends it with `Restore complete: restored N, skipped N, failed N`, in both ports.
`restored` counts the files written. `skipped` counts the files already on disk at
their place and the rows under `harness/` or `harness-import/` whose location is not
`<prefix>/<slug>/<name>` with a safe slug and name (§ Harness Memory Mode types): each
is one path segment, naming a plain file, on every OS, so a slug or name holding `..`,
`/`, `\` or `:`, or starting with a dot, is skipped in both ports (ADR 0146, ADR 0148).
Status: both ports skip a colon only as the second character after a letter (a
drive-qualified slug or name), so a name such as `x.md:stream` is not skipped. `failed`
counts the files that could not be written, and is 1 when the estate cannot be
listed. A declined project adds to none of them. When the estate cannot be listed,
the line `  ✗ estate memories could not be listed: <reason>` comes before the
summary, `<reason>` being the port's text for the failed listing (the daemon's
refusal, a malformed page, a cursor that keeps restarting), and nothing is written
(ADR 0146).

`enable` and `disable` take `-y` and `--yes` in both ports (ADR 0125).

`enable` and `disable` take one feature name. The features and their flags:

```
enable memory-tool               set MOOTX01_MEMORY_TOOL=1 for the resident daemon
disable memory-tool              remove it
enable harness-memory            flags above
disable harness-memory           flags above
enable codex-memory [--yes] [--mode augment|moot-only] [--automatic-recall]
  --mode              augment (default) leaves Codex's native memory settings alone;
                      moot-only backs up config.toml and disables them.
  --automatic-recall  opt in to bounded recall on each prompt (off by default).
disable codex-memory             restore only the native-memory keys an earlier
                                 moot-only enable changed, then record the feature
                                 disabled (automatic recall off); Codex's generated
                                 memory files are never modified
```

`--restore-all` and `--no-restore` are mutually exclusive: both ports refuse the
pair as a usage error before any change, with
`Error: '--restore-all' and '--no-restore' are mutually exclusive.` on stderr and
exit 64 (ADR 0125). `enable
memory-tool` edits the resident daemon's environment: on macOS the daemon
LaunchAgent plist's `EnvironmentVariables` (`mootx01 install` must have run),
on Linux and Windows the Rust port's `features.env`. `enable codex-memory`
refuses when the resident daemon does not answer on its port, and refuses an
unknown `--mode`. `disable codex-memory` exits 1 naming the file when the
snapshot or `config.toml` cannot be read or written; with `config.toml` absent
it warns and writes nothing; moot-only without a snapshot warns. An unknown feature prints the available features and exits
1.

Port differences: `codex-memory` as an `enable`/`disable` feature, and its
`--mode` and `--automatic-recall` flags, are Swift only; the Rust `enable` and
`disable` accept `memory-tool` and `harness-memory`, and Rust carries
`codex-memory doctor`, `codex-memory import-chronicle` and the hook handler.

## § 4: Errors

```swift
public enum AgentPickerError: Error, CustomStringConvertible {
    case unknownClient(String)
}

/// Errors thrown by `LiveDaemonClient` (JSON-RPC 2.0 over loopback HTTP).
public enum DaemonError: Error, Sendable {
    case httpError(Int)     // non-200 HTTP response code
    case parseError         // body not JSON-RPC 2.0, or a tool result missing a required field
    case refused(code: String, message: String)
                            // the daemon said no: an ARIA v2 refusal frame (HTTP 200, result.isError,
                            // structuredContent.error.code) or a top-level JSON-RPC error (code "rpc_error")
}
```

```swift
/// Errors raised while wiring a client's MCP config. The installer refuses
/// rather than overwrite a config it cannot merge safely.
public enum InstallerError: Error, CustomStringConvertible {
    case malformedConfig(path: String, detail: String)
        // "Refusing to modify <path>: <detail>"
    case unsupportedConfigFormat(format: String, client: String, path: String)
}

/// The embedded install bundle disagrees with the executable's ARIA release.
public enum InstallBundleError: Error, Equatable {
    case ariaReleaseMismatch(bundle: String, executable: String)
    case missingAriaBundleIdentity(version: String)
}

/// `McpOneShot.subprocessCall` failures.
public enum McpOneShotError: Error, CustomStringConvertible {
    case noResponse
    case writeFailed(String)
}

/// The online upgrade path (`ReleaseDownloader`).
public enum UpgradeError: Error, Sendable {
    case invalidAPIResponse(String)
    case checksumMismatch(String)
    case signatureVerificationFailed(String)   // minisign check of checksums.txt
    case extractionFailed(String)
    case permissionDenied(String)
}

/// A POSIX failure while writing Codex's config.toml.
extension CodexConfigWriter {
    public struct WriteError: Error, Equatable {
        public let path: String
        public let errno: Int32
    }
}
```

Every other install, uninstall and path operation throws the underlying
Foundation or PersistenceKit error directly (FileManager, JSON decoding,
SQLite open). `MootProductIdentity.Settings.WriteError` is the settings
writer's error (§ `MootProductIdentity.Settings`).

Rust: `core::merge::MergeError` (`MalformedConfig { path, detail }`,
`Io`, `Json`) is the config-wiring error and `core::release::ReleaseError`
(`Network`, `Checksum`, `Io`) the release path's; the commands report other
failures as `String`.

## § 5: Conformance test entry points

Run from the repository root:

```
make test-one DIR=apps/mootx01        # Swift: MootInstallerCoreTests, Mootx01CLITests and the daemon test targets
make test-one DIR=apps/mootx01/rust   # Rust: the mootx01 crate
```

The estate-open step list is gated in both ports against
`Tests/Fixtures/estate_open_steps.json` (§ `EstateOpen`).

## § 6: Examples

```swift
import MootInstallerCore
import Foundation

let home = FileManager.default.homeDirectoryForCurrentUser
let cwd = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)

// Pick the MCP clients to wire (non-interactive: all detected).
let clients = try AgentPicker.pick(yes: true, target: nil, purpose: .install, homeDirectory: home)

// Wire mootx01 into each client's config (global install).
for client in clients {
    try Installer.install(
        client: client,
        binaryPath: "/usr/local/bin/mootx01",
        daemonURL: MootPaths.residentEndpointURL,
        homeDirectory: home,
        workingDirectory: cwd,
        local: false
    )
}

// The active estate's database, from the estate catalog (GeniusLocusKit).
let estate = try EstateCatalog.open().active.databaseURL
```

---

*End of Installer Interface.*

## Security repair contract

### External-estate purge boundary

Full uninstall includes each existing external estate's catalog-owned files
and encryption sidecars, preserving the user-controlled directory and unrelated
siblings. Both ports list the actual external paths before interactive
confirmation. The controlled configuration directory is moved last, after
all external owned files succeed. A partial failure reports that some data
may remain and does not claim an atomic purge.

## Matrix upgrade convergence

Upgrade invokes the floor-selected GLK capsule under the existing exclusive,
staged installer/upgrade boundary. Normal use stays stopped during preservation
of calibration, retirement of matrix_snapshot, creation of record storage,
regeneration from authoritative data, verification and physical reclamation.
The format stamp advances only after success; failure leaves a retryable upgrade,
not a successfully upgraded estate. An interrupted rebuild restarts. A completed
rebuild with pending reclamation retries only maintenance. No online handover
or conversion of legacy matrix cells is required. Report rebuild and measured
disk reclamation separately.
Fresh estates create only records. Installer adapters implement no matrix SQL
and never silently discard unreadable calibration.

## Recall time convergence

`mootx01 upgrade` (full, transient, and `--backfill-only`) runs a recall time
convergence step in both ports, directly after the shared-content reclaim
(after the whole-record vacuum, the first estate open), at every call site.
It rewrites each `recall_trace.recalledAt` an earlier Rust build wrote in the
whole-second form into the millisecond form both ports write and every recall
window compares in (LOCUSKIT_SPEC I-7, GENIUSLOCUSKIT_SPEC § Re-projection,
Recall time convergence). SQLite only. The step is idempotent: a converged
estate rewrites nothing. Like every data step, it quiesces the resident daemon
only when the estate is the resident one. It prints one line:

```text
  ✓ recall times: <rewritten> rewritten to milliseconds, <unreadable> unreadable left unchanged (of <examined> recall traces)
```

On failure it prints `✗ recall time convergence failed: <error>`, rows
already rewritten keep the millisecond form, and the upgrade exits non-zero on
every route (MOOTX01_CLI_SPEC § 5.3). A stored text the reader refuses is counted unreadable and left; it
never fails the step. The internal entry points are Swift
`UpgradeCommand.runRecallTimeConvergence(estate:home:)` and Rust
`commands::upgrade::run_recall_time_convergence`; the `--backfill-only` help
lists the step.

## Preference table migration

`mootx01 upgrade` (full, transient, and `--backfill-only`) runs a preference
table migration step in both ports, after the estate manifest refresh, at every
call site (GENIUSLOCUSKIT_SPEC § Estate preferences table). On a PostgreSQL estate,
the order on every route is: manifest refresh, then the PostgreSQL audit-layout
ladder and the estate-ID schema archive (MOOTX01_CLI_SPEC § 5.5), then this step.
Those two PostgreSQL steps do nothing on a SQLite estate, so there the step follows
the refresh with nothing between them.

First it folds the estate settings an older build kept in the estate manifest
(`estate_meta`) into the table (2.37.0; GENIUSLOCUSKIT_SPEC *The estate
settings*): the nine on/off and engine switches (`fact_extraction`,
`consolidation`, `contradiction_sweep`, `cross_encoder_routing`, `maintenance`,
`adaptive_recall`, `fact_extractor`, `chest_contradiction_candidates`,
`chest_recall_diversity`), `fact_confidence_floor`, `modes_config`,
`feature_preference.<taskId>` and `device_execution.<deviceId>.<taskId>`. Each
manifest value is copied exactly into a row the table does not hold (a row the
table holds, set by this build after it was installed, is kept), in one
transaction, except `feature_preference.fact-extraction`, which is never copied:
only the deliberate opt-in writes that row (GENIUSLOCUSKIT_SPEC § FACT_EXTRACTION_DUTY,
*The gate*; ADR 0228). Only after that commits are the rows removed from the
manifest, that one included whatever its value, so an opt-in an older build stored is dropped and the gate stays
shut; a second run finds none and writes nothing. Nothing reads these keys
from the manifest after the step. SQLite estates only: the Rust step prints
`· preference table: a PostgreSQL estate's manifest settings are not moved
(forward-only)` for a PostgreSQL estate. It prints:

```text
  ✓ preference table: nothing to move from the estate manifest
  ✓ preference table: <copied> of <found> estate manifest setting(s) copied, all <found> removed from the manifest (<keys>)
```

A failure fails the step with `✗ preference table migration failed: <reason>`
and `config.json is unchanged. Run \`mootx01 upgrade\` to retry.`; a failed
table write leaves the manifest unchanged, a failed removal leaves the rows for
the next run.

Then it creates the estate's preferences table when absent and moves `recall.effort`,
`recall.candidate_pick`, `fact_extraction.judge` and
`fact_extraction.threshold_mode` out of the settings `config.json` into it:
each value is copied exactly into a row the table does not hold (a row the
table holds is kept), once per estate: the copy and an import marker row commit
in one transaction, and an estate holding the marker (imported before, or
provisioned after the move) takes nothing, so a row cleared later stays
cleared. The moved keys are removed from `config.json` (a section left empty is
removed, through `Settings.removeValues` / `settings::remove_values`) only
after that commits. A transient estate's file is its own. Every registered
estate shares the product configuration directory's file, so the same run
imports every other registered estate too. A sibling registered estate whose
database is missing has not taken them yet: it waits, is named in the `·` line
below, and the keys stay. Any other sibling failure fails the step in both ports
and the keys stay: a failed read of the moved values, a catalog that cannot be
read, a sibling whose key does not resolve, whose storage does not open, or whose
import write fails (Swift `importIntoOtherRegisteredEstates`, Rust
`import_into_other_registered_estates`, each returning the owner's error). A
second run is a no-op. SQLite and (Rust) PostgreSQL estates both get the table,
PostgreSQL forward only. Like every data step, it quiesces the resident daemon
only when the estate is the resident one, and opens the estate only once that
is done. It prints:

```text
  ✓ preference table: nothing to move from config.json
  ✓ preference table: <copied> of <found> moved preference(s) copied (<rows>)
  ✓ preference table: the moved keys are removed from config.json
  · preference table: config.json keeps the moved keys until these registered estates are upgraded: <names>
```

A `config.json` the readers refuse (not a well formed object, a repeated key,
a moved section that is not an object, a moved value that is not a string), or a
sibling failure above, fails the step with
`✗ preference table migration failed: <reason>` and
`config.json is unchanged. Run \`mootx01 upgrade\` to retry.`, and the upgrade
fails on every route (MOOTX01_CLI_SPEC § 5.3); `config.json` keeps the moved keys.
A refused `config.json` changes neither the table nor the file. A sibling that took
its import before a sibling failure keeps it (its marker row makes a rerun skip
it). The
internal entry points are Swift `UpgradeCommand.runPreferenceTableMigration(estate:home:)`
and Rust `commands::upgrade::run_preference_table_migration`; the
`--backfill-only` help lists the step.

## Vault-class backfill

`mootx01 upgrade` (full, transient, and `--backfill-only`) runs a vault-class
backfill step in both ports, directly after the preference table migration, at
every call site (rulings J2 A and V1 A; LOCUSKIT_SPEC § operationalBitmap bit
30, VAULTKIT_SPEC B-12). Vault import marks every drawer it captures as
vault-class (LocusKit operational bit 30), which keeps its text from the cloud
Jev judge. This step marks the drawers imported before the mark, through
`VaultClassMarker.backfill` / `vault_class_marker::backfill`, in one
transaction. It matches the rows LocusKit's vault-import rule matches
(`VaultImportRule.matches` / `vault_import_rule::matches`: operational capture
channel `importedFile` and an `addedBy` that is not the JSON or palace
importer's fixed actor, `jsonimportbridge-import` or `palacebridge-import`).
On each match it sets bit 30 and no other bit. Bit 18, the reserved locked zone
(SPEC_LOCKED_ZONE), is untouched by this step and by every other upgrade step
(ruling R2 A, 2.28.0). `<n>` counts the rows changed; a second run changes
nothing. SQLite only: on a PostgreSQL estate (Rust) the step is skipped,
forward-only (Bob 2026-10-06), and new vault imports are marked there as
everywhere. A drawer the step has not reached (an estate not yet upgraded, or
any PostgreSQL estate) is still refused by the Jev gate, which reads the same
rule (FACTEXTRACTIONKIT_SPEC § Jev judge). Like every data step, it quiesces the resident daemon only when the
estate is the resident one, and opens the estate only once that is done. It
prints:

```text
  ✓ vault-class marks: nothing to backfill
  ✓ vault-class backfill: <n> vault-imported drawer(s) marked
  · vault-class backfill: skipped on PostgreSQL (forward-only; new vault imports are marked)
  ✗ vault-class backfill failed: <reason>
```

A failure leaves the estate unchanged (one transaction) and the upgrade exits
non-zero on every route (MOOTX01_CLI_SPEC § 5.3). The internal entry points are Swift
`UpgradeCommand.runVaultClassBackfill(estate:home:)` and Rust
`commands::upgrade::run_vault_class_backfill`; the `--backfill-only` help lists
the step.

## Fact source re-grade repair

`mootx01 upgrade` (full, transient, and `--backfill-only`) runs a fact source
re-grade repair step in both ports, directly after the KGFact identity backfill
(which files legacy facts that carry no access bits), at every call site (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
Upgrade). It runs four LocusKit transactions in order.

- **Undeclared access values (first).** A drawer, kg_fact or tunnel stored before
  the write gate's legal values existed can hold a sensitivity between the four
  tiers or a trust above ambient (6); every peer refuses such a row on each sync
  and nothing repairs it. The first transaction maps each such sensitivity up to
  the next stricter tier (1-15 to 16, 17-31 to 32, 33-47 to 48, 49-63 to 48) and
  each such trust to ambient (6). A drawer, fact or tunnel that is then secret
  and public, or already was, is written private (I-22; tunnels since 2.33.0). Every other bit is kept, and a repaired drawer's
  `content_fingerprint` is refreshed in the same update (a drawer row that does
  not decode keeps its stored fingerprint and is still repaired, so one bad row
  never blocks the step). One `repairAccessField` audit event per written row
  (actor `mootx01-upgrade`; the reason names the table and the cause, an
  undeclared value or I-22, and no content).
  It reports the count per table, never the content. A written row whose new
  bitmap fails a forbidden combination (an accepted row tightened above
  elevated, say) or carries an undeclared state is written anyway, counted,
  and the count logged and reported
  (`  · forbidden combinations: N repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves`).
  Only a row that fails a forbidden combination has its next gated edit
  refused until its state moves; the step makes no refusal claim for a row
  that carries an undeclared state. When the repair's accepted-outside-floor counts (LOCUSKIT_SPEC 6.2.0, S-41: rows
  accepted with trust outside 3-5, read back from the post-repair bitmap) sum above zero, the step also prints
  (`  · accepted outside the trust floor: <d> drawer(s) and <f> fact(s) are accepted with trust outside 3-5; the repair reports them on every run and does not move them into it`).
  That line is independent of the repaired total and of the forbidden-combinations line, repeats on every run, and is
  report-only: the repair does not move those rows into trust 3-5. It
  runs through `AccessFieldRepair.backfill` / `access_field_repair::backfill`,
  before the re-grades so they read declared values.

- **Stale drawer fingerprints (second; 2.34.0).** Both
  ports hash a drawer's fingerprint from the estate UUID and the lineage in
  Swift's uppercase `uuidString` form; a drawer an earlier Rust build stored
  carries a fingerprint hashed from the lowercase form, and a drawer whose
  lineage is unset may carry one hashed from a random lineage. The second
  transaction recomputes every drawer that decodes and rewrites only a stored
  `content_fingerprint` that is not the one its row hashes to now, with no audit
  event. A Rust-written row is not told apart: a Swift-written row, or one
  already refreshed, writes nothing, and a second run writes nothing. The step
  reports the count, never the content:
  `  ✓ drawer fingerprints: N rewritten to the one the row hashes to`, or
  `  ✓ drawer fingerprints: every stored fingerprint is the one its row hashes to`.
  This replaces the 2.33.0 `unset lineages` line. It runs through
  `DrawerFingerprintRefresh.backfill` / `drawer_fingerprint_refresh::backfill`.
  SQLite only, as the whole step; a Rust PostgreSQL estate is forward-only (Bob
  2026-10-06) and a row's fingerprint takes the uppercase form when the row is
  next written.

- **Why.** A tightening of a source drawer's access contests its accepted facts,
  and every re-grade keeps each fact at the stricter of its source's access and
  its floor: the fields it was filed stricter than its source (per field). An estate written before those rules
  can hold accepted facts, and active, pending and contested facts, laxer than
  their source (1.1.x had no cascade), and nothing else reaches them until the
  source changes again.
- **Accepted facts.** It contests every accepted fact whose source is stricter on
  some access field and gives it the stricter of its own access and the source's
  on each field, so no field widens, with one demotion event and one re-grade
  event each (actor `mootx01-upgrade`), and records the access it held while
  accepted as its floor. It runs through `AcceptedFactRegrade.backfill` /
  `fact_source_regrade::backfill_accepted`.
- **Active, pending and contested facts.** Each with a held source moves to the
  stricter of its own access, its floor and its source's on each field, never to
  anything looser, with one re-grade event (actor `mootx01-upgrade`), and its
  floor is recorded per field: the fields it holds stricter than its source as
  the source stood at the fact's filing. That access is read
  from the source drawer's audit trail, which must replay to the drawer's row:
  the access after the last event at or before the fact's `filedAt` (an event in
  the same millisecond counts as before), or the first event's access when none
  is that early and that event is a capture (no prior bitmaps). When the trail
  does not give the access at filing (empty, an unaudited change, an event that
  does not follow the one before, or a first event after the filing that is not
  a capture), the floor is read against the source today, the fact is counted,
  and its event reason ends with `; floor read against the source today: the
  source's audit trail does not give its access at filing`. A floor that differs from the one read against the source today is
  recorded by the step. It runs through `LaxFactRegrade.backfill` /
  `fact_source_regrade::backfill_lax`.
- **Fields the trail clears are noted.** The step trusts the
  estate's audit log as built. When the floor read at filing leaves unfloored a
  field that the floor read against the source today would have floored, the
  fact is counted and its event reason ends with `; floor fields cleared by the
  source's audit trail at filing: ` and the cleared fields (`sensitivity`,
  `exportability`, `trust`, in that order, joined by `, `). A floor that fell
  back carries no such note. A later repair that floors every field stricter
  than either reading (R-5T B) can still be applied from these notes, without
  re-reading the trail. The notes mark the facts whose floor the reading against
  the source today would have kept; a forged pair under a source that has since
  tightened to at least the fact's access clears a floor neither reading keeps,
  and leaves no note.
- **Floors recorded whole.** Builds that recorded
  every field of a fact's floor reached only dev and lab estates. The same
  transaction re-derives each such floor per field against the source as it
  stood at the fact's filing (the same reading and fallback), writing a fact
  whose floor alone changes with one event (reason
  `filed-access floor recorded from source <id>`), and keeps a demoted fact's
  floor whole (its accepted access; a demoted fact with no floor recorded takes
  its whole access). Every floor the step writes carries operational bit 36
  (per field), so a floor is re-derived once and never on a later upgrade; a
  floor that already carries bit 36 is not re-derived. Where the floor falls
  back to the source today, a fact held above a source relaxed since stays
  held, and a field a source has since tightened to meet is cleared.
- **Stored whole floors with no source (AD-03, AD-04).** An active, pending or
  contested fact whose floor was recorded whole (operational bit 17 set, bit 36
  clear) and whose source ID is empty or names a source drawer the estate does
  not hold has nothing to re-derive the floor against. The step keeps its stored
  whole floor and sets only bit 36: nothing is derived, no access or floor field
  is relaxed or tightened, and the source ID is unchanged. It records one
  `regradeFromSource` event and is counted among the re-graded facts. A later
  run finds bit 36 set and skips it. Pinned through the real entry, twice, by
  Swift `UpgradeAbsentEstateTests.upgradeMarksStoredWholeFloorWithoutSourceOnce`
  and Rust `tests/upgrade_real_entry/floor_regrade.rs`
  `upgrade_real_entry_marks_sourceless_stored_whole_floors_once`. Both twins seed the
  same vectors, a held access and a stored floor that differ (Rust `HELD_ACCESS` and
  `STORED_FLOOR`), so a floor re-derived or copied from the access would show, and both
  assert the stored floor survives exactly (the operational bitmap gains only bit 36),
  the access is unchanged, one re-grade event is recorded and the two controls are not
  written; Rust also asserts the source ID is unchanged.
- **What it leaves.** An accepted fact its source is nowhere stricter than is
  not written. An active, pending or contested fact is written when its access
  moves or its floor is recorded: a fact stricter than its source on some field
  with no floor recorded yet, or a floor recorded whole by an earlier build, gets
  a floor-only write. Retired facts are not re-graded.
- **Idempotence.** A second run writes nothing and counts no fallback and no
  trail-cleared field.
- **Backends.** SQLite only. On a PostgreSQL estate (Rust) the step is skipped,
  forward-only (Bob 2026-10-06); new re-grades apply the floor and contest
  accepted facts there as everywhere.
- **Opening.** Like every data step, it quiesces the resident daemon only when
  the estate is the resident one, and opens the estate only once that is done.

It prints the lines below. The filed-access floors line is printed only when
its count is not zero; it counts the written facts whose floor fell back. The
trail-cleared floors line, beside it, is printed only when some written fact
had a floor field cleared by the trail; it counts the fields and the facts.

```text
  ✓ access fields: every sensitivity and trust value is declared, none secret and public
  ✓ access-field repair: <d> drawer(s), <f> fact(s) and <t> tunnel(s) written to the next stricter declared, fileable access
  · forbidden combinations: <n> repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves
  · accepted outside the trust floor: <d> drawer(s) and <f> fact(s) are accepted with trust outside 3-5; the repair reports them on every run and does not move them into it
  ✓ accepted facts: none laxer than their source
  ✓ accepted-fact re-grade: <n> accepted fact(s) contested, each under the stricter of its own access and its source's
  ✓ active, pending and contested facts: none laxer than their source, no floor to record
  ✓ active-fact re-grade: <n> fact(s) re-graded: each raised to the stricter of its own access and its source's, its filed-access floor recorded, or, where its source is empty or absent, its stored whole floor kept and marked
  ✓ filed-access floors: <n> fact(s) read against their source's access today: its audit trail does not give its access at the fact's filing
  ✓ trail-cleared floors: <f> field(s) on <n> fact(s) cleared by their source's audit trail at the fact's filing: each event reason names them
  · fact source re-grade repair: skipped on PostgreSQL (forward-only; new re-grades apply the floor and contest accepted facts)
  ✗ fact source re-grade repair failed: <reason>
```

A failure leaves the estate unchanged by the failing transaction and the
upgrade exits non-zero on every route (MOOTX01_CLI_SPEC § 5.3); a rerun completes
the repair. The internal entry
points are Swift `UpgradeCommand.runFactSourceRegradeRepair(estate:home:)` and
Rust `commands::upgrade::run_fact_source_regrade_repair`; the `--backfill-only`
help lists the step.

## Derivation quality rank backfill

`mootx01 upgrade` (full, transient, and `--backfill-only`) runs a derivation
quality rank backfill step in both ports. It comes directly after the 1.1.x
line's last step (vector reclaim) and before canonical payload convergence.
The estate format 1.15 → 1.16 capsule adds `derivation_results.quality_rank`
empty; the step gives every result an acceptance pointer names the rank that
pointer records (GENIUSLOCUSKIT_SPEC § Estate format 1.16). The derivation
receiver orders the surviving results of a work key whose accepted result has
gone by this rank. The step writes only that column, which never syncs, and is
idempotent: a backfilled estate writes nothing. Like every data step, it
quiesces the resident daemon only when the estate is the resident one. It
prints one line:

```text
  ✓ derivation quality ranks: <backfilled> backfilled, <current> already current, <missing> without a result (of <examined>)
```

On failure it prints `✗ derivation quality rank backfill failed: <error>`,
ranks already written stay, and the upgrade exits non-zero on every route
(MOOTX01_CLI_SPEC § 5.3). The internal entry points are Swift
`UpgradeCommand.runDerivationQualityRankBackfill(estate:home:)` and Rust
`commands::upgrade::run_derivation_quality_rank_backfill`.

## Install routine and required models

### The installed share: `MootProductIdentity.InstalledShare` / `moot_product_identity::installed_share`

One resolver per port names the installed `share/` location and the configured
models directory. The span and cross encoders and an installed NuExtract fact
extractor package resolve through it, from every surface that runs them (the CLI, `serve`, the
daemon provider bundle); the install routine writes the required models and
the model notices file where it points, and `mootx01 models install` writes
packages into its configured models directory. The KGF finder, judge, lattice and recall-compression packages
are located by their own `config.json` settings, not by this resolver.

```swift
// MootProductIdentity (Swift)
public enum InstalledShare {
    public static func installDirectory(executableURL: URL) -> URL
    public static func shareDirectory(executableURL: URL) -> URL      // <install dir>/../share/mootx01
    public static func modelsDirectory(executableURL: URL) -> URL     // <share>/models
    public static func configuredModelsDirectory(configurationDirectory: URL) -> URL   // <config dir>/models
    public static func configuredModelDirectory(modelID: String, configurationDirectory: URL) -> URL
    public static func modelSearchDirectories(modelID: String, configurationDirectory: URL, executableURL: URL?) -> [URL]
    public static var currentExecutableURL: URL? { get }
}
```

```rust
// moot-product-identity (Rust)
pub mod installed_share {
    pub fn install_dir(executable: &Path) -> PathBuf;
    pub fn share_dir(executable: &Path) -> PathBuf;
    pub fn models_dir(executable: &Path) -> PathBuf;
    pub fn configured_models_dir(configuration_dir: &Path) -> PathBuf;
    pub fn configured_model_dir(model_id: &str, configuration_dir: &Path) -> PathBuf;
    pub fn model_search_dirs(model_id: &str, configuration_dir: &Path, executable: Option<&Path>) -> Vec<PathBuf>;
    pub fn current_executable() -> Option<PathBuf>;
}
```

- **Install directory.** Links on the executable are resolved first (the
  `~/.local/bin/mootx01` launcher answers `~/.mootx01/bin`, as a link or as a
  script that execs the placed binary). An executable at
  `<X>.app/Contents/MacOS/<exe>` belongs to the directory holding `<X>.app`, so
  the daemon provider (`~/.mootx01/bin/Mootx01DaemonProvider.app`) and the CLI
  beside it share one install directory. Any other executable belongs to its own
  directory (`~/.mootx01/bin`, `MOOTX01_INSTALL_DIR`, or a package manager's
  prefix).
- **An earlier Windows install.** Earlier builds of `scripts/install.ps1` and
  `mootx01 upgrade` placed the Windows binary in `%LOCALAPPDATA%\Programs\mootx01`,
  with `share\` and `lib\` beside it in `%LOCALAPPDATA%\Programs`. Every Windows
  install now goes to `MOOTX01_INSTALL_DIR` or `~/.mootx01/bin`. When
  `scripts/install.ps1`, the root `install.ps1`, the Windows setup
  (`distribution/windows/mootx01-setup.iss`) or `mootx01 upgrade` finds such an
  install, it puts the new install directory on the user PATH and takes
  `%LOCALAPPDATA%\Programs\mootx01` off it, in its expanded form and in its
  `%LOCALAPPDATA%` form, so the old `mootx01.exe` does not shadow the new one.
  When `mootx01 upgrade` finds such an install, it reads the user PATH's registry
  kind before its text. When it writes the user PATH, it keeps a `REG_SZ` or
  `REG_EXPAND_SZ` value as that kind and creates a missing one as `REG_EXPAND_SZ`.
  A Path of any other registry kind it neither reads as text nor writes, whether
  or not it holds an old entry (ADR 0115): it prints this line on stderr, `<kind>` being the kind's .NET name
  (`MultiString`, `Binary`, ...) as `install.ps1` names it, and goes on with the
  rest of the upgrade, as it does for every task, client entry or PATH this step
  cannot re-point:

  ```
  mootx01 upgrade: warning: user PATH: HKCU\Environment\Path is a <kind> registry value, not String (REG_SZ) or ExpandString (REG_EXPAND_SZ); it was left unchanged. Make it a String or ExpandString value, then run mootx01 upgrade again.
  ```

  Both `install.ps1` scripts edit the user Path in place: they keep its value type
  (`REG_EXPAND_SZ` or `REG_SZ`) and its `%VAR%` entries as written, create a
  missing Path as `REG_EXPAND_SZ`, delete a Path the edit leaves empty, and
  broadcast the environment change. They match an entry by its expanded text only
  when the Path is `REG_EXPAND_SZ`, since Windows never expands `%VAR%` in a
  `REG_SZ` value, so a literal `%VAR%` entry in a `REG_SZ` Path neither stops the add
  nor is removed as theirs. A Path of any other registry kind stops the script with
  an error naming the kind, and the Path is left untouched. The Windows setup puts
  `{app}`, its install directory, on the user Path whenever the Path lacks it, and
  follows the same rule: it keeps a `REG_SZ` or `REG_EXPAND_SZ` Path as that kind
  and creates a missing one as `REG_EXPAND_SZ`; on any other kind it writes nothing
  to the Path, writes this line to its log and shows it to the user (a silent setup
  only logs it), and finishes the install:

  ```
  mootx01-setup: warning: user PATH: HKCU\Environment\Path is a <kind> registry value, not String (REG_SZ) or ExpandString (REG_EXPAND_SZ); it was left unchanged. Make it a String or ExpandString value, then run mootx01-setup again.
  ```

  `<kind>` is `MultiString`, `DWord` or `Binary`, the kind the setup reads the Path
  as, in that order; a Path it reads as none of them is named `Unknown`.

  Each installer
  leaves the old files where they are and prints (the setup shows) one line naming
  `Programs\mootx01`, `Programs\share` and `Programs\lib` as folders the user may
  remove. Each of them names the library through `mootx01 models ort-library`,
  which re-points every `ort_library` value, in the `recall_compression` block or
  in any of its profiles, that names the old `Programs\lib` (ONNXRUNTIMELIB_SPEC
  § 7). Scheduled tasks and client MCP entries carry the
  binary `mootx01 install` registered. `mootx01 upgrade` re-points each one that
  still runs the old `mootx01.exe`, so the machine ends in the state a fresh
  install leaves (The install routine, below): what a task runs, in its launcher
  script (`<configuration dir>\<task>.vbs`) and in its action (the rest of its
  registration kept), and a client entry's command. A task that still runs a
  program inside `Programs\mootx01` after that (a `moot-mgr.exe` placed there by
  hand: the upgrade places no moot-mgr, MOOTX01_CLI_SPEC) keeps that folder out of
  the upgrade's line, which names the task as still running from it. The scripts and the setup
  leave them to the next `mootx01 install` or `mootx01 upgrade`: the scripts do
  not run `mootx01 install`, and the setup runs it only when its Connect AI
  clients box is checked, never under `/SILENT`. Until then they keep naming the
  old `mootx01.exe`, which stays in place and is what they run (the PowerShell
  installers stop a running one first, below, and its task starts it again at the
  next logon). Apart from that stop, nothing else of the old install is touched.
- **Uninstall.** The root `install.sh --uninstall`, the root `install.ps1 -Uninstall` and the Windows setup's
  uninstall end in one state (ADR 0090). Each first runs `mootx01 uninstall --yes` (the setup after the user confirms
  the uninstall, before anything is removed), which takes out what the product
  wrote into other programs before any file goes: client entries, the scheduled tasks or LaunchAgents, the
  harness-memory hook, and in Swift the Codex native-memory keys a moot-only Codex memory changed, restored from the
  snapshot in `~/.mootx01/codex-memory/config.json` as `disable codex-memory` restores them. That restore runs
  before anything is unwired or removed. An unreadable snapshot, a Codex `config.toml` it cannot read or write, or a
  failed write stops `mootx01 uninstall`: it removes nothing, names the file and exits non-zero, and `--yes` does not
  override that. Moot-only mode with no snapshot, or no Codex `config.toml` at all, warns and goes on, writing no new
  file. `mootx01 uninstall --target codex` restores the same way and records Codex memory disabled; a target of any
  other client leaves Codex memory alone. `mootx01 uninstall` also stops, removing nothing, when a registered
  estate has files inside the tree; that check comes first, before the restore (No estate inside the tree, below).
  The harness-memory step comes after the estate check and the Codex restore and before any client entry, scheduled
  task or LaunchAgent is unwired, in both ports. It takes out the settings change, the hook script and the CLAUDE.md
  block, in that order, as `disable harness-memory` does (§ CLI command surface), and prints
  `  ✓ Removed harness-memory hook and settings.` when the hook script was there. When one of its parts fails,
  `mootx01 uninstall` stops as it does on a failed restore: it unwires nothing, removes nothing more and exits
  non-zero, so every client, task and LaunchAgent is still wired (ADR 0138). The parts done before the failure stay
  done: nothing rolls them back, and the uninstall run again once the cause is fixed finishes the step. The line
  names the file and says what the step changed before it failed (ADR 0143):

  ```
    ✗ harness-memory: <file>: <reason>; nothing was removed.
    ✗ harness-memory: <file>: <reason>; <done>; nothing else was removed.
  ```

  The first when nothing changed before the failure. Otherwise `<done>` names each change made, in order, joined by
  ` and `: `~/.claude/settings.json restored` when the step wrote the settings file, `hook removed` when it removed
  the hook script. A directory at the hook path is not the hook script mootx01 placed: it stays, and the step fails
  there with the reason `a directory, not the hook script mootx01 placed` (ADR 0143).
  Each path removes nothing when
  `mootx01 uninstall` exits non-zero (a missing `mootx01` binary is not that: the path warns and goes on), so a
  failed restore or a registered estate outlives the uninstall. Then each removes the
  whole `~/.mootx01` tree (`%USERPROFILE%\.mootx01` on Windows), in either layout. On macOS and Linux
  `mootx01 uninstall` removes the launchers with the tree, `~/.local/bin/mootx01` and `~/.local/bin/moot-mgr`, each
  a link or a script (Install directory, above). A directory at either path is not a launcher mootx01 placed: it
  stays, the uninstall prints `warning: left <path>: a directory, not a launcher mootx01 placed` on stderr and goes
  on, and its exit is unchanged by it (ADR 0118). Status: Swift removes such a directory and Rust stops on it
  (`EISDIR`). The tree is the product's, and
  nothing user-controlled lives there: everything in it is the product's own (`bin`, `share` and `lib` in the
  default layout, `features.env`, `hooks`, `codex-memory`), and no command creates or registers an estate under it
  (No estate inside the tree, below). In a custom
  `MOOTX01_INSTALL_DIR` each also removes everything it placed there, the files and the folders it made, and nothing
  it did not make: its binaries (on Windows `mootai.exe` and `DirectML.dll` with them, from `install.ps1` and the
  setup alike), and where it placed them, the macOS `*.bundle` folders and the files of `share` and `lib` beside the
  folder. Each folder goes only when that leaves it empty, and never their parent. The Windows paths take the install directory off the user PATH, and the setup keeps the PATH
  value's type (`REG_EXPAND_SZ` or `REG_SZ`) and leaves a Path of any other kind untouched, as `install.ps1 -Uninstall`
  does by the Path rule above. The estates and the moot-mgr store, in the configuration directory
  (`%LOCALAPPDATA%\com.mootx01.ce` on Windows), and the install key backup (`~/.mootx01-key-backup`; on Windows the
  registry key `HKCU\Software\MOOTx01\InstallKeyBackup`) are outside the tree and stay (§ `DataRetention`).
  `install.sh` records what it places in a custom layout in `<install dir>/.mootx01-placed`, and its uninstall
  removes exactly those files, then each recorded folder only when that leaves it empty. Status: Swift
  `mootx01 uninstall` restores the Codex native-memory keys on a full uninstall and on `--target codex`; Rust has no
  restore yet.
- **No estate inside the tree.** The tree is `~/.mootx01` (`%USERPROFILE%\.mootx01` on Windows), which every
  uninstall removes whole (Uninstall, above); `<tree>` below is its absolute path, `<home>/.mootx01`. `<home>` is
  `HOME` (`USERPROFILE` on Windows) when it is set, not empty and absolute and the process is not sandboxed
  (`APP_SANDBOX_CONTAINER_ID` unset; a Windows process counts as not sandboxed); otherwise it is the home the system
  records for the user: on Unix the password database's (`getpwuid(getuid())`), on Windows the profile directory of
  the process token (`GetUserProfileDirectoryW`). A relative `HOME` counts as unset. When neither gives an absolute
  path there is no tree: nothing is refused as inside it, and uninstall has no tree to remove. GeniusLocusKit
  resolves the tree for every caller, `EstateCatalog.installTree()` in Swift and `EstateCatalog::install_tree()` in
  Rust, nil or `None` when no absolute `<home>` resolves; the refusals and the uninstall below use that tree. Both
  ports build to the rule and the texts here, and each refusal exits 1, the code of the other estate refusals
  (MOOTX01_CLI_SPEC § 5.20). The Windows parts of this rule (`USERPROFILE`, the token's profile directory,
  drive-letter and backslash paths) are the Rust port's alone, since the Swift port runs only on Apple platforms.
  Status: built in both ports.
  - **Inside.** A path is inside the tree when its resolved real path is the tree's or lies below it. A path not yet
    on disk resolves through its nearest existing ancestor, with the rest appended as given. A symbolic link on the
    path resolves to its target whether or not the target exists: a dangling link's target is taken as the link holds
    it (from the link's folder when it is relative), the rest of the path is appended, and the whole resolves by this
    same rule. So a link into the tree is inside it whether or not the tree is on disk yet (ADR 0101). A chain of links
    longer than the system's own link limit is not followed further. On macOS and Windows the comparison folds case,
    in both ports; elsewhere it is exact.
  - **No new estate there.** `db create`, `db register` and every command that would create a new estate database (an
    open that provisions a missing estate included, and moot-mgr's admin-plane SQLite provision, MOOT_MGR_SPEC § 16)
    refuse a path inside the tree before any write to that path: no
    directory, manifest, key, backup or database. The catalog file a first run creates is the one write that may come
    before it (MOOTX01_CLI_SPEC § 5.20). `db create` and `db register` print the line on stderr as they print the
    duplicate refusal; any other command prints it as it prints its other estate refusals:

    ```
    refused: <path> is inside <tree>, which uninstall removes; choose a path outside it
    ```

    `<path>` is the estate's directory as the command would create or register it, absolute; for every caller, a
    provisioning open included, the path checked and printed is that directory, never the database file. An estate
    already inside the
    tree still opens: only a new database or a new registration there is refused. The check is GeniusLocusKit's, and
    its typed error's text is this line in both ports; the CLI maps that error to exit 1.
  - **The uninstall stop.** `mootx01 uninstall` reads the catalog first, read-only, before the Codex restore and
    before anything is unwired or removed. When a registered estate has files inside the tree (its database, sidecars
    or `db.key`, as `DataRetention.externalEstateFiles` lists them), it removes nothing, prints exactly this on stderr
    and exits 1, with one line per file indented two spaces, estates in catalog order and each estate's files in the
    order `externalEstateFiles` gives them. `--yes` does not override it.

    ```
    refused: uninstall removes <tree>, and these registered estates have files inside it:
      <name>: <file>
    Move each estate's folder outside <tree> and register it at its new path, or delete it with `mootx01 db delete <name>`; then run uninstall again. Nothing was removed.
    ```

    A catalog it cannot read stops it the same way, with exactly
    `refused: cannot read the estate catalog <catalog>: <error>. Nothing was removed.`, where `<catalog>` is the
    catalog file's path. A missing catalog registers no estate, and the stop writes nothing, the catalog included.
    `mootx01 uninstall --target <client>` runs no stop, since it removes nothing from the tree; every other
    `mootx01 uninstall`, `--purge` included, runs it.
- **Stopping running services on a Windows install.** `scripts/install.ps1` and
  the root `install.ps1` stop the `mootx01` and `mootx01-mgr` scheduled tasks,
  then force-stop every running `mootx01`, `moot-mgr` and `mootai` process
  whatever path it runs from, then wait 400 ms, because Windows refuses to
  overwrite a running `.exe`. This runs after the Authenticode checks of
  `mootx01.exe` and `mootai.exe` and before anything is copied into the install
  directory, so a release whose `mootx01.exe` or `mootai.exe` fails verification
  stops nothing (the root `install.ps1` checks a `moot-mgr.exe` the archive
  carries after the stop, just before placing it). The stop does not check that a
  process has exited and does not refuse when one will not stop, unlike
  `mootx01 upgrade` (`UpgradeAgentsHold`). `moot-mgr` is stopped even where the
  installer does not place it. The tasks stay registered; `mootx01 install`
  registers and starts them again.
- **Installed share** `<install dir>/../share/mootx01`; models
  `<share>/models/<id>/`; the shipped KGF manifest `<share>/models.json`. No path
  inside an app bundle is ever a share candidate. An executable path that does
  not exist has its `.` and `..` folded lexically, the same in both ports.
- **Model resolution order**, both ports:
  1. explicit file settings, where the model has them (the fact extractor's
     `fact_extraction` asset and tokenizer keys);
  2. the configured directory, `<configuration dir>/models/<id>/` (where
     `mootx01 models install` places a package);
  3. the Swift app targets only: the app bundle's resource `<id>/` (the
     Mootx01-App macOS and iOS targets ship the span encoder as a resource; the
     daemon provider bundle carries none);
  4. the installed share, `<share>/models/<id>/`.
  The first directory holding the files the runtime needs (and, for the
  encoders, the pinned `vocab.txt` sha256) wins; none means the model is missing
  and the surface runs without it.

### The install routine (`InstallConvergence` / `install_convergence`)

`mootx01 install` and `mootx01 upgrade` run one install routine, so an upgraded
machine is in the state a fresh install of the same version leaves. Swift
`InstallConvergence.run(_:steps:estateSteps:)`
(`apps/mootx01/Sources/mootx01/Commands/InstallConvergence.swift`), Rust
`commands::install_convergence::run(&Options, &dyn Steps, estate_steps)`. Steps,
in order:

| # | Step | What it does |
|---|---|---|
| 1 | settings defaults | seeds `config.json` with the computed defaults (`seedDefaultsIfAbsent` / `seed_defaults_if_absent`); an existing value is never overwritten, and an existing `config.json` the seeder cannot read or refuses is left untouched |
| 2 | required models | every package of the required-model list placed and verified in the share slot beside the installed binary, then compiled ahead of use (§ Model packages, Compiled ahead of use), and `THIRD_PARTY_MODEL_NOTICES.txt` placed beside the packages, and the shipped `models.json` placed one level up in the share, both from a release payload (below); before the estate steps, so the span encode backfill finds the encoder compiled |
| 3 | plugin packages | every host that already has a plugin directory rematerialized from this binary's embedded bundle, an installed Codex plugin refreshed; never creates an install for a host without one; an explicitly recorded disable survives |
| 4 | permission tiers | existing ARIA tool permissions in `~/.claude/settings.json`: entries in `ask` moved to their current default (`allow` and `deny` entries stay in both ports; see `migrateTiers` above), missing ones added; only when entries already exist |
| 5 | estate hook | the caller's estate migration steps (upgrade); none for install. A failed estate step makes the hook return false: the routine stops before step 6, so the services are not restarted, and the typed estate failure is returned after the routine. The upgrade then exits non-zero |
| 6 | agents restart | the registered services restarted from their existing registration (launchd on macOS, systemd on Linux, Task Scheduler on Windows) |

`Options`: `restartAgents` / `restart_agents` (step 6), `migratePermissions` /
`migrate_permissions` (step 4), `skipPluginHosts` / `skip_plugin_hosts` (hosts
step 3 leaves alone). The steps are a seam (`InstallConvergence.Steps`, the
`Steps` trait): production calls the functions the steps name, a test passes a
recorder. A required-model refusal is reported by its step and does not stop
the routine; the next install or upgrade retries it.

| Caller | Options | Estate hook |
|---|---|---|
| `install` | no restart (service registration, which follows the routine, starts the services with the models in place); permissions unless `--no-permissions`; every host this install wired is skipped, whatever depth was asked (its depth pass applied it, or at server depth no plugin work is wanted) | none |
| `upgrade` (re-executed `--converge-only` pass, its fallback, the up-to-date path) | restart unless `--no-restart` (inside the agent hold, Swift `UpgradeAgentsHold`, Rust `commands::upgrade_agents_hold::UpgradeAgentsHold`: the child pass and the fallback skip the restart and the hold restarts the held agents once after them); permissions on; no host skipped | the estate migration steps, then (Swift) the daemon-bundle convergence, which runs only when every estate step succeeded |
| `upgrade --backfill-only`, or a transient estate | the routine does not run (`UpgradeCommand.runsInstallRoutine` / `upgrade::runs_install_routine`): no required-model fetch, no plugin convergence, no restart | the estate-only sequence runs on its own |

An install that selects no client places nothing beyond the settings defaults:
it returns before the binary placement and the routine.

An upgrade restarts the services from their existing registration and does not
register a missing one or rewrite one: the registration carries the operator's
recorded posture (vault, subject rider), which only `install` sets. The one
change an upgrade makes to a registration is the Windows move's: a scheduled
task that runs the old `%LOCALAPPDATA%\Programs\mootx01\mootx01.exe` gets the new
path in its action, and its posture stays (The installed share, An earlier
Windows install).

`mootx01 upgrade` re-executes the binary it placed with `--converge-only` and
passes the directory it extracted the release archive into (or the `--from`
binary's directory) in the environment variable `MOOTX01_UPGRADE_PAYLOAD_DIR`
(`RequiredModels.payloadDirectoryEnvironmentKey` /
`required_models::PAYLOAD_DIR_ENV`), so step 2 copies the archive's packages
rather than fetching them again. A binary that predates the variable ignores
it. The extracted archive is removed only after the convergence.

The re-executed pass decides the next step by its outcome. A pass that converged
succeeds. A pass that could not be launched (the binary is missing, cannot run, or
fails to spawn) lets the current image run the convergence itself, which is the only
fallback; both ports first print one note, with `<cause>` the launch error:
`Note: converging with the previous binary — the installed one could not run (<cause>).`
A pass that ran and exited non-zero, or ended by a signal, fails the upgrade
with a `child-convergence` failure, and the current image does not retry it. Only the
exit status crosses the process boundary; the child's own typed cause does not.

**Estate step failures (S-134).** On every upgrade route, a failed estate conversion
step stops the sequence (no later step runs) and fails the upgrade with one typed
failure naming the step; the process exits 1, an existing code. On the routine's
routes the hook returns false, so the agents restart (step 6), Swift's daemon-bundle
convergence and the encryption offer do not run; the resident quiesce still restores
a daemon it stopped. Nothing is rolled back: completed steps keep their writes and a
placed binary stays placed. Services that were running keep running the current image
until their next restart; the upgrade does not stop them beyond the resident quiesce.
Each step's own stdout lines are printed ahead of the failure; the final diagnostic
(Rust's stderr line, Swift's `Error:` line) and the rendering of causes are
MOOTX01_CLI_SPEC § 5.3. A refused key provision during the manifest refresh is not a
step failure: it prints
`  ✗ estate manifest not refreshed: no install key for <dir>: <error>`, writes no
manifest and leaves the exit status unchanged (S-193 item 3, S-138). A failed
manifest write (`  ✗ estate manifest not refreshed: <error>`) is a step failure.

### Required models: `distribution/required-models.tsv`

The one list of the model packages every install carries, nine rows. On both platforms (`apple`, the Swift port;
`linux`, the Rust port, Windows included): the Arctic span encoder `arctic-embed-s-w60` (its new pair, release
`models-arctic-embed-s-w60-v2`), `gliclass-instruct-edge-v1`, the LLMLingua-2 mBERT recall compressor
`llmlingua2-mbert-v1` (COL-small, release `models-llmlingua2-mbert-v1`; the linux tarball also packs
`cl100k_base.tiktoken`) and the pair scorer `ms-marco-minilm-l6-cross-v1`; on `linux` also the MiniLM span encoder
`minilm-l6-v2-w60` (CorpusKit's ONNX all-MiniLM-L6-v2 provider, ADR 0085). Tags, assets and sha256 pins are the
file's. A row needs no receipt (ADR 0161).
For COL-small the install writes the `recall_compression` keys, each only when no profile sets it (`enabled` only
when the top-level key is absent, since both readers gate on that key alone; a top-level value, even `false`, is
kept, and a profile's is ignored): Swift
`coreai_asset`, `tokenizer_json`, `budget_tokenizer` (the packed `cl100k_base.tiktoken`), `enabled` = JSON `true`,
`model` = `mbert`, `precision` = `fp16`, `version` = the row's release tag; Rust `onnx_model`, `tokenizer`,
`budget_tokenizer`, `enabled` = JSON `true`, `model` = `mbert`, `version`. `enabled` only makes the backend
available: learned compression stays opt-in per request (ARIA_MCP_INTERFACE § recall), so default recall is
unchanged. A failed `recall_compression` write prints its `✗` line and does not fail the required-model step, the
same as the model notices. Readers: the Rust port (`include_str!` in
`commands/required_models.rs`), the Swift port (the generated
`MootInstallerCore.RequiredModelsList.tsv`, byte-equal to the file, checked by
`make check-required-models`), `install.sh` and `install.ps1` (the file beside
the script), `tools/encoder-models/fetch-release.sh --required <platform>
<models-dir>`, which also places `distribution/THIRD_PARTY_MODEL_NOTICES.txt` at
`<models-dir>/THIRD_PARTY_MODEL_NOTICES.txt` (the release build in `.github/workflows/release.yml` and
`install-local.sh`), and the Windows release job. Its pins equal
`tools/encoder-models/<prefix>-models-<platform>.json`; the check fails when they
drift.

`mootx01 install` and `mootx01 upgrade` place `THIRD_PARTY_MODEL_NOTICES.txt`
beside the packages and `models.json` in the share, from a release payload, in
step 2. A fetch-only install prints the `!` line for the notices (Model notices,
below).

The NuExtract fact extractor (`nuextract-tiny-v1.5`) is not in the list and is not
fetched. With none configured or installed, fact extraction is off and the builder
logs the absence.

One package per line, six tab-separated columns; `#` lines and blank lines are
skipped:

| Column | Value |
|---|---|
| `model_id` | the package directory name under `share/mootx01/models/` |
| `platform` | `apple` (the Swift port, Core AI assets) or `linux` (the Rust port on every platform; Windows uses the linux assets) |
| `release_tag` | the model release, e.g. `models-arctic-embed-s-w60` |
| `asset` | the release asset, fetched from `https://github.com/<repo>/releases/download/<release_tag>/<asset>`, or by `fetch-release.sh` with `GH_TOKEN` set and no `gh` token through the GitHub REST API (below) (`<repo>`: `MOOTX01_REPO` when set and non-empty, else the build edition's model repository: `codedaptive/mootx01-ee` for an Enterprise build, `codedaptive/mootx01-ce` for a Community build; Swift `RequiredModels.repository(environment:edition:)`, Rust `required_models::repository`. The edition comes from the edition boundary: Swift `#if canImport(MootFoundationModelsKit)`, the Enterprise-only module the Enterprise manifest links into the `mootx01` target; Rust `build.rs`, which finds the same Enterprise-only package in the tree it builds in. Only the required-model fetch reads it; `mootx01 upgrade`'s binary release feed stays `codedaptive/mootx01-ce` unless `MOOTX01_REPO` is set. The sha256 pins decide acceptance from either repository) |
| `tarball_sha256` | the asset's sha256, 64 lowercase hex |
| `files` | comma-separated pins: `path=<sha256>` for a regular file, `path=dir:<sha256>` for a directory, digested as mootx01-directory-sha256-v1 (`manifest_tools.py directory_sha256`; Swift `RequiredModels.directoryDigest`, Rust `required_models::directory_digest`) |

**One package** (Swift `RequiredModels.ensure`, Rust `RequiredModels::ensure`),
into `InstalledShare.modelsDirectory` of the installed binary
(`<install dir>/../share/mootx01/models/<id>/`), the installed share the encoder
resolver and the fact extractor read:

1. the installed copy verifies against every pin (a pinned file is a regular
   file, not a link, of its sha256; a pinned directory a directory of its
   digest, with no symlink in it; files the list does not pin are allowed):
   left as it is, nothing fetched (`✓ <id>: already installed and verified`);
2. else a release payload's copy verifies (the extracted archive's
   `share/mootx01/models/<id>/`, or the installed layout beside the source
   binary, symlinks resolved first): copied into a staging sibling, verified again, renamed into place
   (`✓ <id>: installed from the release payload`);
3. else the release asset is fetched through the capped model fetch
   (`ModelPackageInstaller.systemFetch` / `models::system_fetch`, at most
   `RequiredModels.maximumArchiveBytes` / `MAXIMUM_ARCHIVE_BYTES`, 2 GiB), its
   sha256 checked against the list (a mismatch is refused: `✗ <id>: refused,
   the release asset's sha256 <x> differs from the list's <y>`), its members
   checked by name and type, extracted into a staging sibling (under a directory
   named by the id, or flat), every pin verified, renamed into place
   (`✓ <id>: installed from <asset>`).

**A missing release**. The fetch is anonymous first. A 401 or 404 there (the
release tag, or its asset under the tag, is not there, or the repository is
private: GitHub answers a private repository without credentials the same way)
is retried once with credentials: the token `gh auth token --hostname
github.com` prints, else `GH_TOKEN`, either trimmed and non-empty, through the
GitHub REST API (the release by its tag, the asset's id by its exact name, then
the asset's redirect). Each outcome below prints byte-equal in both ports and
fails the step (`succeeded` is false):
- No credentials: Swift
  `RequiredModels.Outcome.releaseUnauthorized(id:tag:asset:repository:)`, Rust
  `required_models::Outcome::ReleaseUnauthorized { id, tag, asset, repository }`,
  `✗ <id>: refused, release tag <tag> (asset <asset>) unauthorized or missing in
  <repo> (private repo? log in with gh or set GH_TOKEN); no other repository is
  tried`.
- The API answers 404 for the tag or the asset, or the release has no asset of
  that name: `releaseMissing(id:tag:asset:repository:)` /
  `ReleaseMissing { id, tag, asset, repository }`, `✗ <id>: refused, release tag
  <tag> (asset <asset>) not found in <repo>; no other repository is tried
  (MOOTX01_REPO names another)`.
- The API answers 401 for the tag:
  `releaseCredentialsRefused(id:tag:asset:repository:)` /
  `ReleaseCredentialsRefused { id, tag, asset, repository }`, `✗ <id>: refused,
  release tag <tag> (asset <asset>) unauthorized or missing in <repo>
  (credentials were refused); no other repository is tried`. The one repository `<repo>`
names is the only one asked: an Enterprise build whose repository lacks a
`models-*` tag fails, and never falls back to the Community repository.
`MOOTX01_REPO` names another repository explicitly. Any other failed fetch stays
`✗ <id>: refused, <reason>`.

An earlier copy is moved aside before the rename and put back if the rename
fails; every temporary is removed, a removal that fails is reported. A refused
package leaves the installed copy as it was.

**Model notices.** After the package lines, step 2 places
`<models>/THIRD_PARTY_MODEL_NOTICES.txt` (Swift
`ModelNotices.place(modelsDirectory:payloadDirectories:)` returning
`PayloadFileOutcome<ModelNotices>`, Rust `model_notices::place` returning
`payload_file_outcome::PayloadFileOutcome`). The source is the first payload directory, in the
payload list's order (the extracted archive's layout, then the installed layout
beside the source binary, symlinks resolved first), skipping the models directory itself, that holds the
file as a regular file (a link or a directory is skipped). A target with the same bytes is
left as it is; otherwise the source is copied to a `.staging-notices-` sibling and
renamed over the target, and on an error the temporary is removed and the earlier
target stays. With no source, an installed file is left as it is and nothing is
created. Each outcome prints one line, byte-equal in both ports (bar the
`<reason>` exception below):

```text
  ✓ THIRD_PARTY_MODEL_NOTICES.txt: placed from the release payload
  ✓ THIRD_PARTY_MODEL_NOTICES.txt: already in place
  ! THIRD_PARTY_MODEL_NOTICES.txt: not placed, no release payload carries it (the model release assets do not)
  ✗ THIRD_PARTY_MODEL_NOTICES.txt: not placed, <reason>
```

`<reason>` is `<path> could not be copied: <OS error text>` or `<path> could not
be replaced: <OS error text>` (Swift gives Foundation's description instead
when a copy error carries no POSIX code).

The outcome never changes the step's success. The per-model release assets carry
no notices. The macOS `.pkg` carries the file in its payload at
`bin/share/mootx01/models/`, beside the binary, so `mootx01 install` after a
`.pkg` install places it from there. An install whose payload holds no copy of
the file prints the `!` line, and the next install or upgrade from a payload
that carries the file places it.

**Shipped manifest.** Step 2 then places `models.json` by the same rules, one
level up: the source is `share/mootx01/models.json` in the first payload share,
the installed share skipped, staged through a `.staging-models-json-` sibling
and renamed over the target; a target with the same bytes stays; with no payload
copy an installed copy stays. Swift
`ShippedModelsManifest.place(modelsDirectory:payloadDirectories:)`, Rust
`shipped_models_manifest::place`, both returning the payload file outcome above.
Each outcome prints one line, byte-equal in both ports:

```text
  ✓ models.json: placed from the release payload
  ✓ models.json: already in place
  ! models.json: not placed, no release payload carries it
  ✗ models.json: not placed, <reason>
```

`install.sh` and `install.ps1` copy the archive's whole `share/` tree, then
check every package of their platform's rows (a pinned file's sha256, a pinned
directory's presence; the archive itself is authenticated) and fetch one the
archive lacks or whose copy does not verify, checking the asset's sha256 before
extracting it. `install.sh --list-models [apple|linux]` and
`install.ps1 -ListModels` print the fetch list and exit, with no network.
`install.sh` reads the list beside it (it runs from a checked-out release, as
it reads `distribution/minisign.pub`) and refuses a missing list, a malformed
row, an unsafe id or pin path (`..`, a leading `/`, `\`, `:`), or no row for the platform. The two PowerShell
installers (`install.ps1` and the checkout-less PowerShell installer) also run alone, downloaded
without the checkout, so they carry the list's rows and the verify/fetch
functions inline in a generated block (`required_models.py ps1`, between the
`# BEGIN GENERATED: required models` / `# END GENERATED: required models`
markers), which `make check-required-models` holds equal to the list; they
verify every package the same way, and remove a copy that does not verify before fetching its replacement. Outside the block, the block's names (its four functions and `$RequiredModelsTsv`, matched in any case) may appear only in the two calls the installers make, `Install-RequiredModels -ModelsRoot ...` and `foreach (... in Get-RequiredModels)`; the gate refuses any other non-comment mention (a definition, an alias, a drive path, a scope prefix, a variable write), including one that follows an allowed call on the same line. It reads source lines, so a name a script assembles at run time is beyond it. The curl-pipe shell installer (no
checkout, minisign-authenticated archive) copies the archive's `share/` tree and
leaves the verification to `mootx01 install` / `mootx01 upgrade`.

Every script that fetches a required model asks one repository once, and a
missing release fails naming it. `install.sh` (the
status from `curl -w '%{http_code}'`) prints `mootx01: <id>: release tag <tag>
(asset <asset>) not found in <repo>; no other repository is tried (MOOTX01_REPO
names another)` on a 404 and exits 1. The generated `Install-RequiredModels`
(the status on the Invoke-WebRequest exception's response) prints `mootx01:
<id>: release tag <tag> (asset <asset>) unauthorized or missing in <repo>
(private repo? log in with gh or set GH_TOKEN); no other repository is tried`
on a 401 or a 404 and exits 1. Neither retries with credentials. Any other
failure keeps its own message. The release workflow's Windows model step downloads
through `gh`. `tools/encoder-models/fetch-release.sh` downloads through `gh` when
`gh auth token --hostname github.com` exits 0 and prints a token, and otherwise
with curl, or wget when curl is absent:
- With `GH_TOKEN` set, it goes through the GitHub REST API. It reads the release
  JSON from `releases/tags/<tag>`, finds the asset's id by its exact name
  (`manifest_tools.py release-asset-id`), and requests `releases/assets/<id>`
  without following the redirect. It then fetches the signed storage URL from
  that redirect with no token. The token is read from 0600 files in the script's
  temporary folder, never from the argument list.
- Without `GH_TOKEN`, it fetches the asset's browser download URL.

On the browser download URL path the script reads the status, and a 401 or a
404 fails with `release tag <tag> (asset <asset>) unauthorized or missing in
<repo> (private repo? log in with gh or set GH_TOKEN); no other repository is
tried`. The workflow step and the other paths read no status, so any other
failed download names the tag, the asset and the repository ("not found in
<repo>, or its download failed"). `make check-required-models` drives
the `install.sh`, `fetch-release.sh` and `Install-RequiredModels` paths with the
fetch stubbed, no network.

## Model packages: `mootx01 models install`

```text
mootx01 models install <id> [--manifest <path|url>] [--db <name>|<dir>/<name>]
mootx01 models install --defaults [--manifest <path|url>] [--db <name>|<dir>/<name>]
```

Installs the fact-extraction model packages a models manifest names into the
settings directory of the estate `--db` selects (the configuration directory for a
registered estate, the estate's own directory for a transient one): each package at
`<settingsDir>/models/<id>/`, then the `fact_extraction` key that selects it. The
manifest is `--manifest` (a path, or a `file` or `https` URL) or, by default, the one
shipped in the installed share, `<install dir>/../share/mootx01/models.json`
(`InstalledShare.shareDirectory`). Whatever lays down the release payload's share places that file with it,
replacing an earlier copy: `install.sh`, `install.ps1`, and `mootx01 install` and `mootx01 upgrade`, so an
upgraded install gets the new release's defaults. Each port's shipped `models.json` marks one default finder
(`kgf-finders-v2`), one judge (`judge-jl-v3`), one resident base (E-v49) and the seven adapters (E-v59, E-v61,
E-v62, E-v65, E-v66, E-v71, E-v72) for its runtimes, each a release asset from aimodel's archives. It marks no
`extractor` default: the product's extractor runs on the base and adapters (FACTEXTRACTIONKIT_SPEC § Base and
adapters; ADR 0326),
and the upgrade step installs them, so the models are ready. Installing them does not turn fact extraction on: it
stays off until the estate opts in with `mootx01 preference set fact-extraction on` (GENIUSLOCUSKIT_SPEC
§ FACT_EXTRACTION_DUTY, *The gate (off by default)*; ADR 0224), and install and upgrade write nothing that opts
in. Swift installs the
`coreai` packages; Rust takes `onnx` and `candle` packages, and installs one only when
the runtime's package validation (`validate_installed_package`) accepts it: a package it
refuses is not installed, and its line gives the refusal. That validation accepts
finder, judge and extractor packages built for ONNX Runtime, and LoRA base and adapter packages: a base's
`base-manifest.json` must read, and an adapter's `runtime-lora-v1` `adapter-manifest.json` must read with each
`tensors` entry matching the `adapter.safetensors` header and byte length (MODELRUNTIMEKIT_SPEC § Package identity
and loading, Base and adapter packages). The check of an adapter against a base stays at load. A package for a runtime the port
does not take is skipped under `--defaults` with a reason, and refused when named. A running daemon keeps the
package it loaded; restart it after replacing a package (a full `mootx01 upgrade`
restarts it; `--backfill-only` and a transient-estate upgrade do not).

**`models.json`.** `schema_version` 1 and `packages`, each entry:

| Key | Value |
|---|---|
| `id` | the package id: 1...128 of `a-z 0-9 . _ -`, starting with a letter or digit |
| `kind` | `finder`, `extractor`, `judge`, `base` or `adapter`; a `base` or `adapter` takes runtime `coreai` or `onnx` only (MODELRUNTIMEKIT_SPEC § Package identity and loading, Base and adapter packages) |
| `shape` | `fact` or `factoid`, on a finder only, optional (one `kgf-finders-v2` package holds both finders) |
| `runtime` | `coreai` (Swift), `onnx` or `candle` (Rust) |
| `url` | the release tarball: an `https` URL, or a `file` URL with no host or `localhost`, no query or fragment, and complete `%XX` escapes; the scheme in lower case |
| `sha256` | the tarball's sha256, 64 lowercase hex |
| `weights_id` | `<name>@<sha256>` (ModelRuntimeKit `ModelWeightsID`); for a `kgf-finders-v2` finder the sha256 is that of its `selector_manifest.json` |
| `files` | every file of the package: `{"path", "sha256", "bytes"}`, package-relative paths |
| `default` | a boolean, absent false: `--defaults` and the upgrade step install it |

A `base` entry's weights ID digest is its `checkpoint_sha256`, and an `adapter` entry's is the sha256 of
`adapter.safetensors`; install refuses an entry whose weights ID digest disagrees. Neither kind writes a
`fact_extraction` key. Either may be marked a default: a port takes at most one default base, and default adapters
have no limit (MODELRUNTIMEKIT_SPEC § Package identity and loading; ADR 0326).

Integers are JSON integer literals (`1.0`, `-1`, a value past 64 bits are refused);
unknown keys are ignored; a repeated key keeps its first value; kind `adapter` has no default limit, and every other
kind takes at most one default
per kind for each port, counted over the runtimes that port takes (Swift `coreai`;
Rust `onnx` and `candle` together), so a `coreai` default and an `onnx` default of one
kind can both stand. A port refuses a manifest that marks more than one default of one
kind among its own runtimes, whatever its other entries, as `models manifest names
more than one default <kind> for this port, which takes <runtimes>` (`<runtimes>` as
in the lines below), and installs nothing from it: `models install` prints
`mootx01 models install: <reason>` and exits 1, and the upgrade step prints
`✗ model packages: the models manifest is refused: <reason>` and reports failure.
The manifest is not signed: its sha256 values are the authority for the tarballs, and
the shipped manifest lives inside the installed tree.

**One install.** Fetch beside the models directory, at most the package's archive cap
(its pinned bytes, plus 1 KiB per file, a thirty-second for gzip and 1 MiB; Swift
`ModelsManifest.Entry.maximumArchiveBytes`, Rust `maximum_archive_bytes`): over https
the transfer stops past the cap and a redirect to a URL that is not https is refused
before it is followed (Swift `CappedDownload`, Rust `curl -q --proto =https --proto-redir
=https --max-filesize`, curl started without the user's `~/.curlrc`), and a transfer
gives up when silent for 60 s (Swift `CappedDownload.fetchIdleTimeoutSeconds`, URLSession's
idle bound; Rust `CURL_TIMEOUTS`, `--connect-timeout 30 --speed-limit 1 --speed-time 60`).
Only an HTTP 200 answer is kept, in both ports: any other final status, a 2xx such as 204 or
206 included, is refused as `the server answered <status>` and its partial file removed (Swift
`CappedDownload`'s delegate; Rust reads the final status from curl's `--write-out` on stderr,
`HTTP_STATUS_WRITE_OUT`, because `-f` alone keeps every status below 400). The refusal
carries the status it states (Swift `ModelInstallError.httpStatus`, Rust
`models::FetchError { reason, http_status }`, the error of `models::Fetch`; curl's `000`
and a 200 carry none), so the required-model step reads a 404 as a missing release. A `file` URL is
opened once without following a link (`O_NOFOLLOW`, and `O_NONBLOCK` so a FIFO never holds
the open; on Windows `FILE_FLAG_OPEN_REPARSE_POINT`), refused unless that open is a regular
file within the cap, and copied from that open (Swift `ModelPackageInstaller.copyFileCapped`,
Rust `copy_file_capped`). `O_NOFOLLOW` covers the path's last component only: a symbolic link
among its parent folders is followed. That is the boundary, not a gap: the folders above the
tarball are the operator's, named by the operator's own models manifest, and the check guards
the file the manifest pins, not the operator's directory layout. The Rust binary release path (the latest-version
check and the release downloads, `core::release`) starts every curl the same way, through
`release_curl()`: `-q`, `--proto =https --proto-redir =https` and `CURL_TIMEOUTS`. It
carries no byte cap. In every model fetch the cap is
counted on the bytes moved; a stated or checked size is only an early refusal. Check the tarball's
sha256 (`ReleaseDownloader.sha256Hex(fileURL:)`, `core::release::sha256_hex`, both
streamed); refuse a member with an unsafe name (`validateTarballMembers`,
`validate_tarball_members`) or one that is not a regular file or a directory
(`ReleaseDownloader.validateRegularMembers(tarballURL:)`,
`commands::models::validate_member_types`, from `tar -tvf`); extract into a
temporary sibling and give its directories mode 0755 and its files 0644 (an archive's
own modes, a read-only directory say, never block its removal); require its files to be exactly the manifest's, each of its pinned
size (checked before it is read) and sha256; write the install record there; validate
the package with the activation's own code (`ProcessModelRuntime.validateInstalledPackage`,
`process_model_runtime::validate_installed_package`); a package that carries an export receipt is checked
against it (an extractor's receipt `weights_id`, when it carries one, must equal the manifest's; a receipt without
one installs: ADR 0199), but a missing or unparsable receipt
never refuses a package of any kind: it installs, and its load is charged as FactExtractionKit § Measured-peak
receipts of finder members and judges says (ADR 0161); only a tampered receipt is refused: a symlink, a file over
64 KiB, or any other non-regular file at the receipt path, and a present but unparsable receipt joins the package
identity as an asset; rename into place (an earlier
package is moved aside); write the keys whose value differs, all in one `writeValues` /
`write_values` merge, so an extractor's two keys are both written or neither is. If the
rename or the keys fail, the new package is withdrawn and the earlier one restored. A package already
placed is left as it is (nothing fetched, its keys written as above) only when its record
matches the manifest entry in tarball sha256, `weights_id` and files, and it still
verifies against that record. Any other placed package, a changed `weights_id` over the
same tarball included, goes through every step above as a new install would, for every
kind: the short-cut never gives an outcome the full install would not (ADR 0319). A refused package leaves nothing behind and writes no key; every temporary is
removed whatever the result, and a removal that fails is reported (as a warning beside
a success, in the reason beside a refusal); an earlier package that could not be put
back is kept, and the reason names where. The refusal reasons named here, and the
manifest's, are the same in both ports; a fetch failure (curl's or URLSession's) and a
file system error carry each platform's own text. Over https the cap is counted as the
bytes arrive (Rust reads curl's output itself, so curl before 8.4, which ignores
`--max-filesize` for a body of unstated length, still stops at the cap), and a
symlinked `file` tarball is refused as not a regular file.
A symlinked `--manifest` file is refused, and an https manifest is fetched under its
4 MiB bound.

| Kind | Keys (`fact_extraction.*`) |
|---|---|
| `finder` | `selector_package` = the package directory |
| `judge` | `judge_package` = the package directory (validated against the finder package installed in the same run, else the configured `selector_package`; with neither a directory the install refuses as `a judge package needs the finder package installed first`, whether or not the judge is already placed, and writes no key). Install never writes `judge`: the stage runs when `fact_extraction.judge` is `on`, or, with the key absent, when the package's manifest declares `default_switch: "on"` (FactExtractionKit, Stage switches) |
| `extractor` (Swift) | `coreai_asset` = its one `.aimodel` directory, at the package root or, when the root holds none and exactly one folder, inside that top folder (the install record stays at the package root), `coreai_tokenizer` = its `tokenizer.json`. Install writes no `coreai_precision`: at activation the precision is the `fact_extraction.coreai_precision` setting, else the last `q8` or `q4` segment of the `.aimodel` name (FactExtractionKit, The ONNX Tiny (Rust), Receipt and charge; ADR 0199) |
| `extractor` (Rust) | `onnx_asset` = the package directory (its `prefill_b.onnx` and `decode_b.onnx` with their `.data` files; a shipped package carries no `export-receipt.json`: FactExtractionKit, The ONNX Tiny (Rust)), `tokenizer` = its `tokenizer.json`. This directory replaces candle's `model.gguf`: the Rust port installs no candle extractor and neither writes nor reads a `gguf` key (ADR 0078) |

**No receipt gate (ADR 0161).** No install refuses a package of any kind for a missing or unparsable receipt,
and there is no `fact_extraction.receipt_bypass` row: install reads no estate preference. A finder member, judge
or extractor without a usable receipt installs and is charged at load (FactExtractionKit § Measured-peak receipts
of finder members and judges). A tampered receipt is still refused: a symlink, a file over 64 KiB, or any other
non-regular file at the receipt path.

**Compiled Core AI cache (Swift).** After a finder or judge package is installed, or
found already installed from the same tarball (so every `mootx01 upgrade` does it), the
installer removes the Core AI cache entries of each of its assets:
`<user Caches>/coreai-cache/<every OS version>/<mootai | mootx01 | mootx01-daemon | folder>/<hex of
the asset's .aimodel/main.hash>` (`CoreAICompiledCache.clear(package:)`), every unit's entry
under it (ADR 0077). `<folder>` is the installing process's own cache folder,
`CoreAICompiledCache.cacheFolderName()`: its bundle identifier when it has one, else its
process name (MODELRUNTIMEKIT_SPEC § When an entry goes missing; ADR 0150). For an asset whose directory is in place for the installing process
itself, with any unit's entry, it first drops aned's copy of the program through
`AIModelCache.deleteEntries` (ADR 0063); the removal by name then drops the product's
entries, which `deleteEntries` alone leaves in place (ADR 0235). Nothing else under the
cache is touched: not an extractor's entries, not another program's entries for the
same asset. A cached Neural Engine program the engine refuses aborts every load of its
asset until it is removed (FACTEXTRACTIONKIT_SPEC § Classifier worker), so the clear
fails closed: only a cache root that does not exist holds nothing; a cache or package
directory that cannot be read, or an entry that cannot be removed, refuses the
package (`the package is in place, but a compiled Core AI cache entry of its assets
could not be removed: <error>`). A version or process directory that is a symbolic
link is skipped, so nothing outside the cache root is reached. The Rust
port takes onnx packages only (ADR 0030, ADR 0078) and has no such cache.

**Compiled ahead of use (both ports, ADR 0058).** Models compile at install, not on
first use. Every model package a step installs or finds already installed is compiled
once it is in place and, in Swift, after the clear above. That covers a required model in
step 2 of the install routine (§ The install routine), each package `models install` installs,
and each package of the upgrade's model step. The installer has `mootai` compile it on each
unit of its ladder the machine has, into the cache its load at use reads
(MODELRUNTIMEKIT_SPEC § The model worker program, Models compile at install, not on first
use). The required span encoders and pair scorer are among them: the product runs them in
`mootai`, so their compile in `mootai` is the entry their load at use reads
(MODELRUNTIMEKIT_SPEC § The mootai child, The product's encoders; ADR 0157). Both ports'
step 2 compiles the required span encoder and pair scorer it places or finds in place, through
`mootai compile` beside the installed binary, with the barred-GPU rerun below. The pair scorer
is listed for linux only, so Swift's install compiles the span encoder alone. Status: the
list's other span encoder (`minilm-l6-v2-w60`, linux only) has no host loader in the Rust
`mootai` yet, so it is not compiled at install. A unit that loads from its compiled entry is not compiled again. One whose load meets
the purge signature is cleared and compiled (CORPUSKIT_SPEC § The Neural Engine rule). On Windows, before the first compile,
the installer asks the Windows ML catalog to make each NPU provider ready
(ONNXRUNTIMELIB_SPEC § 7). A compile fails only when the engine returns an error or
the `mootai` running it exits, never on time (ADR 0056). A failed unit is reported in the
package's line and does not refuse the package: the package stays in place, the exit
status is unchanged, and the model's ladder walks as always at use. A compile has no time
limit, so an install or upgrade lasts as long as its compiles (a J-v23 NPU compile has
been measured at 9,415 s). A held Core AI compile reports nothing (MODELRUNTIMEKIT_SPEC
§ The model worker program, What a Core AI compile reports), so the install waits on it.
Before each compile the step prints the model and the unit it is compiling. Stopping the
install ends that compile's `mootai`, and the next install or upgrade compiles the unit
again; until then, at use, `mootai` compiles it ahead while the model runs lower or waits.

**A GPU unit barred by an engine refusal (ADR 0079).** A process makes no GPU load after
an engine refusal, so a package's compile can report a GPU unit `barred by an engine
refusal` (MODELRUNTIMEKIT_SPEC § The model worker program, `mootai compile`). When any
line of a package's compile says so, the installer runs that package's compile once more
in a fresh `mootai`, on the GPU alone (the same command with `--unit gpu` as its only unit,
so a judge keeps its `--selector`). That run's GPU lines replace the barred ones in the
package's line. A barred model that run gives no line for keeps its barred line, so the
package's line always says what happened to each model's GPU unit and why. The fresh run
compiles no engine unit, so nothing in it can bar the GPU,
and there is no second rerun. If that `mootai` exits, only its GPU units are failed. The
CPU is never barred. Both ports.

The same rule clears one package's entries when the process's
`mootai` child dies on the package (`ProcessModelRuntime.clearCompiledCache(after:)`, the
child's `onChildDeath`), and (2.15.0) one asset's entry when its
compile met a Neural Engine refusal (CORPUSKIT_SPEC § The Neural Engine rule; 2.39.0: the engine rung of a
compute-ladder load, after which the next unit loads afresh, FACTEXTRACTIONKIT_SPEC § The compute ladder). The rule's surface
lives in ModelRuntimeKitProviders, the descriptor form `entryNames(descriptor:)` included (every caller uses it).
Every hosted Core AI package, both LLMLingua exports (fp16 and w8a16) and the NuExtract Tiny, when one is installed
or configured, load in the process's one `mootai serve` child, so the product keeps no load sentinel (ADR 0155;
MODELRUNTIMEKIT_SPEC § The mootai child, No LLMLingua load in a product process). Status: the product still loads the
w8a16 LLMLingua export in its own process, and a sentinel a crashed load of it left is a second place the rule clears.
The sentinel lives in `MootFactExtractorActivation` (macOS). That load runs between
`begin` and `end` of the internal `CoreAILoadGuard` (`ProcessModelRuntime.loadGuard`, over
`CoreAILoadSentinel.standard`), whose first `begin` in a process runs `recoverCrashedLoads`
before it writes its own sentinel, so a sentinel of this process is never read as an earlier
process's crashed load. `CoreAILoadSentinel` and its block below go with that load:

```swift
// CoreAICompiledCache (entryNames, isEntryName, isProcessName, currentOSVersion, cacheFolderName, entry, clear, purge):
// ModelRuntimeKitProviders' own, listed in MODELRUNTIMEKIT_INTERFACE § 8 (Providers)
public struct CoreAILoadSentinel: Sendable {   // the in-process load sentinel, <user Caches>/mootx01-coreai-loads
    public static let directoryName: String
    public static var standard: CoreAILoadSentinel
    public init(directory: URL, cacheRoot: URL)
    public func begin(_ descriptor: ModelPackageDescriptor) -> URL?
    public func end(_ sentinel: URL?)
    @discardableResult public func recoverCrashedLoads() -> [Recovery]
}
```

**One-shot serve calls (`MootInstallerCore`).** `McpOneShot.subprocessCall` spawns
`mootx01 serve`, handshakes, sends one frame and returns the response whose id matches:

```swift
public enum McpOneShotError: Error, CustomStringConvertible {
    case noResponse            // no frame with the request's id before stdout EOF
    case writeFailed(String)   // 2.14.0: a frame could not be written (the subprocess exited or closed its stdin)
}
```

The subprocess's stdin is marked `F_SETNOSIGPIPE` and every pipe end close-on-exec, and
frames are written with the throwing write, so a dead subprocess is `writeFailed`, never a
SIGPIPE that ends the caller. `mootx01 query` prints the error's text.

**Upgrade and a running daemon.** `mootx01 upgrade` restarts the daemon after it places a
binary. With `--no-restart`, or when a daemon bundle's signature is not verified, the old
daemon keeps running. Its `mootai` child is started from the `mootai` on disk, which is the
new one once the upgrade placed it. When the old daemon and the new `mootai` speak different
protocols, the child's answer is refused (`FactExtractionError.malformedResponse`), the child
is ended, and fact extraction fails until the daemon restarts. The `--no-restart` help says
so (`UpgradeCommand.swift:436`).

`--defaults` and the upgrade step install, in this order, the default finders, extractors
and judges, then the default base, then every default adapter. A package for a runtime the
port does not take is skipped with its reason. Hand-set paths in
`config.json` stay a development override: a package outside `<settingsDir>/models/`
has no install record and is checked only against its descriptor.

**The install record.** `model-package.json` at the package root (ModelRuntimeKit
`InstalledModelPackage`): `schema_version` 1, `id`, `kind`, `runtime`,
`archive_sha256`, `weights_id` and the manifest's `files`. Activation verifies every
package directory that carries one before it builds a descriptor (MODELRUNTIMEKIT_INTERFACE).

**Lines.** One per package, the same in both ports:

```text
✓ <id>: installed at <directory> (weights <weights id>)
✓ <id>: already installed from the same tarball
- <id>: skipped, the package is for the <runtime> runtime; this port installs <runtimes>
✗ <id>: refused, <reason>
```

`<runtimes>` is `coreai` in Swift and `onnx or candle` in Rust.

Any refusal exits non-zero. An estate, manifest or package id that does not resolve
prints `mootx01 models install: <reason>` on stderr and exits 1 in both ports.

**Upgrade step.** `mootx01 upgrade` (full, transient and `--backfill-only`) installs
every default package of the shipped manifest, after canonical payload convergence and
directly before template fact re-projection, so a newly installed finder package's
library re-projects in the same upgrade. It never opens the estate. It prints the lines
above, indented, or `✓ model packages: no models manifest` when none is shipped (it
passes). A refused package (on the Rust port including a shipped default it takes,
`onnx` or `candle`, that validation refuses) makes the step report failure. On the
estate-only route (`--backfill-only`, a transient estate) that fails the upgrade as any
step's does (`model package installation reported failure`, Swift
`modelPackagesUnavailable`); on the up-to-date path and the convergence routes it does
not. A default for a runtime the port does not take is skipped and is not a failure. The internal entry
points are Swift `UpgradeCommand.runModelPackagesInstall(estate:)` (over
`ModelsCommand.installShippedDefaults`) and Rust
`commands::upgrade::run_model_packages_install` (over
`commands::models::install_shipped_defaults`).

**Status.** `mootx01 status` lists the installed packages of the active estate's
settings directory with their weights IDs (`Installed models: none` when there are
none):

```text
Installed models:
  <id> (<kind>, <runtime>): weights <weights id>
  .replaced-<id>-<token>: earlier package <id> (weights <weights id>) kept after a failed install; move it back or remove it
```

The second form is an earlier package a failed install could not put back (`an
unreadable package` in place of the id when its record does not read).

After the packages, status prints the fact chain's stage switches from the same
settings directory, each with its effective value and where it came from (both
ports print the same text: Swift `FactChainSwitches.statusLines`, Rust
`aria_mcp::runtime::fact_chain_status_lines`):

```text
Fact threshold mode: <bins|curves> (<setting|package|default>[; no finder router])
Fact judge: <on|off> (<setting|package|default>[; default cut <c> while the floor is unset])
Fact quality levels: <no finder router|no level map (every kind keeps its bins cut)|not applied (curves mode)|fallback <kind> <asked> -> <applied|bins cut>, ...|fallback none>
```

The threshold mode is `fact_extraction.threshold_mode` when set (`setting`),
else the installed finder package's router config `threshold_mode`
(`package`, the file checked against the package manifest's
`router_config_sha256`), else `bins` (`default`). With no finder router (no
`selector_package`, or an Arctic selector package by its manifest's
architecture) the mode applies to nothing and the source carries `; no finder
router`. The judge is
`fact_extraction.judge` when set (`setting`), else the installed judge
package manifest's `default_switch` (`package`), else `off` (`default`); when
it is on and the manifest declares a `default_cut`, the line names it. The
`Fact confidence floor` line above carries `(unset)` while the estate sets no
floor, which is when that cut applies. A configuration that
does not read, parse or validate, a selector manifest the architecture read
refuses or whose architecture activation refuses (a v1 or unknown package), or
a finder router config that does not match its manifest, parse or validate,
a quality level row that names no level, or a level map the package load
would refuse (present without a pin, not matching it, or invalid; a null
`level_map_sha256` is no pin, as the load reads it), prints
every line as `unavailable (<reason>)`: the text both ports' readers
give, which is Swift activation's text where Rust activation reports only an
unsupported package.
The quality levels line (2.35.0) is the finder package's quality level report
at the estate's levels (FACTEXTRACTIONKIT_SPEC § Finder router, Quality
levels): the fallbacks by kind, or that the package ships no level map, or that
curves mode applies none; the extractor build logs the same report once
(`mootx01: fact quality levels: <report>`).
Status does not load the package's members or check install records, which
activation does, so a package those checks refuse can still print its mode.

**Activation of a tampered package.** A package whose files differ from its install
record leaves fact extraction off in both ports, and the record's reason reaches stderr
in both. The error type differs by port: Swift activation throws
`FactExtractionError.invalidRequest("installed model package refused: <reason>")`, which
its caller prints (the drain: `fact extraction not activated — <error>`); Rust activation
prints `AriaResident: installed model package refused: <reason>` on stderr and returns
`RuntimeFailure::AssetMismatch`, because its activation path returns `RuntimeFailure`.

## The ONNX Runtime library setting: `mootx01 models ort-library` (Rust)

```
mootx01 models ort-library <absolute-path>
```

Rust only: the Swift port runs no ONNX Runtime. The subcommand names the ONNX Runtime
library in the configuration directory's settings, `recall_compression.ort_library`, by
the rules of ONNXRUNTIMELIB_SPEC § 7 (When it writes): it writes the path when no
`ort_library` key exists in the `recall_compression` block or in any of its profiles; on
Windows it re-points every value, in the block or a profile, that names the library of an
earlier `%LOCALAPPDATA%\Programs` install; any other existing value is kept. It writes
through MootProductIdentity's settings writer, never by hand. `install.sh`, both
`install.ps1` scripts, the Windows setup and `mootx01 upgrade` run it (ONNXRUNTIMELIB_SPEC
§ 7, The install names it, through one writer).

- Written or re-pointed: `recall_compression.ort_library set to <path>` on stdout, exit 0.
- Kept: `recall_compression.ort_library already set; left as is` on stdout, exit 0.
- A path that is not an existing regular file, or a write that fails:
  `mootx01 models ort-library: <reason>` on stderr, exit 1.
- A `config.json` that the settings writer refuses as unreadable
  (MOOTPRODUCTIDENTITY_SPEC § 5.4, B-8a, and § 5.6) is left unchanged:
  `mootx01 models ort-library: config.json is unreadable` on stderr, exit 1.
- A path that is not absolute, or not exactly one argument: a usage error
  (`Error: 'models ort-library' takes an absolute path; '<path>' is not one.` or
  `Error: 'models ort-library' takes exactly one absolute path.`), exit 64.

Status: the subcommand decides Kept from its own parse of `config.json`, which is more
lenient than B-8a, before the writer reads the file. So a file that B-8a refuses but that
parse reads (a repeated key, for one), and whose values already name a library that is not
re-pointed, reads Kept: the Kept line, exit 0, the file unchanged.

## Canonical payload convergence

`mootx01 upgrade` (full, transient, and `--backfill-only`) runs a canonical
payload convergence step in both ports. It comes after every step of the 1.1.x
line (the schema ladder through vector reclaim) and the derivation quality rank
backfill, and before the model package install and template fact re-projection. The step rewrites each canonical fact value that an earlier
Rust build stored in its own payload encoding into the format both ports read
(LOCUSKIT_SPEC § Canonical fact enumeration, GENIUSLOCUSKIT_SPEC
§ Re-projection). Until it runs, both ports refuse such a row with an error
naming `mootx01 upgrade`. Re-projection reads the same payloads, so the
convergence runs first. The step is idempotent: a converged estate rewrites
nothing. Like every data step, it quiesces the resident daemon only when the
estate is the resident one. It prints one line:

```text
  ✓ canonical payloads: <rewritten> rewritten to the shared format, <current> already current, <unreadable> unreadable (of <examined>)
```

On failure it prints `✗ canonical payload convergence failed: <error>`,
rows already rewritten keep the shared format, and the upgrade exits non-zero on
every route (MOOTX01_CLI_SPEC § 5.3). The internal entry points are Swift
`UpgradeCommand.runCanonicalPayloadConvergence(estate:home:)` and Rust
`commands::upgrade::run_canonical_payload_convergence`.
