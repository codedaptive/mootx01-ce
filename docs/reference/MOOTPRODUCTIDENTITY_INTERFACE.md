---
title: MootProductIdentity Interface
version: 7.0.2
status: active
date: 2026-12-24
description: "Public API surface of MootProductIdentity: the signatures and constant values that satisfy MOOTPRODUCTIDENTITY_SPEC.md, Swift then Rust, with a concordance."
spec_type: kit
package: MootProductIdentity
languages: [swift, rust]
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOTPRODUCTIDENTITY_SPEC.md   # the contract this interface implements
  - docs/reference/INSTALLER_INTERFACE.md        # seeder callers; MootPaths, the Swift twin of the Rust paths module
---

# MootProductIdentity Interface

This document carries the kit's documentation version: one number shared with
`MOOTPRODUCTIDENTITY_SPEC.md`, and the two change together. The package
manifests do not carry it. Behaviour is cited from the SPEC by section.

## § 1: Package layout

**Swift:** `packages/libs/MootProductIdentity/`

- `Sources/MootProductIdentity/MootProductIdentity.swift`, the `MootProductIdentity+*.swift` extensions and the `ConfigJSONText*.swift` files: the whole port, one
  `public enum MootProductIdentity`
- `Tests/MootProductIdentityTests/`: `MootProductIdentityTests.swift`, `MootProductIdentity+StorageTests.swift`, `MootProductIdentity+LoggingTests.swift`, `MootProductIdentity+KeychainTests.swift`, `MootProductIdentity+HasUnicodeScalarPrefixTests.swift`, `ConfigJSONTextTests.swift`, `SettingsNestedValuesTests.swift`, `InstalledShareTests.swift`, `FixtureParityListTests.swift` (unit).
- `Tests/Integration/MootProductIdentityIntegrationTests/`: `SettingsTests.swift`, `SettingsTests+WriteValuesBoolean.swift`, `SettingsCoreAIPrecisionTests.swift`, `WriteNestedValuesTests.swift`, `InstalledShareIntegrationTests.swift` and `FixtureParityListIntegrationTests.swift` (integration target; no resources).
- `Tests/Support/MootProductIdentityTestSupport/`: `FixtureParityListScan.swift`, the scanner both test targets depend on (helper target, no tests).
- `Fixtures/product_identity.json`: the shared conformance fixture, copied into
  the test target as a resource
- `Package.swift`: library product `MootProductIdentity`, macOS 27, iOS 27, no
  package dependencies

**Rust:** `packages/libs/MootProductIdentity/rust/`

- `src/lib.rs` and the modules it declares (`src/<module>.rs`, with `src/<module>/` beside it): the whole port, crate `moot-product-identity`, lib
  `moot_product_identity`; unit tests for `settings` in `src/settings/settings_tests.rs`
- `tests/`: unit program `main.rs`, `fixture_parity.rs`, `fixture_parity_list.rs`, `fixture_parity_list_scan.rs`, `fixture_parity_table.rs` and `installed_share_tests.rs`.
- `tests/integration/`: `main.rs`, `settings_tests.rs`, `write_values_boolean_tests.rs`, `write_nested_values_tests.rs`, `installed_share_tests.rs` and `fixture_parity_list.rs`, plus `../fixture_parity_list_scan.rs` and `../fixture_parity_table.rs` by `#[path]`; the integration target declares `test = false`. With `autotests = false`, each program lists its modules.
- `Cargo.toml`: one dependency, `serde_json` with `float_roundtrip`. The crate
  does not enable `preserve_order`; it arrives through Cargo feature unification
  in any build that also compiles a crate enabling it (GeniusLocusKit's kit and
  migrations crates, QueueKit), which includes the shipped `mootx01` CLI and
  moot-mgr. With it, the writer and the seeder keep the existing file's key order
  and append new keys, and the remover swap-removes (`Map::remove` is
  `swap_remove` under `preserve_order`, so the removed key's slot takes the
  section's last key, and a dropped section's slot takes the file's last
  top-level key). A build graph that compiles this crate without any member
  enabling `preserve_order` writes sorted keys (for example this crate's
  standalone test build). Key order is outside the contract: SPEC § 5.6 B-20,
  § 10.2 D-11.

## § 2: Swift public surface

Everything is a static member of `public enum MootProductIdentity`. The
composing helpers `product(_:)` and `vendor(_:)` are internal, not public.

### § 2.1: Roots

```swift
public static let productRoot = "com.mootx01"
public static let vendorRoot = "com.codedaptive.mootx01"
```

SPEC § 4 I-1.

### § 2.2: `Storage`

```swift
public enum Storage {
    public static let applicationSupportFolder: String   // "com.mootx01.ce"
    public static let catalogFile: String                // "estatecatalog.json"
    public static let databasesFolder: String            // "databases"
    public static let defaultEstateName: String          // "default"
    public static let estateDatabaseFile: String         // "estate.sqlite"
    public static let communityDaemonFolder: String      // "community-daemon"
    public static let identityFolder: String             // "identity"
    public static let latticeFolder: String              // "com.mootx01.lattice"
    public static let unixDataFolder: String             // "mootx01" (carried for parity; LatticeLib's NovelPoolSubmitter reads it on its non-Apple path)

    public static func applicationSupportDirectory(homeDirectory: URL) -> URL
    public static func processHome(
        environment: [String: String] = ProcessInfo.processInfo.environment,
        entitledGroups: [String] = signedApplicationGroups(),
        groupContainer: (String) -> URL? = { FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: $0) }
    ) -> URL
    public static var configurationDirectory: URL { get }
    public static func signedApplicationGroups() -> [String]
}
```

- `applicationSupportDirectory(homeDirectory:)`:
  `<home>/Library/Application Support/com.mootx01.ce`, standardised; path
  arithmetic only (R-235).
- `processHome`: the three-home rule, SPEC § 5.3 B-5 (R-235).
- `configurationDirectory`: `applicationSupportDirectory(homeDirectory: processHome())` (R-235).
- `signedApplicationGroups()`: the process's signed
  `com.apple.security.application-groups` on macOS; `[]` elsewhere (R-235).

### § 2.3: `InstalledShare`

```swift
public enum InstalledShare {
    public static func installDirectory(executableURL: URL) -> URL
    public static func mootaiExecutable(executableURL: URL) -> URL        // <install dir>/mootai
    public static func shareDirectory(executableURL: URL) -> URL          // <install dir>/../share/mootx01
    public static func modelsDirectory(executableURL: URL) -> URL         // <share>/models
    public static func configuredModelsDirectory(configurationDirectory: URL) -> URL   // <configuration dir>/models
    public static func configuredModelDirectory(modelID: String, configurationDirectory: URL) -> URL
    public static func modelSearchDirectories(modelID: String, configurationDirectory: URL,
                                              executableURL: URL?) -> [URL]
    public static var currentExecutableURL: URL? { get }                  // Bundle.main.executableURL
}
```

SPEC § 5.8. `installDirectory` joins a relative path in a URL with no base to
the process working directory read at the call, before link resolution or lexical
folding; an empty reference names that directory. Absolute inputs and URLs with
a base keep the B-23 rules. `mootaiExecutable` is SPEC B-28 (R-235): the CLI and
the bundled daemon provider resolve the same `<install dir>/mootai`.

### § 2.4: `Logging`

```swift
public enum Logging {
    public static let subsystem: String   // "com.mootx01.kit"
    public static func category(_ module: String, topic: String? = nil) -> String
}
```

SPEC § 5.1 B-2. `category` returns `module` for a nil or empty topic, otherwise
`module.topic`.

### § 2.5: `Services`

```swift
public enum Services {
    public static let daemonLabel: String                     // "com.mootx01.daemon"
    public static let managerLabel: String                    // "com.mootx01.mgr"
    public static let contractHostOwner: String               // "com.mootx01.daemon.contracthost"
    public static let daemonProviderLaunchAgentLabel: String  // "com.codedaptive.mootx01.daemon"
    public static let bonjourServiceType: String              // "_mootx01._tcp"
    public static let federationBonjourServiceType: String    // "_mootx01-fed._tcp"
    public static let urlScheme: String                       // "mootx01"
}
```

### § 2.6: `Keychain`

```swift
public enum Keychain {
    public static let estateKeyService: String                    // "com.codedaptive.mootx01"
    public static let sharedAccessGroup: String                   // "com.codedaptive.mootx01.shared"
    public static let estateIdentityService: String               // "com.mootx01.estate.identity"
    public static let lanCredentialService: String                // "com.codedaptive.mootx01.lan-credential"
    public static let daemonAuthService: String                   // "com.codedaptive.mootx01.daemon-auth"
    public static let daemonProofService: String                  // "com.codedaptive.mootx01.daemon-proof"
    public static let crossInstallCustodyProofService: String     // "com.codedaptive.mootx01.cross-install-custody-proof"
    public static let secretSyncSigningHandleService: String      // "com.codedaptive.mootx01.secret-sync.signing-handle"
    public static let secretSyncAgreementHandleService: String    // "com.codedaptive.mootx01.secret-sync.agreement-handle"
    public static let secretSyncProtectedHeadService: String      // "com.codedaptive.mootx01.secret-sync.protected-head"
    public static func syncTierService(_ tier: String) -> String  // "com.codedaptive.mootx01.sync-tier.<tier>"
    public static let syncTierAccessGroup: String                 // "com.codedaptive.mootx01"
    public static let estateSurgeryCloneRecipientService: String  // "com.codedaptive.mootx01.estate-surgery.clone-recipient"
}
```

`syncTierService("")` is `com.codedaptive.mootx01.sync-tier.`, the fixture leaf
`keychain.syncTierServicePrefix`. Vendor-root services never change, SPEC § 4 I-5.

### § 2.7: `Apple`

```swift
public enum Apple {
    public static let appGroup: String                     // "group.com.codedaptive.mootx01"
    public static let spotlightDomain: String              // "com.codedaptive.mootx01.memory"
    public static let miningRefreshTaskIdentifier: String  // "com.codedaptive.mootx01.mining.refresh"
    public static let shareErrorDomain: String             // "com.codedaptive.mootx01.share"

    public enum BundleIdentifiers {
        public static let macOSApp: String                        // "com.codedaptive.mootx01.macos"
        public static let iOSApp: String                          // "com.codedaptive.mootx01.ios"
        public static let communityMacOSApp: String               // "com.codedaptive.mootx01.community.macos"
        public static let daemonProvider: String                  // "com.codedaptive.mootx01.macos.daemonprovider"
        public static let daemonHelper: String                    // "com.codedaptive.mootx01.macos.daemonhelper"
        public static let daemonProofHost: String                 // "com.codedaptive.mootx01.macos.daemonproofhost"
        public static let custodyProofSandboxHelper: String       // "com.codedaptive.mootx01.macos.custodyproof.sandboxhelper"
        public static let custodyProofDeveloperIDDaemon: String   // "com.codedaptive.mootx01.macos.custodyproof.developeriddaemon"
    }
}
```

### § 2.8: `Preferences`

```swift
public enum Preferences {
    public static let residency: String                      // "com.mootx01.residency"
    public static let gatewayHasCompletedOnboarding: String  // "com.mootx01.gateway.hasCompletedOnboarding"
    public static let gatewayIsAdvancedMode: String          // "com.mootx01.gateway.isAdvancedMode"
    public static let gatewayShowQuickCapture: String        // "com.mootx01.gateway.showQuickCapture"
    public static let portableOnPowerOnly: String            // "com.mootx01.portable.onPowerOnly"
    public static let portableServiceName: String            // "com.mootx01.portable.serviceName"
}
```

### § 2.9: `Queues`

```swift
public enum Queues {
    public static let ariaHTTPAccept: String               // "com.mootx01.ariamcp.http.accept"
    public static let ariaHTTPRawRead: String              // "com.mootx01.ariamcp.rawread"
    public static let managerControlChannelAccept: String  // "com.mootx01.mgr.controlchannel.accept"
    public static let managerHTTPReadAPIAccept: String     // "com.mootx01.mgr.httpreadapi.accept"
    public static let lanDiscovery: String                 // "com.mootx01.landiscovery"
    public static let lanBrowser: String                   // "com.mootx01.lanbrowser"
}
```

### § 2.10: `Settings`

```swift
public struct Settings: Sendable {
    // Resolved values (fields table below)
    public let daemonStatsStore: String?
    public let factExtractionCoreAIAsset: String?
    public let factExtractionCoreAITokenizer: String?
    public let factExtractionCoreAIPrecision: String?
    public let factExtractionModelVersion: String?
    public let factExtractionNativePackage: String?
    public let dutyFactExtractionBatch: Int
    public let dutySubjectBackfillBatch: Int
    public let dutyFactSourceLeaseSeconds: Int
    public let dutyFactExtractionCadenceSeconds: Int
    public let dutyAnomalySweepChests: Int
    public let dutyChestRebinBatch: Int
    public let mootaiIdleSeconds: Int
    public let mootaiMaximumRequests: Int
    public let contextDistillReferenceExpansionMaxBytes: Int
    public let contextDistillReferenceExpansionMaxRatio: Int
    public let signalLog: String?
    public let signalLogRun: String?
    public let modelsReleaseCatalogURL: String

    public static let defaultModelsReleaseCatalogURL: String
        // "https://github.com/codedaptive/mootx01-ce/releases/download/models-catalog/catalog.json"

    public static func load(configurationDirectory: URL = Storage.configurationDirectory) -> Settings

    @discardableResult
    public static func seedDefaultsIfAbsent(defaultStatsStorePath: String,
                                            configurationDirectory: URL = Storage.configurationDirectory) -> Bool

    public static func writeValues<Value: SettingValueConvertible>(_ values: [String: Value], inSection section: String,
                                                                   configurationDirectory: URL = Storage.configurationDirectory) throws

    public static func removeValues(_ keys: [String], fromSection section: String,
                                    configurationDirectory: URL = Storage.configurationDirectory) throws

    public static func writeNestedValues(_ values: [(path: [String], value: String)],
                                         configurationDirectory: URL = Storage.configurationDirectory) throws

    public struct WriteError: Error, Equatable, Sendable, CustomStringConvertible {
        public let reason: String
        public init(_ reason: String)
        public var description: String { get }   // reason
    }

    public enum SettingValue: Sendable, Equatable {
        case string(String)
        case bool(Bool)
    }

    public protocol SettingValueConvertible: Sendable {
        var settingValue: SettingValue { get }
    }
}

extension String: Settings.SettingValueConvertible          // settingValue == .string(self)
extension Bool: Settings.SettingValueConvertible            // settingValue == .bool(self)
extension Settings.SettingValue: Settings.SettingValueConvertible   // settingValue == self
```

`writeValues` writes each `.string` value as a JSON string and each `.bool` value as
JSON `true` or `false`. A `[String: String]` argument infers `Value == String` and
writes every value as a JSON string; a `[String: Bool]` argument writes every value as
a JSON boolean; a write that mixes strings and booleans passes `[String: SettingValue]`.

The initialiser is private: a `Settings` value comes only from `load`. The file
name (`config.json`) and the display key path (`daemon.stats_store`) are
internal. `writeValues`, `writeNestedValues` and `removeValues` throw `WriteError`; reasons are listed
in SPEC § 5.6 B-19 (R-235; the platform detail after the colon differs by port). Both write atomically and keep the existing file's permission
bits. A symbolic `config.json` is resolved to the file its link chain names, one link at
a time and at most 40 hops, before it is read or written; no link in the chain is
changed. A loop, a chain still a link after 40 hops, or a path that cannot be examined
(an unsearchable directory, EACCES, or a non-directory component, ENOTDIR) fails with
`config.json could not be written: <platform detail>`, as in Rust. A missing file or a
dangling link is a no-op for `removeValues`; the writer and seeder create the file at
the path the dangling link names, keeping the link.
The rules are in SPEC B-18.

`writeNestedValues` sets each `(path, value)` pair (SPEC B-17a): every segment is one
key taken whole, a path names at least a section and a key, every pair goes in one
write, a missing parent object is created, and the last segment is set to the string
whatever it held. A parent that exists and is not an object (`null` included) refuses
the whole write, naming the first such parent met with the pairs taken in the order
given: `config.json <segments up to that parent, joined by .> is not a JSON object`.
A path shorter than two segments is refused with
`config.json key path must name a section and a key`. The file is unchanged after a
refusal.

`load` reads `config.json` through the link as the kernel does, so a chain the kernel
refuses to read through reads as missing and `load` returns defaults.

`signalLog` and `signalLogRun` are the Swift twins of
`settings::ProductSettings.signal_log` and `signal_log_run` (§ 3.10). Each reads as
`nil` (Rust `None`) when the key is absent, not a string, or empty (R-236).

Seeder return (SPEC § 5.5 B-15): `true` when the key was already present **or**
the file was written; `false` when the write failed (a link chain that loops, or is still a link after 40 hops, included) or the seeder refused an
existing file (SPEC § 5.5 B-14), which is left unchanged. The write is atomic
(SPEC I-8): a failed write leaves an existing file unchanged and no temporary file
behind. The path is written with `/` unescaped (SPEC B-20).

### § 2.11: `hasUnicodeScalarPrefix`

`static func hasUnicodeScalarPrefix(_ text: String, _ prefix: String) -> Bool`: true when the Unicode scalars of `prefix` are the first scalars of `text`, compared one by one with no normalisation (SPEC § 5.9). Swift only. Rust has no twin: str::starts_with compares UTF-8 bytes, which gives the same answer for any prefix.

## § 3: Rust public surface

Crate `moot_product_identity`.

### § 3.1: Roots

```rust
pub const PRODUCT_ROOT: &str = "com.mootx01";
pub const VENDOR_ROOT: &str = "com.codedaptive.mootx01";
```

### § 3.2: `storage`

```rust
pub mod storage {
    pub const APPLICATION_SUPPORT_FOLDER: &str = "com.mootx01.ce";
    pub const UNIX_DATA_FOLDER: &str = "mootx01";
    pub const LATTICE_FOLDER: &str = "com.mootx01.lattice";
    pub const CATALOG_FILE: &str = "estatecatalog.json";
    pub const DATABASES_FOLDER: &str = "databases";
    pub const DEFAULT_ESTATE_NAME: &str = "default";
    pub const ESTATE_DATABASE_FILE: &str = "estate.sqlite";
    pub const COMMUNITY_DAEMON_FOLDER: &str = "community-daemon";
    pub const IDENTITY_FOLDER: &str = "identity";

    pub fn process_home() -> PathBuf;
    pub fn configuration_directory() -> PathBuf;
    pub fn configuration_directory_from(home: PathBuf,
                                        platform_variable: impl Fn(&str) -> Option<String>) -> PathBuf;
}
```

- `process_home()`: `HOME` (Unix) or `USERPROFILE` (Windows), `.` when unset.
  No sandbox branch (R-235).
- `configuration_directory()`: SPEC § 5.3 B-6 (R-235); empty platform variables read as
  unset.
- `configuration_directory_from`: the same rule with its inputs passed in;
  `platform_variable` answers `XDG_DATA_HOME` (Unix) or `LOCALAPPDATA` (Windows).
  The caller decides how an empty value is treated.

### § 3.3: `installed_share`

```rust
pub mod installed_share {
    pub fn install_dir(executable: &Path) -> PathBuf;
    pub fn mootai_executable(executable: &Path) -> PathBuf;         // <install dir>/mootai (mootai.exe on Windows)
    pub fn share_dir(executable: &Path) -> PathBuf;                 // <install dir>/../share/mootx01
    pub fn models_dir(executable: &Path) -> PathBuf;                // <share>/models
    pub fn configured_models_dir(configuration_dir: &Path) -> PathBuf;
    pub fn configured_model_dir(model_id: &str, configuration_dir: &Path) -> PathBuf;
    pub fn model_search_dirs(model_id: &str, configuration_dir: &Path,
                             executable: Option<&Path>) -> Vec<PathBuf>;
    pub fn current_executable() -> Option<PathBuf>;                // std::env::current_exe().ok()
}
```

`install_dir` returns an absolute directory in both ports (R-215). A relative input
is joined to the working directory first: Rust joins it to `std::env::current_dir()`,
read at the call, and Swift joins it to its `URL`'s base directory as Foundation
resolves it (`URL(fileURLWithPath:)` records the working directory when built).
For a relative path in a URL with no base, Swift reads and joins the process
working directory at the call; an empty reference names that directory. Absolute
inputs are unchanged even in a URL with a base. An existing executable then
resolves with `std::fs::canonicalize`, keeping its
canonical spelling; Swift does the same with `realpath`, given the joined path. Links
resolve before any `..` is folded, so on macOS a `/tmp` path answers
`/private/tmp/...` in both ports, and `link/../x/mootx01`, with `link` a symlink into
a sibling directory, answers the canonical `x` beside the link's target. A path that
cannot be resolved is folded lexically from the joined path. If the working directory
cannot be read, the answer is unspecified and nothing panics (R-215). SPEC § 5.8
(B-23). `mootai_executable` is SPEC B-28; on Windows its leaf is `mootai.exe`, a
Rust-only branch (R-235; § 5.1).

### § 3.4: `logging`

```rust
pub mod logging {
    pub const SUBSYSTEM: &str = "com.mootx01.kit";
    pub fn category(module: &str, topic: Option<&str>) -> String;
}
```

`category(m, Some(""))` returns `m`, as `category(m, None)` does, in both ports
(SPEC B-2).

### § 3.5: `services`

```rust
pub mod services {
    pub const DAEMON_LABEL: &str = "com.mootx01.daemon";
    pub const MANAGER_LABEL: &str = "com.mootx01.mgr";
    pub const CONTRACT_HOST_OWNER: &str = "com.mootx01.daemon.contracthost";
    pub const DAEMON_PROVIDER_LAUNCH_AGENT_LABEL: &str = "com.codedaptive.mootx01.daemon";
    pub const BONJOUR_SERVICE_TYPE: &str = "_mootx01._tcp";
    pub const FEDERATION_BONJOUR_SERVICE_TYPE: &str = "_mootx01-fed._tcp";
    pub const URL_SCHEME: &str = "mootx01";
}
```

### § 3.6: `keychain`

```rust
pub mod keychain {
    pub const ESTATE_KEY_SERVICE: &str = "com.codedaptive.mootx01";
    pub const SHARED_ACCESS_GROUP: &str = "com.codedaptive.mootx01.shared";
    pub const ESTATE_IDENTITY_SERVICE: &str = "com.mootx01.estate.identity";
    pub const LAN_CREDENTIAL_SERVICE: &str = "com.codedaptive.mootx01.lan-credential";
    pub const DAEMON_AUTH_SERVICE: &str = "com.codedaptive.mootx01.daemon-auth";
    pub const DAEMON_PROOF_SERVICE: &str = "com.codedaptive.mootx01.daemon-proof";
    pub const CROSS_INSTALL_CUSTODY_PROOF_SERVICE: &str = "com.codedaptive.mootx01.cross-install-custody-proof";
    pub const SECRET_SYNC_SIGNING_HANDLE_SERVICE: &str = "com.codedaptive.mootx01.secret-sync.signing-handle";
    pub const SECRET_SYNC_AGREEMENT_HANDLE_SERVICE: &str = "com.codedaptive.mootx01.secret-sync.agreement-handle";
    pub const SECRET_SYNC_PROTECTED_HEAD_SERVICE: &str = "com.codedaptive.mootx01.secret-sync.protected-head";
    pub const SYNC_TIER_SERVICE_PREFIX: &str = "com.codedaptive.mootx01.sync-tier.";
    pub const SYNC_TIER_ACCESS_GROUP: &str = "com.codedaptive.mootx01";
    pub const ESTATE_SURGERY_CLONE_RECIPIENT_SERVICE: &str = "com.codedaptive.mootx01.estate-surgery.clone-recipient";

    pub fn sync_tier_service(tier: &str) -> String;   // SYNC_TIER_SERVICE_PREFIX + tier
}
```

The Rust port has no Keychain; the strings are carried so both ports print and
compare the same values.

### § 3.7: `apple`

```rust
pub mod apple {
    pub const APP_GROUP: &str = "group.com.codedaptive.mootx01";
    pub const SPOTLIGHT_DOMAIN: &str = "com.codedaptive.mootx01.memory";
    pub const MINING_REFRESH_TASK_IDENTIFIER: &str = "com.codedaptive.mootx01.mining.refresh";
    pub const SHARE_ERROR_DOMAIN: &str = "com.codedaptive.mootx01.share";

    pub mod bundle_identifiers {
        pub const MACOS_APP: &str = "com.codedaptive.mootx01.macos";
        pub const IOS_APP: &str = "com.codedaptive.mootx01.ios";
        pub const COMMUNITY_MACOS_APP: &str = "com.codedaptive.mootx01.community.macos";
        pub const DAEMON_PROVIDER: &str = "com.codedaptive.mootx01.macos.daemonprovider";
        pub const DAEMON_HELPER: &str = "com.codedaptive.mootx01.macos.daemonhelper";
        pub const DAEMON_PROOF_HOST: &str = "com.codedaptive.mootx01.macos.daemonproofhost";
        pub const CUSTODY_PROOF_SANDBOX_HELPER: &str = "com.codedaptive.mootx01.macos.custodyproof.sandboxhelper";
        pub const CUSTODY_PROOF_DEVELOPER_ID_DAEMON: &str = "com.codedaptive.mootx01.macos.custodyproof.developeriddaemon";
    }
}
```

### § 3.8: `preferences`

```rust
pub mod preferences {
    pub const RESIDENCY: &str = "com.mootx01.residency";
    pub const GATEWAY_HAS_COMPLETED_ONBOARDING: &str = "com.mootx01.gateway.hasCompletedOnboarding";
    pub const GATEWAY_IS_ADVANCED_MODE: &str = "com.mootx01.gateway.isAdvancedMode";
    pub const GATEWAY_SHOW_QUICK_CAPTURE: &str = "com.mootx01.gateway.showQuickCapture";
    pub const PORTABLE_ON_POWER_ONLY: &str = "com.mootx01.portable.onPowerOnly";
    pub const PORTABLE_SERVICE_NAME: &str = "com.mootx01.portable.serviceName";
}
```

### § 3.9: `queues`

```rust
pub mod queues {
    pub const ARIA_HTTP_ACCEPT: &str = "com.mootx01.ariamcp.http.accept";
    pub const ARIA_HTTP_RAW_READ: &str = "com.mootx01.ariamcp.rawread";   // mirrored for parity; the Rust port has no such thread
    pub const MANAGER_CONTROL_CHANNEL_ACCEPT: &str = "com.mootx01.mgr.controlchannel.accept";
    pub const MANAGER_HTTP_READ_API_ACCEPT: &str = "com.mootx01.mgr.httpreadapi.accept";
    pub const LAN_DISCOVERY: &str = "com.mootx01.landiscovery";
    pub const LAN_BROWSER: &str = "com.mootx01.lanbrowser";
}
```

### § 3.10: `settings`

```rust
pub mod settings {
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ProductSettings {
        pub daemon_stats_store: Option<String>,
        pub fact_extraction_native_package: Option<String>,
        pub fact_extraction_onnx_asset: Option<String>,
        pub fact_extraction_tokenizer: Option<String>,
        pub fact_extraction_model_version: Option<String>,
        pub context_distill_reference_expansion_max_bytes: usize,
        pub context_distill_reference_expansion_max_ratio: usize,
        pub duty_fact_extraction_batch: usize,
        pub duty_subject_backfill_batch: usize,
        pub duty_fact_source_lease_seconds: u64,
        pub duty_fact_extraction_cadence_seconds: u64,
        pub duty_anomaly_sweep_chests: usize,
        pub duty_chest_rebin_batch: usize,
        pub mootai_idle_seconds: u64,
        pub mootai_maximum_requests: u64,
        pub signal_log: Option<String>,
        pub signal_log_run: Option<String>,
        pub models_release_catalog: String,
    }
    impl Default for ProductSettings { /* the § 4 defaults; equals load() of `{}` */ }

    pub const DEFAULT_MODELS_RELEASE_CATALOG: &str =
        "https://github.com/codedaptive/mootx01-ce/releases/download/models-catalog/catalog.json";

    pub fn load(config_dir: &Path) -> ProductSettings;
    pub fn seed_defaults_if_absent(config_dir: &Path, default_stats_store_path: &str) -> std::io::Result<bool>;
    pub fn write_values<V: Clone + Into<SettingValue>>(config_dir: &Path, section: &str, values: &[(String, V)]) -> Result<(), String>;
    pub fn remove_values(config_dir: &Path, section: &str, keys: &[&str]) -> Result<(), String>;
    pub fn write_nested_values(config_dir: &Path, values: &[(&[&str], &str)]) -> Result<(), String>;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum SettingValue {
        String(String),
        Bool(bool),
    }
    impl From<String> for SettingValue { /* SettingValue::String */ }
    impl From<&str> for SettingValue { /* SettingValue::String */ }
    impl From<bool> for SettingValue { /* SettingValue::Bool */ }
}
```

`write_values` writes each `SettingValue::String` as a JSON string and each
`SettingValue::Bool` as JSON `true` or `false`. `V` is any type with an
`Into<SettingValue>`: `String`, `&str`, `bool`, or `SettingValue` itself (the standard
`From<T> for T`), so a write that mixes strings and booleans passes `&[(String, SettingValue)]`.

The file name constant and the parsing helpers (`load_from_file`,
`parse_settings`) are private or `pub(crate)`. Every field is public, so a
consumer can build a `ProductSettings` directly; `Default` holds the same values
`load` returns for an empty file.

`load` reads `config.json` through the link as the kernel does, so a chain the kernel
refuses to read through reads as missing and `load` returns defaults.

Seeder return (SPEC § 5.5 B-15): `Ok(true)` when the key was already present
(nothing written), `Ok(false)` when the file was written, `Err` when the write
failed (a link chain that loops, or is still a link after 40 hops, included) or the
seeder refused an existing file (SPEC § 5.5 B-14), which is left unchanged. The write is
atomic (SPEC I-8): a failed write leaves an existing file unchanged and no temporary
file behind. It keeps the existing file's permission bits, and a symbolic `config.json`
is resolved to the file it names before it is read or written (SPEC B-18). The path is
written with `/` unescaped (SPEC B-20).

`write_values`, `write_nested_values` and `remove_values` follow the same rules: they write atomically, keep
the existing file's permission bits, and resolve a symbolic `config.json` to the file it
names. A loop, a chain still a link after 40 hops, or a path that cannot be examined
(an unsearchable directory, EACCES, or a non-directory component, ENOTDIR) is refused
with `config.json could not be written: ...`, as in Swift. A dangling link is completed at the path it
names by `write_values`, `write_nested_values` and the seeder; `remove_values` on it is a no-op. The rules
are in SPEC B-18 and B-19.

`write_nested_values` follows SPEC B-17a as the Swift `writeNestedValues` does, with the
same refusal reasons: a non-object parent (`null` included) on a path, the first met with
the pairs in the order given, is named as `config.json <segments joined by .> is not a JSON
object`, and a path shorter than two segments is refused with
`config.json key path must name a section and a key`.

### § 3.11: `paths`

```rust
pub mod paths {
    pub fn daemon_stats_store_default(config_dir: &Path) -> String;   // <config_dir>/moot-mgr/stats.sqlite
}
```

Its Swift twin is not in this library: `MootPaths.daemonStatsStoreDefault(dataDir:)`
in `MootInstallerCore` (`apps/mootx01`), documented in `INSTALLER_INTERFACE.md`.

## § 4: Settings fields

One row per field. Kind and defaults per SPEC § 5.4; "n/a" means the port does
not read the key.

| JSON key | Swift field | Rust field | Default |
|---|---|---|---|
| `daemon.stats_store` | `daemonStatsStore: String?` | `daemon_stats_store: Option<String>` | `nil` / `None` |
| `fact_extraction.coreai_asset` | `factExtractionCoreAIAsset: String?` | n/a (R-235) | `nil` |
| `fact_extraction.coreai_tokenizer` | `factExtractionCoreAITokenizer: String?` | n/a (R-235) | `nil` |
| `fact_extraction.coreai_precision` | `factExtractionCoreAIPrecision: String?` | n/a (R-235) | `nil` |
| `fact_extraction.model_version` | `factExtractionModelVersion: String?` | `fact_extraction_model_version: Option<String>` | `nil` / `None` |
| `fact_extraction.native_package` | `factExtractionNativePackage: String?` | `fact_extraction_native_package: Option<String>` | `nil` / `None` |
| `fact_extraction.onnx_asset` | n/a (R-235) | `fact_extraction_onnx_asset: Option<String>` | `None` |
| `fact_extraction.gguf` | n/a (R-235) | n/a (ADR 0078; ignored) | n/a |
| `fact_extraction.tokenizer` | n/a (R-235) | `fact_extraction_tokenizer: Option<String>` | `None` |
| `context_distill.reference_expansion_max_bytes` | `contextDistillReferenceExpansionMaxBytes: Int` | `context_distill_reference_expansion_max_bytes: usize` | 8388608 |
| `context_distill.reference_expansion_max_ratio` | `contextDistillReferenceExpansionMaxRatio: Int` | `context_distill_reference_expansion_max_ratio: usize` | 64 |
| `duties.fact_extraction_batch` | `dutyFactExtractionBatch: Int` | `duty_fact_extraction_batch: usize` | 16 |
| `duties.subject_backfill_batch` | `dutySubjectBackfillBatch: Int` | `duty_subject_backfill_batch: usize` | 32 |
| `duties.fact_source_lease_seconds` | `dutyFactSourceLeaseSeconds: Int` | `duty_fact_source_lease_seconds: u64` | 120 |
| `duties.fact_extraction_cadence_seconds` | `dutyFactExtractionCadenceSeconds: Int` | `duty_fact_extraction_cadence_seconds: u64` | 3600 |
| `duties.anomaly_sweep_chests` | `dutyAnomalySweepChests: Int` | `duty_anomaly_sweep_chests: usize` | 8 |
| `duties.chest_rebin_batch` | `dutyChestRebinBatch: Int` | `duty_chest_rebin_batch: usize` | 1 |
| `mootai.idle_seconds` | `mootaiIdleSeconds: Int` | `mootai_idle_seconds: u64` | 120 |
| `mootai.maximum_requests` | `mootaiMaximumRequests: Int` | `mootai_maximum_requests: u64` | 256 |
| `signal_log` | `signalLog: String?` | `signal_log: Option<String>` | `nil` / `None` |
| `signal_log_run` | `signalLogRun: String?` | `signal_log_run: Option<String>` | `nil` / `None` |
| `models.release_catalog` | `modelsReleaseCatalogURL: String` | `models_release_catalog: String` | `defaultModelsReleaseCatalogURL` / `DEFAULT_MODELS_RELEASE_CATALOG` |

## § 5: Swift and Rust concordance

Naming rule: a Swift `lowerCamel` static maps to a Rust `SCREAMING_SNAKE` const
inside a `snake_case` module (`Apple.BundleIdentifiers.macOSApp` is
`apple::bundle_identifiers::MACOS_APP`); a Swift function maps to a
`snake_case` function. Every constant in §§ 2.1 to 2.9 and § 2.10's
`defaultModelsReleaseCatalogURL` has its twin under that rule, and the fixture
pins both (SPEC § 4 I-4). The rows below cover the functions, the types, and
every item that is not a one-to-one twin.

| Swift | Rust | Notes |
|---|---|---|
| `productRoot`, `vendorRoot` | `PRODUCT_ROOT`, `VENDOR_ROOT` | |
| `Storage.unixDataFolder` | `storage::UNIX_DATA_FOLDER` | read at run time by Rust; Swift carries it for parity, and LatticeLib's `NovelPoolSubmitter` reads the Swift constant (§ 5.1) |
| `Storage.applicationSupportDirectory(homeDirectory:)` | none | Swift only (R-235) |
| `Storage.processHome(environment:entitledGroups:groupContainer:)` | `storage::process_home()` | not twins (R-235): Swift applies the three-home sandbox rule; Rust reads `HOME` / `USERPROFILE` only |
| `Storage.signedApplicationGroups()` | none | Swift only (R-235) |
| `Storage.configurationDirectory` | `storage::configuration_directory()` | different rules per port (R-235), SPEC § 5.3 |
| none | `storage::configuration_directory_from(home, platform_variable)` | Rust only; the injectable rule (R-235) |
| `InstalledShare.installDirectory(executableURL:)` | `installed_share::install_dir` | Relative paths in a baseless Swift URL join the process working directory read at the call; an empty reference names that directory (B-23). |
| `InstalledShare.mootaiExecutable(executableURL:)` | `installed_share::mootai_executable` | Rust adds `.exe` on Windows (§ 5.1; R-235) |
| `InstalledShare.shareDirectory(executableURL:)` | `installed_share::share_dir` | |
| `InstalledShare.modelsDirectory(executableURL:)` | `installed_share::models_dir` | |
| `InstalledShare.configuredModelsDirectory(configurationDirectory:)` | `installed_share::configured_models_dir` | |
| `InstalledShare.configuredModelDirectory(modelID:configurationDirectory:)` | `installed_share::configured_model_dir` | |
| `InstalledShare.modelSearchDirectories(modelID:configurationDirectory:executableURL:)` | `installed_share::model_search_dirs` | |
| `InstalledShare.currentExecutableURL` | `installed_share::current_executable()` | |
| `Logging.category(_:topic:)` | `logging::category` | |
| `Keychain.syncTierService(_:)` | `keychain::sync_tier_service` | |
| `Keychain.syncTierService("")` | `keychain::SYNC_TIER_SERVICE_PREFIX` | Swift has no stored prefix constant |
| `Settings` (struct, private init, `let` fields) | `settings::ProductSettings` (public fields, `Default`) | fields in § 4 |
| `Settings.load(configurationDirectory:)` | `settings::load` | |
| `Settings.seedDefaultsIfAbsent(defaultStatsStorePath:configurationDirectory:)` | `settings::seed_defaults_if_absent` | return values differ, below (R-235) |
| `Settings.writeValues(_:inSection:configurationDirectory:)` | `settings::write_values` | Swift `[String: Value]` (`Value: SettingValueConvertible`: `String`, `Bool`, `SettingValue`), Rust `&[(String, V)]` (`V: Clone + Into<SettingValue>`: `String`, `&str`, `bool`, `SettingValue`); a boolean is a JSON boolean in both |
| `Settings.SettingValue` | `settings::SettingValue` | Swift cases `.string` / `.bool`, Rust variants `String` / `Bool` |
| `Settings.SettingValueConvertible` | `Into<settings::SettingValue>` | Swift protocol; Rust `From` impls |
| `Settings.removeValues(_:fromSection:configurationDirectory:)` | `settings::remove_values` | |
| `Settings.writeNestedValues(_:configurationDirectory:)` | `settings::write_nested_values` | Swift `[(path: [String], value: String)]`, Rust `&[(&[&str], &str)]` |
| `Settings.WriteError` | `String` (the `Err` payload) | same reason strings apart from the platform detail after the colon (R-235), including the write-failure prefix for EACCES / ENOTDIR during path examination, SPEC § 5.6 B-19 |
| `Settings.defaultModelsReleaseCatalogURL` | `settings::DEFAULT_MODELS_RELEASE_CATALOG` | |
| `MootPaths.daemonStatsStoreDefault(dataDir:)` in `MootInstallerCore` (`apps/mootx01`) | `paths::daemon_stats_store_default` | the Swift twin lives outside this library |

### § 5.1: Port-only items

**Swift only:**

- `Storage.processHome` (the sandbox-aware home), `Storage.signedApplicationGroups`,
  `Storage.applicationSupportDirectory(homeDirectory:)` (R-235).
- `Settings.factExtractionCoreAIAsset`, `factExtractionCoreAITokenizer` and `factExtractionCoreAIPrecision`
  (`fact_extraction.coreai_asset`, `fact_extraction.coreai_tokenizer`, `fact_extraction.coreai_precision`; R-235).
- `Settings.WriteError` (R-235).
- `hasUnicodeScalarPrefix(_:_:)` (SPEC § 5.9). Rust has no twin: str::starts_with
  compares UTF-8 bytes, which gives the same answer for any prefix.

**Rust only:**

- `storage::UNIX_DATA_FOLDER` at run time within this library (Swift carries the
  constant for parity; LatticeLib's `NovelPoolSubmitter` reads the Swift constant on
  its non-Apple branch, outside this library).
- `storage::configuration_directory_from` and the non-sandbox `storage::process_home` (R-235).
- `keychain::SYNC_TIER_SERVICE_PREFIX` as a stored constant.
- The `paths` module (its Swift twin is `MootInstallerCore.MootPaths` in `apps/mootx01`).
- `ProductSettings.fact_extraction_onnx_asset` and `fact_extraction_tokenizer`
  (`fact_extraction.onnx_asset`, `.tokenizer`; R-235).
- The Windows branch of `installed_share::mootai_executable`, which answers
  `mootai.exe` (R-235); the Swift `mootaiExecutable` always answers `mootai`.

### § 5.2: Seeder return-value divergence

Intentional (R-235), one of the three value exceptions to SPEC § 4 I-10 (the others
are the platform detail in error reasons, B-19, and key order, B-20), and recorded as such
in `INSTALLER_INTERFACE.md`:

| Outcome | Swift `Bool` | Rust `std::io::Result<bool>` |
|---|---|---|
| key already present, nothing written | `true` | `Ok(true)` |
| file written | `true` | `Ok(false)` |
| existing file refused (B-14: unreadable under B-8a, empty, or a root or `daemon` value that is not an object), nothing written | `false` | `Err(e)` |
| write failed, including a link chain that loops or is still a link after 40 hops (the resolved file unchanged, no temporary file left; I-8, B-14, B-18, B-19) | `false` | `Err(e)` |

Swift `true` means present or written. Rust `Ok(true)` means present and
`Ok(false)` means written. Callers in both ports test only for failure.

### § 5.3: Behavioural divergences

The defects retained in SPEC § 10.1 (D-3, D-4, D-7, D-8, D-10 and D-14) were all
fixed on 2026-10-16, in both ports where applicable. The defects fixed in 3.0.0
(D-2, D-12, D-13) are removed from SPEC § 10.1 and recorded in the SPEC changelog.
The key order of written files also differs
(D-11; R-235), but key order is outside the contract and is listed in SPEC § 10.2, not as
a defect.

## § 6: Errors

**Swift:**

```swift
public enum MootProductIdentity {
    public struct Settings: Sendable {
        // ... (§ 2.10)
        public struct WriteError: Error, Equatable, Sendable, CustomStringConvertible {
            public let reason: String
            public init(_ reason: String)
            public var description: String { get }   // reason
        }
    }
}
```

Thrown by `writeValues`, `writeNestedValues` and `removeValues` (R-235). `seedDefaultsIfAbsent` returns
`false` instead of throwing, when the write fails and when it refuses an existing
`config.json` (SPEC § 5.5 B-14; nothing is written in either case). `load` never
fails.

**Rust:** `write_values`, `write_nested_values` and `remove_values` return `Err(String)` with the reason;
`seed_defaults_if_absent` returns `Err(std::io::Error)` when the write fails and
when it refuses an existing `config.json` (SPEC § 5.5 B-14); `load` never fails.

Reason strings, identical in both ports apart from the platform detail after the colon (SPEC § 5.6 B-19; R-235):
`config.json is unreadable`, `config.json is not a JSON object`,
`config.json <section> is not a JSON object`, `config.json <segments joined by .> is not a
JSON object` and `config.json key path must name a section and a key` (nested writer),
`config.json could not be encoded`,
`config.json could not be written: <platform detail>`. `config.json is
unreadable` is the reason for a file that fails the readability rule (SPEC § 5.4
B-8a) as well as for a read I/O failure. A path-examination failure, including
EACCES on an unsearchable directory or ENOTDIR on a path component, instead uses
`config.json could not be written: <platform detail>` in both ports. A missing file
or a dangling link is still a no-op for `removeValues` / `remove_values`.

## § 7: Conformance test entry points

Run from the repository root, always through make:

```
make test-one DIR=packages/libs/MootProductIdentity        # Swift
make test-one DIR=packages/libs/MootProductIdentity/rust   # Rust
make test-one DIR=packages/libs/MootProductIdentity GROUP=integration
make test-one DIR=packages/libs/MootProductIdentity/rust GROUP=integration
```

Tests, by SPEC § 7 requirement:

| Requirement | Swift | Rust |
|---|---|---|
| C-1 fixture parity | `constantsMatchTheSharedFixture`, `everyFixtureLeafIsAConstant`; list completeness (I-4): `everyDeclaredConstantIsListedAndEveryListedNameIsDeclared`, `parityListScanReportsEachGap` | `every_constant_matches_its_fixture_leaf_and_every_leaf_is_mirrored`; list completeness (I-4): `every_declared_constant_is_listed_and_every_listed_name_is_declared`, `parity_list_scan_reports_each_gap` |
| I-5 Keychain literal pins | `keychainStringsArePinnedToTheirLiterals` | `keychain_strings_are_pinned_to_their_literals` |
| C-2 configuration directory | `applicationSupportDirectoryIsSpelledFromTheFolder`, `processHomeFollowsTheSandboxFact`, `settingsResolvesUnderConfigurationDirectory` | `configuration_directory_follows_the_platform_rule`, `settings_resolves_under_configuration_directory` |
| C-3 normalisation (shared rules, SPEC § 7; three tests per port) | `everyValueIsNormalisedUnderARoot`, `normalisationRuleRejectsEachBrokenForm`, `everyReverseDomainFixtureValueIsHyphenFree` | `every_value_is_normalised_under_a_root`, `normalisation_rule_rejects_each_broken_form`, `every_reverse_domain_fixture_value_is_hyphen_free` |
| C-4 spelled once | No test; checked on added lines in change review (`moot-review-rules`, rule 4) | No test; checked on added lines in change review (`moot-review-rules`, rule 4) |
| C-5 logging category | `loggingCategoryIsModuleOrModuleDotTopic` | `logging_category_is_module_or_module_dot_topic` |
| C-6 settings and the readability rule (B-8a) | `Tests/Integration/MootProductIdentityIntegrationTests/SettingsTests.swift` (69 integration tests), `SettingsTests+WriteValuesBoolean.swift` (1 integration test), `SettingsCoreAIPrecisionTests.swift` (1 integration test, four rows) and `ConfigJSONTextTests.swift` (4 unit tests) | `rust/tests/integration/settings_tests.rs` (94 integration tests), `rust/tests/integration/write_values_boolean_tests.rs` (1 integration test), the 7 unit tests in `rust/src/settings/settings_tests.rs` and the 4 in `rust/src/config_json_tests.rs` |
| C-7 installed share | `InstalledShareTests.swift` (8 unit tests) and `Tests/Integration/MootProductIdentityIntegrationTests/InstalledShareIntegrationTests.swift` (5 integration tests). Five of the 13 are Swift-only URL tests (SPEC C-7; R-235 item 4) | `rust/tests/installed_share_tests.rs` (5 unit tests on macOS) and `rust/tests/integration/installed_share_tests.rs` (5 integration tests on macOS); 11 declarations total, including one Windows-only |
| C-9 writes through `config.json` links, kept mode, failed writes (B-18, B-19) | the Swift V1-V18 test names listed in SPEC C-9 | the Rust V1-V18 test names listed in SPEC C-9 |

On macOS Swift has 25 unit tests (9 identity, 4 readability, 8 installed-share, 1 parity-list, 2 nested-writer, 1 scalar-prefix) and 81 integration tests (70 settings, 1 coreai-precision, 5 installed-share, 4 nested-writer, 1 parity-list), 106 total. Rust has 24 unit tests (11 library, 7 fixture parity, 1 parity-list, 5 installed-share) and 105 integration tests (95 settings, 5 installed-share, 4 nested-writer, 1 parity-list), 129 total. The
Windows-only installed-share declaration is not part of that macOS count.

## § 8: Examples

```swift
import MootProductIdentity
import os

let log = Logger(subsystem: MootProductIdentity.Logging.subsystem,
                 category: MootProductIdentity.Logging.category("CorpusKit", topic: "Import"))
let settings = MootProductIdentity.Settings.load()
let batch = settings.dutyFactExtractionBatch   // 16 unless config.json sets a positive integer
```

```rust
use moot_product_identity::{settings, storage};

fn pin_release_catalog() -> Result<(), String> {
    let dir = storage::configuration_directory();
    let s = settings::load(&dir);
    settings::write_values(&dir, "models", &[("release_catalog".into(), s.models_release_catalog.clone())])?;
    Ok(())
}
```
