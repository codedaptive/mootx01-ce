---
title: MootProductIdentity Specification
version: 7.0.2
status: active
date: 2026-12-24
description: Behavioural contract of MootProductIdentity, the foundation library that spells the product's identity strings once and owns the shared config.json settings reader, seeder, writer and remover and the installed-share resolver, in Swift and Rust.
spec_type: kit
package: MootProductIdentity
languages: [swift, rust]
authors: MOOTx01 maintainers
relates_to:
  - docs/reference/MOOTPRODUCTIDENTITY_INTERFACE.md   # the API surface this spec contracts
  - docs/reference/INSTALLER_INTERFACE.md             # the install routine that calls the seeder; MootPaths
  - docs/reference/GENIUSLOCUSKIT_SPEC.md             # § ESTATE_CATALOG, § DUTY_LIFECYCLE consume Storage and Settings
  - docs/reference/MODELRUNTIMEKIT_SPEC.md            # § The model worker program, mootai: the child the mootai.* keys limit
  - docs/decisions/DECISION_INSTALL_TAKEOVER_2026-09-08.md   # the configuration directory's home
---

# MootProductIdentity Specification

This document carries the kit's documentation version: one number shared by
this SPEC and the companion INTERFACE, which change together. The package
manifests do not carry it: the crate manifest has its own version and
`Package.swift` has none.

Source of truth:

- Swift: `packages/libs/MootProductIdentity/Sources/MootProductIdentity/MootProductIdentity.swift`, the `MootProductIdentity+*.swift` extensions and the `ConfigJSONText*.swift` files beside it
- Rust: `packages/libs/MootProductIdentity/rust/src/lib.rs` and the modules it declares (`storage`, `logging`, `services`, `keychain`, `apple`, `preferences`, `queues`, `settings`, `paths`, `installed_share`, `config_json`, each a `rust/src/<module>.rs` with its folder `rust/src/<module>/`) (crate `moot-product-identity`, lib `moot_product_identity`)
- Fixture: `packages/libs/MootProductIdentity/Fixtures/product_identity.json`
- Tests: `packages/libs/MootProductIdentity/Tests/MootProductIdentityTests/*.swift`,
  `packages/libs/MootProductIdentity/Tests/Integration/MootProductIdentityIntegrationTests/*.swift`,
  `packages/libs/MootProductIdentity/Tests/Support/MootProductIdentityTestSupport/*.swift`,
  `packages/libs/MootProductIdentity/rust/tests/*.rs`,
  `packages/libs/MootProductIdentity/rust/tests/integration/*.rs`, and the unit tests in `rust/src/settings/settings_tests.rs` and `rust/src/config_json_tests.rs`

Live line references in this document are anchored to those files as of
2026-10-23. Historical line references in earlier changelog entries are excluded
from that anchor date.

## § 1: What this package is

MootProductIdentity is the one place the product says who it is. Every string
that names the product on disk, in logs, to launchd, to the Keychain or to the
operating system is defined here, and no other package spells those strings
itself. Two roots are typed out by hand; every other identifier is a root plus
a suffix.

The library also owns four small behaviours every surface shares:

- the product settings file `<configuration directory>/config.json`: a reader,
  a seeder, a writer and a key remover;
- the configuration directory rule for each port;
- the installed `share/` resolver that model lookups and the install routine use,
  and the `mootai` executable beside the product's executables;
- the Unicode-scalar prefix test its importers' path checks share.

This package is a **Lib**: pure values and functions, no managed state, no
lifecycle. The only side effects are the three `config.json` writers (§ 5.6,
§ 5.7) and the reads of the process environment, the signed entitlements and
the file system named in § 5.3 and § 5.8.

## § 2: Scope

This specification defines:

- the two roots and what each covers (§ 4 I-1);
- the normalisation rule every identifier obeys (§ 4 I-2);
- the spelled-once rule and how it is enforced (§ 4 I-3);
- fixture parity between the fixture and both ports (§ 4 I-4);
- the stability of vendor-root Keychain services (§ 4 I-5);
- the configuration directory rule in each port (§ 5.3);
- `config.json` reader semantics: every key, its default, its port coverage (§ 5.4);
- the seeder, the writer and the remover (§ 5.5 to § 5.7);
- installed-share resolution (§ 5.8);
- the Unicode-scalar prefix test its importers' path checks share (§ 5.9);
- conformance requirements (§ 7) and the known divergences between the ports (§ 10).

This specification does NOT define:

- API signatures: those live in `MOOTPRODUCTIDENTITY_INTERFACE.md`.
- What each consumer does with a value (the estate catalog's layout, duty
  scheduling, Keychain custody, model selection): see the consumer's own SPEC.
- The install routine's sequence: see `INSTALLER_INTERFACE.md` § Install routine
  and required models.
- The Swift computed stats-store default `MootPaths.daemonStatsStoreDefault`,
  which lives in `apps/mootx01` (`MootInstallerCore`): see `INSTALLER_INTERFACE.md`.

## § 3: Position in the kit family

```
            (Foundation, CoreFoundation, Security)   (serde_json)
                              │                            │
                     MootProductIdentity (Swift)   moot-product-identity (Rust)
                              │                            │
       kits, libs, apps and tools in both ports read identity and settings from here
```

**Depends on:** Swift: Foundation, CoreFoundation, and Security on macOS
(`SecTaskCopyValueForEntitlement`). No package dependencies. Platforms macOS 27
and iOS 27. Rust: `serde_json` with the `float_roundtrip` feature, declared
directly rather than inherited from the workspace because a crate outside the
workspace builds this one through a path. The crate does not ask for
`preserve_order`, but it arrives through Cargo feature unification in any build
that also compiles a crate enabling it: GeniusLocusKit's kit and migrations
crates and QueueKit enable it, so every shipped binary that writes `config.json`
(the `mootx01` CLI, moot-mgr) carries it. It changes the key order the writers,
the remover and the seeder produce (B-20, § 10.2 D-11).

**Consumed by:** Swift: AriaMcpKit, ConvergenceKit, CorpusKit,
FactExtractionKit, GeniusLocusKit, LocusKit, PersistenceKit, SynapseKit,
VaultKit, ContextDistillLib, LatticeLib, ObserverSink, the Apple packages, the
`mootx01` CLI, moot-mgr, the app and setup targets, and the estate-surgery tool.
Rust: aria-mcp-server, moot-mgr, mootx01, AriaMcpKit, CorpusKit providers,
GeniusLocusKit (kit and migrations), ContextDistillLib, LatticeLib.

Because it has no in-repo dependencies, any package can import it without
inverting the layering. A change to a value or a signature here reaches every
consumer.

## § 4: Invariants

**I-1: Two roots, two meanings.**

| Root | Value | Covers |
|---|---|---|
| product root | `com.mootx01` | What the product names for itself and controls outright: its configuration folder (`com.mootx01.ce`), its log subsystem, its launchd labels, the Keychain items it mints for its own state (`com.mootx01.estate.identity`), its preference keys, and its thread and queue labels. |
| vendor root | `com.codedaptive.mootx01` | What Apple ties to the signing identity and the developer account: bundle identifiers, the app group (`group.com.codedaptive.mootx01`), the shared Keychain access group, the Spotlight domain, background task identifiers, the share extension's error domain, the bundle-form daemon provider's launch agent label, and the Keychain services registered before the product root existed. |

These two strings are the only identifiers typed out by hand in the Swift
port; every other identifier is composed as `<root>.<suffix>` (Swift
`product(_:)` and `vendor(_:)`, `MootProductIdentity.swift:45`, `:48`). The
Rust port spells each value in full and the fixture pins it (I-4).

**I-2: Normalisation.** Every identifier is dot-separated and is either a root
or starts with `<root>.`, optionally behind the `group.` prefix the app group
carries. Identifiers are lowercase, except the preference keys
(`com.mootx01.gateway.hasCompletedOnboarding` and its siblings), which keep the
camel-case suffixes existing preferences are stored under. The hyphen rule covers
reverse-domain identifiers only: a value that equals a root, or starts with
`<root>.`, optionally behind `group.`. In those, a hyphen appears only inside a
suffix that Apple, or an existing Keychain item, already carries. The vendor-root
Keychain services (`keychain.*`) are existing Keychain items held stable by I-5,
so the rule accepts their hyphens. The Swift and Rust tests named in C-3 enforce
the rule. Four groups are not reverse-domain identifiers, so they are exempt from
the root rule and from the hyphen rule; their values keep their hyphens:

- the on-disk names other than `applicationSupportFolder` and `latticeFolder`
  (`estatecatalog.json`, `databases`, `default`, `estate.sqlite`,
  `community-daemon`, `identity`, `mootx01`): lowercase file and folder names without `/`;
- the Bonjour service types `_mootx01._tcp` and `_mootx01-fed._tcp`;
- the URL scheme `mootx01`;
- the default model release catalog URL, which must be a release-asset URL on
  `https://github.com/codedaptive/mootx01-ce/releases/download/`.

**I-3: Spelled once.** No Swift or Rust source under `apps/`, `packages/` or `tools/`, outside this library (`packages/libs/MootProductIdentity/`), may contain a string literal starting with `"com.mootx01`, `"com.codedaptive.mootx01` or `"group.com.codedaptive.mootx01`. Exempt are test, UITests and build-output directories (`Tests`, `UITests`, `.build`; Rust also `tests`, `target` and `cargo-target`), the `CustodyProof` and `U3SignedHost` proof rigs, and comment lines. The exact OSLog subsystem literal `"com.mootx01.kit"`, quotes included, which `Logger(subsystem:)` calls may spell, is exempt wherever it occurs: the subsystem is a logging namespace, not an identity value. A longer literal that starts with it (`"com.mootx01.kit.x"`, `"com.mootx01.kitchen"`) is still a violation, and so is any other root literal on the same line. Non-source files that Apple reads as literals (`project.yml`, the entitlements) carry the values too; the `Apple` namespace mirrors them so code refers to them by name, and the fixture pins the mirror. The rule is checked on the diff's added lines in change review (`moot-review-rules`, rule 4).

**I-4: Fixture parity, both directions, both ports.** Every identity constant
of each port equals the value at its path in
`Fixtures/product_identity.json`, and every leaf of the fixture is matched by a
constant in each port. A value therefore changes in the fixture, the Swift
port and the Rust port together; either port's parity test fails until all
three agree. A new public constant is added to its port's parity list and the
fixture in the same change. The requirement that every constant appears in its port's fixture-parity list is checked by a test in each port, Swift `everyDeclaredConstantIsListedAndEveryListedNameIsDeclared` and Rust `every_declared_constant_is_listed_and_every_listed_name_is_declared`, in both directions: every public constant declared in any source file of the port is in the list, and every name in the list is declared. The fixture holds 57 leaves, including `storage.unixDataFolder`, which the
Rust port reads at run time (the Swift port carries it for parity; LatticeLib's
`NovelPoolSubmitter` reads the Swift constant on its non-Apple branch, outside this
library), and `keychain.syncTierServicePrefix`, which the Swift port pins through
`Keychain.syncTierService("")` because it has no stored constant for it.

**I-5: Vendor-root Keychain services never change.** The Keychain services and
access groups under the vendor root (`estateKeyService`, `sharedAccessGroup`,
`lanCredentialService`, `daemonAuthService`, `daemonProofService`,
`crossInstallCustodyProofService`, the three secret-sync services, the sync-tier
service prefix and access group, `estateSurgeryCloneRecipientService`) predate
the product root. Existing users' items are keyed by them. Renaming one would
orphan every existing item, so they keep the vendor root permanently, and no
normalisation or rename pass applies to them. Beside fixture parity, Swift
`keychainStringsArePinnedToTheirLiterals` and Rust
`keychain_strings_are_pinned_to_their_literals` pin the estate key service and shared
access group literals, since changing a constant and its fixture together would pass parity.

**I-6: No product environment value selects the configuration directory.** Only
markers the platform itself sets are read: `APP_SANDBOX_CONTAINER_ID` and the
process's signed app-group entitlement (Swift), `XDG_DATA_HOME`, `LOCALAPPDATA`,
`HOME` and `USERPROFILE` (Rust). No build flag selects it either.

**I-7: Settings never fail fatally.** A missing file, an unreadable file (B-8a,
which includes text that is not JSON), a root that is not an object, a missing
section, a missing key or a value of the wrong type yields the default for that
key. The reader never throws, never logs and never returns an error.

**I-8: The writers and the seeder never discard what the operator wrote.** A
`config.json` that is unreadable (B-8a), or whose root, or whose target section,
is not a JSON object, is refused and left byte-for-byte unchanged. Every write
they make is atomic. A symbolic `config.json` is resolved first, one link at a time,
to at most 40 hops, and the write goes to the file the chain names; no link in the
chain is replaced, removed or retargeted. The resolved file keeps its permission bits.
A dangling link is completed: the file is created at the path the link names, and the
link stays. A directory at the resolved path, a chain that loops, and a chain still a
link after 40 hops are refused, and a failed write leaves the resolved file unchanged
(B-18 rules 1 to 5, B-19). The seeder
refuses the same files, and a `daemon` value that is not an object (§ 5.5); no writer
replaces an operator's root or value.

**I-9: App-bundle rule.** An executable at `<X>.app/Contents/MacOS/<exe>` belongs
to the directory that holds `<X>.app`, never to a directory inside the bundle.
Both ports follow the rule, although only the Swift product ships a bundle.

**I-10: Both ports agree.** For the same inputs both ports return the same
values. Where they do not, the difference is a defect recorded in § 10.1, not a
second contract; the intended behaviour is the one stated in § 5. Two groups of
difference are contract and are not defects (R-235). The first group is value
differences, three in all:

- the seeder's return value (B-15; INTERFACE § 5.2): the two ports report the
  same outcomes with different values on purpose;
- the platform detail in the writer's and the remover's error reasons (B-19;
  the INTERFACE `WriteError` row): the text after the colon is the platform's own
  error text; the fixed part of each reason is identical;
- the key order of the files the writers, the remover and the seeder produce
  (B-20; § 10.2 D-11): only the JSON value is the contract, and key order differs
  between the ports and between Rust builds.

The second group is platform-bound behaviour, which follows each port's own
platform:

- the configuration directory (B-3 to B-6; INTERFACE § 2.2 and § 3.2),
  including the process home that Swift reads through its sandbox rule and Rust
  through `HOME` / `USERPROFILE` (B-5, B-6);
- the Apple-only helpers `signedApplicationGroups()` and
  `applicationSupportDirectory(homeDirectory:)` (INTERFACE § 2.2), which the Rust
  port does not have;
- the Windows `mootai.exe` branch of the mootai executable, which the Rust port
  alone has (B-28; INTERFACE § 2.3);
- the extraction-engine keys of B-11: Swift reads `fact_extraction.coreai_asset`,
  `.coreai_tokenizer` and `.coreai_precision`, Rust reads `fact_extraction.onnx_asset` and
  `.tokenizer`; neither port reads `fact_extraction.gguf` (ADR 0078); and each
  port leaves the other's keys, and that one, in the file
  untouched.

## § 5: Behavioural contracts

### § 5.1: Identity values

**B-1:** Every identity value is a compile-time constant (Swift `static let`,
Rust `pub const`) except the sync-tier service, which is a function of the
tier's raw value: `<vendor root>.sync-tier.<tier>`. The values are listed in
full in the INTERFACE.

**B-2:** `Logging.subsystem` is `com.mootx01.kit`, the one OSLog subsystem for
the whole product. `Logging.category(module, topic)` returns `module` when no
topic is given or the topic is empty, otherwise `module.topic`. The empty topic
returns `module` in both ports.

### § 5.2: Storage names

**B-3:** The configuration folder is `com.mootx01.ce` under Application Support
(Swift) and under `%LOCALAPPDATA%` (Rust on Windows; R-235). No code creates or reads an
Enterprise folder: Swift composes `applicationSupportFolder` as `product("ce")`
(`MootProductIdentity+Storage.swift:17`), Rust spells the literal `"com.mootx01.ce"`
(`storage.rs:5`; the Rust port has no `product()` helper, I-1), nothing composes
`com.mootx01.ee`,
and an Enterprise build uses `com.mootx01.ce` like any other. Whether an
Enterprise install should take a sibling folder is open (§ 9). The code comments
state no sibling folder; the comments that stated one were defects, corrected under
D-10 (§ 10.1). The lattice novel-token
pool is a machine-wide folder beside it, `com.mootx01.lattice`. Inside the
configuration directory: the catalog file `estatecatalog.json`, the first-run
database folder `databases`, the primary estate's name `default`, the estate
database file `estate.sqlite`, the community daemon's sidecar folder
`community-daemon`, and the per-user folder `identity`, which holds the federation
identity key files (R-219 item 2).

**B-4:** On every Unix target the Rust port's configuration folder is
`mootx01`, the program name, under `${XDG_DATA_HOME:-~/.local/share}`. The Swift
`Storage.configurationDirectory` never uses it (R-235); LatticeLib's
`NovelPoolSubmitter` reads the Swift constant on its non-Apple branch, outside this
library.

### § 5.3: Configuration directory

**B-5 (Swift; R-235):** `Storage.configurationDirectory` is
`applicationSupportDirectory(homeDirectory: processHome())`, that is
`<home>/Library/Application Support/com.mootx01.ce`, standardised. The home
is a fact about the running process, per
`docs/decisions/DECISION_INSTALL_TAKEOVER_2026-09-08.md`. `processHome`
returns one of three homes:

1. **Unsandboxed** (`APP_SANDBOX_CONTAINER_ID` absent from the environment: the
   CLI, its resident, moot-mgr, the direct Developer ID provider shell): the
   process's own home directory, which for an unsandboxed process is the user's
   home. The CLI family shares one catalog under `~/Library`.
2. **Sandboxed with the product's app group** (the first signed entitlement
   group whose string ends with `group.com.codedaptive.mootx01`, and the system
   resolves a container for it): that group container, standardised. The app
   and its nested daemon helper share one catalog there. The group string is
   the one the signature expanded with the team prefix; it is never composed
   from a constant.
3. **Sandboxed without the group, or with a group the system cannot resolve:**
   the process's own container, which is what `NSHomeDirectory()` returns inside
   a sandbox.

`signedApplicationGroups()` reads `com.apple.security.application-groups` from
the process's own signed entitlements on macOS. It returns an empty list for an
unsigned or unentitled process, and always on iOS, where the default reader
returns `[]` (`MootProductIdentity+Storage.swift:114-117`).

Case 2 needs both conditions: `APP_SANDBOX_CONTAINER_ID` present in the
environment (`MootProductIdentity+Storage.swift:93`) and a matching entitled group. On
iOS the group-container case therefore depends on that environment marker as
well as on a caller passing the groups in, since the default reader supplies
none. This spec makes no claim about which environment markers iOS sets.

The two families never share a directory. Moving an install between them is
the takeover the decision records.

**B-6 (Rust; R-235):** `storage::configuration_directory()` is
`configuration_directory_from(process_home(), <platform variable>)`, where the
platform variable reader treats an empty value as unset:

- Unix (Linux in production; macOS developer runs follow the same rule):
  `${XDG_DATA_HOME}/mootx01`, or `<home>/.local/share/mootx01` when
  `XDG_DATA_HOME` is unset or empty.
- Windows: `%LOCALAPPDATA%\com.mootx01.ce`, or `<home>\AppData\Local\com.mootx01.ce`
  when `LOCALAPPDATA` is unset or empty.

`process_home()` is `HOME` on Unix and `USERPROFILE` on Windows, or `.` when the
variable is unset. The Rust port never runs sandboxed. The Rust product never
shares a directory with the Swift product.

**B-7:** The configuration directory is fixed for the life of an install. No
process passes, stores or moves it.

### § 5.4: config.json reader

**B-8:** The reader loads `<configuration directory>/config.json` and returns a
settings value with one field per key below. Unknown keys are ignored. The
reader is pure apart from the one file read; it never writes.

**B-8a: Readable text.** Before any key is read, the bytes of `config.json` pass
one rule. Text that fails it is unreadable. The rule is the shipped
FactExtractionKit well-formedness check for `config.json` (`FactJSONKeys.wellFormed`
and `hasDuplicate` in Swift, `json_is_well_formed` and `json_has_duplicate_keys`
in Rust), ported into this library in both ports with the same verdicts. Text is
unreadable when it:

- is not valid UTF-8, or begins with a byte-order mark (`EF BB BF`);
- contains a byte below `0x20` other than tab, LF and CR. UTF-16 text is refused
  this way, because its ASCII characters are followed by `0x00` bytes;
- has a comma, followed only by whitespace, before a closing `}` or `]`;
- nests more than 64 containers deep, the root counted as one;
- contains a number outside the shipped bounds: more than 17 significant digits,
  more than 24 digit characters, an exponent of magnitude above 300, an exponent
  written in more than 4 characters (sign included), or, with an exponent, more
  than 17 digit characters. `1e400` is refused, and so is a zero written with an
  exponent (`0e1`);
- does not parse as JSON. Empty and whitespace-only text do not parse, so both are
  unreadable. Any JSON value parses, so the rule is about the text, not its shape;
- repeats a key within one object, at any depth. Keys are compared after
  unescaping.

So `[1]` is readable, and `{"a":1,"a":2}` is not. The shipped vectors are pinned
verbatim in both ports (§ 7 C-6). An unreadable file reads as defaults for every
key (B-12) in every consumer of `load`. The seeder refuses it (B-14), and the
writer and the remover refuse it (B-19, B-22).

**B-9: String keys.** A string key whose value is absent, not a string, or the
empty string reads as absent (`nil` / `None`). An empty string is treated the
same as absent so that a manually cleared value cannot produce an empty path
downstream. `models.release_catalog` reads as its default URL instead of absent.

**B-10: Integer keys.** An integer key reads as its default unless the value is
a JSON integer greater than zero that fits the platform integer. A JSON boolean,
a string, a float, zero, a negative number, or a value out of range keeps the
default. A float is any JSON number literal written with a fraction or an
exponent (`16.5`, `16.0`, `1e3`, `1E3`, `1e0`). Both ports reject a float,
including a whole-valued one such as `16.0` or `1e3`.

**B-11: Keys, defaults and port coverage.**

| JSON key | Kind | Default | Swift | Rust |
|---|---|---|---|---|
| `daemon.stats_store` | string | absent | yes | yes |
| `fact_extraction.coreai_asset` | string | absent | yes | ignored (R-235) |
| `fact_extraction.coreai_tokenizer` | string | absent | yes | ignored (R-235) |
| `fact_extraction.coreai_precision` | string | absent | yes | ignored (R-235) |
| `fact_extraction.model_version` | string | absent | yes | yes |
| `fact_extraction.native_package` | string | absent | yes | yes |
| `fact_extraction.onnx_asset` | string | absent | ignored | yes |
| `fact_extraction.gguf` | string | absent | ignored (R-235) | ignored (ADR 0078) |
| `fact_extraction.tokenizer` | string | absent | ignored (R-235) | yes |
| `context_distill.reference_expansion_max_bytes` | integer | 8388608 | yes | yes |
| `context_distill.reference_expansion_max_ratio` | integer | 64 | yes | yes |
| `duties.fact_extraction_batch` | integer | 16 | yes | yes |
| `duties.subject_backfill_batch` | integer | 32 | yes | yes |
| `duties.fact_source_lease_seconds` | integer | 120 | yes | yes |
| `duties.fact_extraction_cadence_seconds` | integer | 3600 | yes | yes |
| `duties.anomaly_sweep_chests` | integer | 8 | yes | yes |
| `duties.chest_rebin_batch` | integer | 1 | yes | yes |
| `mootai.idle_seconds` | integer | 120 | yes | yes |
| `mootai.maximum_requests` | integer | 256 | yes | yes |
| `signal_log` | string | absent | yes | yes |
| `signal_log_run` | string | absent | yes | yes |
| `models.release_catalog` | string | `https://github.com/codedaptive/mootx01-ce/releases/download/models-catalog/catalog.json` | yes | yes |

"Ignored" means the port does not read the key; it stays in the file untouched.
The port-only keys cover CoreAI assets on Apple platforms, GGUF model and
tokenizer paths read by Rust (R-235).

**B-11a: The mootai child's limits.** The `mootai` object holds the limits of
the mootai child, the model worker program described in
`MODELRUNTIMEKIT_SPEC.md` § "The model worker program, mootai". This library is
where their defaults are stated. `mootai.idle_seconds` is the number of seconds
with nothing in flight before the child exits; `mootai.maximum_requests` is the
number of answers after which the child is recycled. Both follow B-10. No
setting bounds a model load: a load ends on its answer or its child's exit
(`MODELRUNTIMEKIT_SPEC.md`; ADR 0056). `mootai.load_timeout_seconds` is not a
key, so a file that carries it reads it as an unknown key.

**B-12:** A missing file, an unreadable file (B-8a), and a root that is not an
object all read exactly as `{}`: every key at its default. `load` reads `config.json` through the link as the kernel
does, so a chain the kernel refuses to read through reads as missing and `load`
returns defaults.

### § 5.5: Seeder

**B-13:** `seedDefaultsIfAbsent` / `seed_defaults_if_absent` writes
`daemon.stats_store = <default path>` into `config.json` only when the reader
would return it absent (missing, not a string, or empty). When the key is
present it writes nothing. A second call is therefore a no-op, and an operator's
value is never replaced. The refusals of B-14 are checked before this test, so an
unreadable file is refused even when it already holds the key.

**B-14:** When it writes, the seeder preserves every other key of an existing
object root, and it creates the configuration directory when missing. A missing
file is created holding `{"daemon":{"stats_store":<default path>}}`. An existing
object root gets a `daemon` object when it has none, and a `stats_store` key when
its `daemon` object has none; every other key is kept.

The seeder refuses an existing file, leaves it byte-for-byte unchanged, and reports
failure (B-15), when:

- the file is unreadable under B-8a, which includes an empty or whitespace-only
  file and a file that cannot be read (an I/O error);
- the file is readable, but its root is not a JSON object (for example `[1,2]`,
  `"text"`, `42` or `null`);
- its root is an object whose `daemon` value is present and is not an object (for
  example `5`, `"s"` or `[1]`).

Nothing the operator wrote is replaced. The seeder writes atomically, as the writers do (I-8, B-18): a failed write leaves an existing file unchanged and no temporary file behind.

**B-15: Return value.** The two ports report the outcome differently. The
difference is intentional (R-235) and recorded in `INSTALLER_INTERFACE.md`:

| Outcome | Swift `Bool` | Rust `io::Result<bool>` |
|---|---|---|
| key already present, nothing written | `true` | `Ok(true)` |
| file written | `true` | `Ok(false)` |
| existing file refused (B-14), nothing written | `false` | `Err(e)` |
| write failed, or the link chain could not be resolved (the resolved file unchanged, no temporary file left; I-8, B-18, B-19) | `false` | `Err(e)` |

Callers test only for failure (Swift `false`, Rust `Err`) and print a non-fatal
warning; the "already present" versus "written" distinction is not used. A
refusal is therefore a warning at install (B-16).

**B-16: Callers.** The install routine (Swift `InstallConvergence`, Rust
`commands::install_convergence`) runs the seeder as its first step. Both
`mootx01 install` and `mootx01 upgrade` run that routine
(`apps/mootx01/Sources/mootx01/Commands/UpgradeCommand.swift:747` and `:3254` for the Swift
upgrade path; Rust `commands/upgrade.rs` calls `install_convergence::run`), so
the seeder runs on every install and every upgrade. The seeded value comes from
the computed stats-store default `<configuration directory>/moot-mgr/stats.sqlite`
(Swift `MootPaths.daemonStatsStoreDefault`, Rust
`paths::daemon_stats_store_default`).

A refusal (B-14) is a non-fatal warning there: each port prints a line beginning
`mootx01: warning: could not seed config.json`, and the install routine continues.
The daemon and moot-mgr then read the computed default, because an unreadable file
reads as defaults for every key (B-8a, B-12).

### § 5.6: Writer

**B-17:** `writeValues` / `write_values` merges every `key = value` pair
into the object at `section`, where each value is a string, written as a JSON string, or a boolean, written as
JSON `true` or `false`, and one write may mix both (`SettingValue`: Swift `.string` / `.bool` through
`SettingValueConvertible`, Rust `SettingValue::String` / `SettingValue::Bool` through `Into<SettingValue>`), preserving every other key in that section and
every other section, in one write. A missing file is treated as `{}`; a missing
section is created. The configuration directory is created when missing.

**B-17a: Nested write.** The nested writer sets string values at key paths below a
section, for a key inside an object inside a section (a `recall_compression` profile's
`ort_library`, ONNXRUNTIMELIB_SPEC § 7). A key path is a list of segments, each one key
taken whole (Swift `[String]`, Rust `&[&str]`), because a key such as a profile name may
hold a dot; a path names at least a section and a key. Every `(path, value)` pair given
is written in one write, by B-18, and every other key in the file is kept. A missing
parent object on a path is created. The last segment's value is set to the string,
whatever it held, as B-17 does. A path of fewer than two segments, or a parent that
exists and is not an object (`null` included), refuses the whole write and leaves the
file unchanged (B-19). The pairs are judged in the order given, each path from its
section down, and the first refusal met is the one named.

**B-18:** The write is atomic: the new content goes to a temporary sibling
which is then renamed over the file it replaces. Either every value is written or
the file is unchanged. No temporary file survives a refused or failed write. The
rule covers every write of `config.json` by the writer, the remover and the seeder
(B-13, B-17, B-21). The following rules add to it, in both ports:

1. **Symbolic links.** When `config.json` is a symbolic link, the chain is resolved
   before anything is read or written. Each link is followed in turn, one hop at a
   time; a relative destination is resolved against the directory that holds the link.
   At most 40 hops are followed; the 40-hop cap is the contract. The read and the write
   both name the file the chain ends at, and the write does not resolve again. No link
   in the chain is replaced, removed or retargeted. A loop, or a path that is still a
   link after 40 hops, is a failed write (B-19, `config.json could not be written: ...`):
   nothing is written or created, and no link in the chain changes. Each hop is
   examined before it is followed. Only a missing entry (`ENOENT`) ends the chain
   without a file; any other examination failure, including an unsearchable directory
   (`EACCES`) or a non-directory path component (`ENOTDIR`), is a failed write with
   the same B-19 reason. The seeder reports failure (B-15).
2. **Mode.** When the resolved file exists, the replacement has that file's permission
   bits (`mode & 0o777`) exactly, whatever the umask. A new file gets `0666 & ~umask`,
   which is `0644` under umask `022`.
3. **Replacement.** The temporary sibling is created exclusively in the directory of
   the resolved file, so the rename stays on one filesystem. Its permission bits are
   set to the mode from rule 2 before any content is written, so it is never more
   permissive than the final file. The content is written and synced, then renamed
   over the resolved file. An error after the temporary file exists removes it.
4. **Dangling link.** When the resolved file does not exist, the seeder and
   `writeValues` create it at the path the link names, and the link stays a link, now
   resolving. The directory of the resolved path is not created. If it is missing, the
   write fails (B-19, `config.json could not be written: ...`), the seeder reports
   failure (B-15), the link is unchanged, and no temporary file is left anywhere.
   `removeValues` on a dangling link is a no-op, as it is for a missing file. The
   readers read a dangling `config.json` as missing (B-12). The readability rule
   (B-8a) judges bytes, and a dangling link has none, so the writers treat it as a
   missing file at the path it names. The configuration directory itself is still
   created when missing (B-17).
5. A refused or failed write leaves the resolved file byte-for-byte unchanged, with no
   temporary file beside it. The refusals of B-14 and B-19 are judged on the resolved
   file's bytes. A directory at the resolved path is refused as unreadable (B-19), and
   no temporary file is created.

**B-19:** The writer refuses, leaving the file unchanged:

| Condition | Reason string (both ports; R-235) |
|---|---|
| the file exists but is unreadable under B-8a, cannot be read (an I/O error), or is a directory | `config.json is unreadable` |
| the file is readable JSON, but its root is not an object | `config.json is not a JSON object` |
| `section` exists and is not an object | `config.json <section> is not a JSON object` |
| a nested write's key path has fewer than two segments, so it names no key inside a section (B-17a) | `config.json key path must name a section and a key` |
| a parent on a nested write's key path exists and is not an object, `null` included (B-17a) | `config.json <the path's segments up to that parent, joined by .> is not a JSON object` |
| the new content cannot be encoded | `config.json could not be encoded` |
| the path cannot be examined (`EACCES` on a directory or `ENOTDIR` on a component included), the link chain loops, or it is still a link after 40 hops (B-18, rule 1) | `config.json could not be written: <platform detail>` |
| the directory or the file cannot be written | `config.json could not be written: <platform detail>` |

The path-examination and link-chain row is checked first, because the chain is resolved before anything is
read. Of the other rows, the unreadable row is checked first: a file that fails B-8a is
refused as unreadable before its root is examined. The two nested-write rows are judged
after the root, pair by pair in the order given (B-17a). The platform detail after the colon is the
platform's own error text and differs between the ports (R-235); the fixed part is identical. Swift throws
`Settings.WriteError(reason)`; Rust returns `Err(reason)`.

**B-20:** The JSON value the writer, the remover and the seeder leave in the file is
the contract; its exact text is not. All three write pretty-printed with `/` unescaped,
so a path reads as written. Key order is not part of the contract, and it differs
between the ports and between Rust builds (an intentional exception to I-10,
R-235; § 10.2 D-11):

- Swift's writer and remover write keys sorted.
- Rust key order follows the `serde_json` features unified into the build (§ 3).
  Shipped binaries (the `mootx01` CLI and moot-mgr) have `preserve_order`
  enabled through GeniusLocusKit (and QueueKit). There the writer and the seeder
  keep the existing file's key order and append new keys, and the remover
  swap-removes: `serde_json`'s `Map::remove` is `swap_remove` under
  `preserve_order`, so removing a key (`settings/remove_values.rs:32`) moves the section's last key
  into its slot, and dropping an emptied section (`settings/remove_values.rs:33`) moves the file's
  last top-level key into the section's slot. Removing `x` from
  `{"x":1,"y":2,"z":3}` leaves `{"z":3,"y":2}`.
- A build graph that compiles this crate without any member enabling
  `preserve_order` writes sorted keys from the writer, the remover and the
  seeder alike; this crate's standalone test build is one such graph.

`mootx01 models install` writes the `fact_extraction` package keys through the
writer. A refusal there fails the command: `mootx01 models install` exits non-zero
(Swift `ModelPackageInstaller.swift:569`, Rust `models.rs:580`). It is not a warning.

### § 5.7: Remover

**B-21:** `removeValues` / `remove_values` removes every listed key from the
object at `section` in one atomic write (B-18), preserving every other key. A
section left empty is removed. A missing file, a dangling link, a missing section, or a
section holding none of the keys is a no-op that writes nothing and creates nothing.
A path that cannot be examined is not missing: both ports refuse an unsearchable
directory (`EACCES`) or a non-directory path component (`ENOTDIR`) with the
write-failure reason of B-19.

**B-22:** The remover refuses on the same conditions and with the same reason
strings as the writer (B-19), except that it never creates the directory. In both
ports an unexaminable path (`EACCES` or `ENOTDIR`) fails with
`config.json could not be written: <platform detail>`; a missing file and a dangling
link remain no-ops (B-21).
GeniusLocusKit's preference-table migration (Swift `PreferenceTableMigration`,
Rust `preference_table_migration`), run by `mootx01 upgrade`, removes the
preferences it moved into the estate preferences table through it.

### § 5.8: Installed share

**B-23: Install directory.** The install directory is always absolute, in both
ports (R-215). A relative input names a path under the working directory. Rust
joins it to the working directory it reads at the call. Swift joins it to its
URL's base directory as Foundation resolves it; `URL(fileURLWithPath:)` records
the working directory when built, so a working-directory change before the call
leaves that URL on its old base. A relative path in a URL with no base instead
joins the process working directory read at the call, before link resolution or
lexical folding; an empty reference with no base names that directory (R-215).
An absolute input is unchanged, even in a URL with a base. For an existing
executable path, both ports resolve links before any `..` is folded, and keep
the canonical spelling: Swift
with `realpath`, given the joined path and not Foundation's folded one; Rust with
`canonicalize`. So `link/../x/mootx01`, where `link` is a symlink into a sibling
directory, answers the canonical `x` beside the link's target (R-215). On macOS
a `/tmp` path therefore answers `/private/tmp/...` in both ports. A launcher such
as `~/.local/bin/mootx01` answers the placed binary's directory, whether it is a
link to the placed binary (resolved as above) or a script that execs it (the
process then runs as the placed binary). A path that cannot be resolved (it does not exist) has its
`.` and `..` components folded lexically, from the joined path, so a `..` can
leave the working directory: a missing `../y/mootx01` answers the working
directory's parent joined to `y` (R-215). If the working directory cannot be
read, the answer is unspecified; neither port panics, and no test pins it
(R-215). Then I-9 applies: `<X>.app/Contents/MacOS/<exe>` answers the directory
holding `<X>.app`; any other executable answers its own directory.

**B-24: Share and models.** The installed share is
`<install directory>/../share/mootx01`; the installed models directory is
`<share>/models`, where the install routine places the required models. The
configured models directory is `<configuration directory>/models`, where
`mootx01 models install` places packages; one configured model is
`<configuration directory>/models/<model id>`.

**B-25: Search order.** The model directories searched for a model id are, in
order: the configured model directory, then `<installed models>/<model id>` when
an executable is known. The caller checks each for the files its runtime needs
and takes the first that has them; none means the model is missing. No
directory inside an app bundle is ever a candidate. Packages located by their
own settings keys do not use this resolver.

**B-26:** The current executable is the platform's answer (Swift
`Bundle.main.executableURL`, Rust `std::env::current_exe()`), or absent when the
platform cannot say.

**B-27:** All other installed-share functions are path arithmetic and touch
nothing. `install_dir` / `installDirectory` reads the file system only to
resolve links. Rust also reads the working directory at the call for a relative
input; Swift reads it at the call for a relative path in a URL with no base,
including an empty reference (R-215).

**B-28: The mootai executable.** The mootai executable is
`<install directory>/mootai`: an install places the model worker program beside
the product's executables. Because B-23 resolves an app-bundle executable to the
directory holding the bundle, the daemon provider bundle and the CLI resolve the
same mootai. On Windows the Rust port answers `<install directory>/mootai.exe`;
the Swift port has no Windows branch (R-235). The name is a binary name, not an
identity string, so it is spelled inline and is not a fixture leaf (I-4).

### § 5.9: Scalar prefix

`MootProductIdentity.hasUnicodeScalarPrefix(_ text:, _ prefix:)` is true when
the Unicode scalars of `prefix` are the first scalars of `text`, compared one by
one with no normalisation. `String.hasPrefix` compares Characters, so it misses
a prefix whose last scalar joins a following combining mark in `text`, such as
`~/` before `~/` + U+0301; path checks use this test instead. Rust has no twin:
`str::starts_with` compares UTF-8 bytes, which gives the same answer for any
prefix.

## § 6: Error model (conceptual)

| Category | Trigger | Recovery posture |
|---|---|---|
| settings read failure | missing or unreadable (B-8a) `config.json`, wrong-typed value | none needed: defaults apply (I-7); never surfaced |
| seed failure | the configuration directory or `config.json` cannot be written, or the seeder refuses an existing `config.json` (B-14) | surface a non-fatal warning; the daemon and moot-mgr fall back to the same computed default; an existing file the seeder refuses is left unchanged |
| write refused | the file is unreadable (B-8a), or its root or section is not an object | surface the reason to the operator and fail the command that called the writer (`mootx01 models install` exits non-zero, § 5.6); the file is unchanged, so the operator fixes it and retries |
| write failed | encoding or file-system failure, or a link chain that loops or is still a link after 40 hops (B-18 rule 1) | surface the reason; the resolved file and every link in the chain are unchanged (atomic write) |

There is no error enum. Swift has one error type, `Settings.WriteError`, carrying
the reason string; Rust uses `String` for the writer and remover and
`std::io::Error` for the seeder.

## § 7: Conformance requirements

**C-1: Fixture parity.** Swift `constantsMatchTheSharedFixture` and
`everyFixtureLeafIsAConstant`; Rust
`every_constant_matches_its_fixture_leaf_and_every_leaf_is_mirrored` check the
listed constants against the fixture and its leaves (I-4). Swift
`keychainStringsArePinnedToTheirLiterals` and Rust
`keychain_strings_are_pinned_to_their_literals` separately pin the two I-5 literals;
neither test accesses a Keychain. Swift `everyDeclaredConstantIsListedAndEveryListedNameIsDeclared`
(`FixtureParityListIntegrationTests.swift`) and Rust
`every_declared_constant_is_listed_and_every_listed_name_is_declared`
(`rust/tests/integration/fixture_parity_list.rs`) read every source file of their port and
check the parity list against the declared constants in both directions (I-4): a
public constant (Swift `public static let`, Rust `pub const`) missing from the
list fails, and so does a listed name that no source declares. Swift also accepts
a listed name declared as a `public static func`, which is how it pins
`keychain.syncTierServicePrefix`. The check matches constants by name, so the same
tests also fail when one name is declared as a public constant more than once in a
port. Swift `parityListScanReportsEachGap` and Rust
`parity_list_scan_reports_each_gap` run the same scan on fixed source vectors and
check that it reports each missing, extra and repeated name.

**C-2: Configuration directory.** Swift `applicationSupportDirectoryIsSpelledFromTheFolder`
and `processHomeFollowsTheSandboxFact` (all three homes, and that the expanded
entitlement string is what gets resolved); Rust
`configuration_directory_follows_the_platform_rule` (variable set and unset).
Both ports also run a seeded-path test, Swift
`settingsResolvesUnderConfigurationDirectory` and Rust
`settings_resolves_under_configuration_directory`: the production directory is
absolute and non-empty, and a default seeded into an injected directory reads
back nested under it. Those two tests already carry the label `C-2`, and this
number matches them.

**C-3: Normalisation.** Three twin pairs check the same rules in both ports.
Swift `everyValueIsNormalisedUnderARoot` (`MootProductIdentityTests.swift:195-202`)
and Rust `every_value_is_normalised_under_a_root` (`rust/tests/fixture_parity.rs:117-127`)
apply their helpers, Swift `normalisationViolations` (`MootProductIdentityTests.swift:13-61`)
and Rust `normalisation_violations` (`rust/tests/fixture_parity.rs:61-115`), to every
constant, the two roots included. The helpers return the broken rule names in this order:

| Rule | Shared check |
|---|---|
| `lowercase` | Every value is lowercase except the preference keys: queue labels, roots, release URLs, Bonjour types and storage names are included. |
| `releaseURL` | Each `settings.*` value starts with `https://github.com/codedaptive/mootx01-ce/releases/download/`. |
| `storageName` | Each on-disk name other than `applicationSupportFolder` and `latticeFolder` contains no `/`. |
| `rootNamedFolder` | Each of those two storage folders equals a root or starts with `<root>.`. |
| `bonjourType` | Each Bonjour type is `_W._tcp` or `_W-<suffix>._tcp`, with a non-empty suffix matching `[a-z0-9]+`. |
| `urlScheme` | The URL scheme equals `W`. |
| `rootContinuation` | Every other value, after a leading `group.` is stripped, equals a root or starts with `<root>.`, not merely a root's string prefix. |

Here `W` is the product root's last label, `mootx01`. The Bonjour and URL-scheme
forms record the tests' reading of I-2's literal values; they do not change I-2.
The two service types and the URL scheme each get their own applicable check.

Swift `normalisationRuleRejectsEachBrokenForm` (`MootProductIdentityTests.swift:204-224`)
and Rust `normalisation_rule_rejects_each_broken_form` (`rust/tests/fixture_parity.rs:129-147`)
use the same eleven vectors: seven broken forms each return exactly their named
rule, and four valid special forms return no violation. The broken forms cover an
uppercase queue label, a root prefix without its dot continuation, an unrooted
storage folder, a Bonjour type in URL-scheme form, a URL scheme in Bonjour form,
a storage name containing `/`, and a release URL on another host. The valid forms
are a camelCase preference key, a `group.` app group, the qualified federation
Bonjour type and the URL scheme.

The hyphen twins are unchanged: Swift `everyReverseDomainFixtureValueIsHyphenFree`
(`MootProductIdentityTests.swift:159-193`) and Rust
`every_reverse_domain_fixture_value_is_hyphen_free` (`rust/tests/fixture_parity.rs:149-170`)
walk every fixture leaf and fail on a hyphen in any value that equals a root or
starts with `<root>.`, after a leading `group.` is stripped. The stored vendor
Keychain identifiers under `keychain` are exempt: they equal the vendor root or
start with `<vendor root>.`.

**C-4: Spelled once.** No Swift or Rust source under `apps/`, `packages/` or `tools/`, outside this library (`packages/libs/MootProductIdentity/`), may contain a string literal starting with `"com.mootx01`, `"com.codedaptive.mootx01` or `"group.com.codedaptive.mootx01`. Exempt are test, UITests and build-output directories (`Tests`, `UITests`, `.build`; Rust also `tests`, `target` and `cargo-target`), the `CustodyProof` and `U3SignedHost` proof rigs, and comment lines. The exact OSLog subsystem literal `"com.mootx01.kit"`, quotes included, which `Logger(subsystem:)` calls may spell, is exempt wherever it occurs: the subsystem is a logging namespace, not an identity value. A longer literal that starts with it (`"com.mootx01.kit.x"`, `"com.mootx01.kitchen"`) is still a violation, and so is any other root literal on the same line. Non-source files that Apple reads as literals (`project.yml`, the entitlements) carry the values too; the `Apple` namespace mirrors them so code refers to them by name, and the fixture pins the mirror. The rule is checked on the diff's added lines in change review (`moot-review-rules`, rule 4). No test enforces I-3.

**C-5: Logging category.** Swift `loggingCategoryIsModuleOrModuleDotTopic` (no
topic, a topic, an empty topic, and the sync-tier service for tier `"2"`). Rust
`logging_category_is_module_or_module_dot_topic` (no topic, an empty topic, a topic, and
the sync-tier service). Both ports pin the sync-tier service for a non-empty tier to
`com.codedaptive.mootx01.sync-tier.2`: Swift in `loggingCategoryIsModuleOrModuleDotTopic`
and Rust in `logging_category_is_module_or_module_dot_topic` (R-235 item 4).

**C-6: Settings.** Swift `Tests/Integration/MootProductIdentityIntegrationTests/SettingsTests.swift` has 69 integration tests and
`ConfigJSONTextTests.swift` has 4. Rust `rust/tests/integration/settings_tests.rs` has 94 integration tests,
with 7 settings unit tests in `rust/src/settings/settings_tests.rs` and 4 readability tests in
`rust/src/config_json_tests.rs`. The settings files
are twins for: absent file, absent key, empty string, a set key, unknown keys,
seeding when absent, preserving a preset value, idempotent seeding, and the
seeder's refusals (B-14: unreadable files, empty files, readable non-object text,
and a `daemon` value that is not an object; the test names follow the paragraph).
The `fact_extraction` string keys are covered per port. The top-level
`signal_log` and `signal_log_run` keys are covered by five R-236 cases in each
port: a well-formed file, empty strings, absent keys (both `{}` and a file
containing only the unrelated `daemon.stats_store` key), non-string values and a
byte-order-marked file. The release catalog
default, the writer (merge, refusal, no temporary
left behind) and the remover (removal, empty section dropped, no-op
writes nothing, refusal) are covered in Swift `Tests/Integration/MootProductIdentityIntegrationTests/SettingsTests.swift` and in Rust
`rust/tests/integration/settings_tests.rs`. Both writer tests assert on the raw
bytes that `/` is written unescaped (B-20, R-235 item 4): Swift
`writeValues_mergesTheKeysInOneWriteAndRefusesAFileThatIsNotAnObject` asserts that
`"/a/b"` appears and `\/` never does, and Rust
`write_values_merges_the_keys_in_one_write_and_refuses_a_file_that_is_not_an_object`
in `rust/tests/integration/settings_tests.rs` makes the same assertion. The seeder's atomic write and its `/` handling are pinned by
Swift `seed_failedRewriteKeepsTheFileBytesAndLeavesNoTempSibling`,
`seed_writeIntoEmptyDirectoryLeavesOnlyConfigJSON` and `seed_writesThePathWithSlashesUnescaped`,
and by Rust `seed_leaves_config_untouched_when_directory_is_read_only`,
`seed_leaves_only_config_json_after_success` and
`seed_writes_the_path_with_slashes_unescaped`. The `mootai.*` keys are covered by the twins Swift
`mootaiLimits_readTheirKeysAndKeepTheDefaultsOtherwise` and Rust
`mootai_limits_read_their_keys_and_keep_the_defaults_otherwise`: the defaults,
a positive value read, zero and a boolean keeping the default, and a string
keeping the default. The float-literal rule of B-10 is covered by the twins
Swift `floatLiterals_keepTheDefaultForIntegerKeys` and Rust
`float_literals_keep_the_default_for_integer_keys`: the fractional `16.5` and
the whole-valued `7.0`, `1e3`, `30.0` and `1E3` across `duties.*`, `context_distill.*` and `mootai.*` keep their
defaults, and the integers `7` and `30` in the same file shape are read.

The seeder's unreadable-file cases are twins too (D-8, fixed 2026-10-16). An
existing `config.json` holding invalid UTF-8, a mode `0o000` file and a mode
`0o200` (write-only) file each makes the seeder return `false` (Swift) or `Err`
(Rust), and the file keeps its bytes. Both ports also assert that the two
permission-denied files keep their modes, `0o000` and `0o200`, after the seeder
runs. The mode assertion pins the kept mode; the byte comparison catches a
rewrite, since a writer also preserves an existing mode. Swift
`seed_leavesInvalidUTF8FileUntouched`, `seed_leavesPermissionDeniedFileUntouched`
and `seed_leavesWriteOnlyFileUntouched`; Rust `seed_leaves_invalid_utf8_file_untouched`,
`seed_leaves_permission_denied_file_untouched` and `seed_leaves_write_only_file_untouched`.
The `0o200` case isolates the read guard, because a write would succeed on that
file. The two mode cases are disabled (Swift) or skipped (Rust) when the process
is root, since POSIX mode bits do not bind root. Readable non-object text is
refused in both ports: Swift `seed_refusesReadableNonObjectText`, Rust
`seed_refuses_readable_non_object_text` (B-14). The exact reason each writer names
for U1, U2, the empty file, `[1,2]` and a non-object section is pinned in both ports
(B-19): Swift `writers_reportTheExactReasonForEachRefusedInput`, Rust
`writers_report_the_exact_reason_for_each_refused_input`. The readability rule (B-8a) is
pinned in both ports by its shipped vectors: Swift `ConfigJSONTextTests`
(`maximumNestingIs64`, `wellFormedTextIsWhatBothParsersReadAlike`,
`repeatedKeysAreRefusedAtAnyDepthAndAfterUnescaping`,
`readableNeedsWellFormedTextWithNoRepeatedKey`) and Rust `rust/src/config_json_tests.rs`
(`maximum_nesting_is_the_shipped_bound`, `well_formed_text_is_what_both_parsers_read_alike`,
`repeated_keys_are_refused_and_distinct_keys_are_not`,
`readable_is_well_formed_text_without_a_repeated_key`). The seven unreadable
vectors, U1 (byte-order mark) to U7 (nesting of 65), are run through `load`, `seed`,
`write` and `remove` in each port: Swift `unreadableConfig_loadsAsAllDefaults`,
`seed_refusesEveryUnreadableVectorAndLeavesItUntouched`,
`writeValues_refusesEveryUnreadableVectorAndLeavesItUntouched` and
`removeValues_refusesEveryUnreadableVectorAndLeavesItUntouched`; Rust
`load_reads_defaults_for_u1_bom` to `load_reads_defaults_for_u7_nesting_65`,
`seed_refuses_u1_bom` to `seed_refuses_u7_nesting_65`,
`write_values_refuses_u1_bom` to `write_values_refuses_u7_nesting_65` and
`remove_values_refuses_u1_bom` to `remove_values_refuses_u7_nesting_65`. The
`daemon` refusal is pinned by Swift `seed_refusesNonObjectDaemonValueAndKeepsTheFile`
and Rust `seed_refuses_a_daemon_value_that_is_not_an_object`; the additive cases by
Swift `seed_addsTheDefaultToAnObjectWithoutDaemonAndKeepsItsKeys` and
`seed_addsTheStatsStoreToADaemonObjectAndKeepsItsKeys`, and by Rust
`seed_keeps_other_keys_of_a_readable_object_without_stats_store` and
`seed_adds_stats_store_beside_other_daemon_keys`.

**C-7: Installed share.** Swift `InstalledShareTests.swift` (unit) and `Tests/Integration/MootProductIdentityIntegrationTests/InstalledShareIntegrationTests.swift` (integration), and Rust `rust/tests/installed_share_tests.rs` (unit) and `rust/tests/integration/installed_share_tests.rs` (integration): a link to the placed binary, an app-bundle
executable, an existing `/tmp` executable keeping its canonical spelling
(`anExistingTmpExecutablePreservesTheCanonicalPathString`;
`an_existing_literal_tmp_executable_preserves_the_canonical_install_directory`),
lexical folding of a missing path, the four relative-input tests of R-215 item 6
(a missing `bin/../<unique>/mootx01` against the working directory, a missing
`../<unique>/mootx01`, an existing `link/../x/mootx01` through a link into a
sibling directory, and a missing `/../<unique>/mootx01`), and the mootai executable
(B-28) resolved from the CLI and from the bundled daemon provider; Rust also
checks the bare `mootai` leaf off Windows and, under `cfg(windows)`,
`mootai.exe` (R-235). Swift alone has four tests of a `URL` that carries a base,
which Rust's `&Path` has no counterpart for, so they need no twin and no id
(R-235 item 4, first bullet): a missing absolute path in such a URL answers its
own directory, an existing one its canonical directory with links resolved before
`..`, a relative input against a base that is not a directory URL joins the
base's directory as Foundation resolves it, and an empty reference names the base
itself (R-215 items 1 to 3). A fifth Swift-only URL test,
`aMissingRelativeInputInAURLWithNoBaseFoldsAgainstTheWorkingDirectory`, checks
that a missing `bin/../<unique>/mootx01` in a baseless non-file URL joins the
working directory read at the call. Rust's `&Path` cannot express that URL form,
so it needs no twin (R-235 item 4, first bullet). On macOS Swift has 22 unit and 75 integration tests (97 total); Rust has 24 unit and 100 integration tests (124 total). The integration group contains the settings tests, the installed-share tests that create real files, and the two parity-list completeness tests that read the real source tree.

**C-8: Remaining test coverage gaps in this package:**

- the integer keys `duties.*` and `context_distill.*` with boolean and
  non-positive values (the float-literal case is covered for all three
  integer sections, whole-valued in each and fractional in `duties.*`, and for `mootai.*` the defaults, a
  positive value, zero, a boolean and a string are covered, C-6);
- Coverage of `fact_extraction.native_package` is no longer a gap: both ports pin a present path, an absent block and an empty string (R-235 item 4). Swift `factExtractionKeys_allPresent_returnValues`, `factExtractionKeys_absent_returnNil` and `factExtractionKeys_emptyString_treatedAsAbsent` in `Tests/Integration/MootProductIdentityIntegrationTests/SettingsTests.swift` are the twins of the rows of Rust `parse_settings_reads_fact_extraction_onnx_asset_and_ignores_gguf` (the present path, the absent block and the empty string) in `rust/src/settings/settings_tests.rs`;
- the reason of B-19 for a failed encode (`config.json could not be encoded`), which no
  test asserts; the failed-write prefix (`config.json could not be written:`) is asserted
  by V11 to V14, V17 and V18 in both ports (C-9), and the platform detail after it by none; the three
  refusal reasons are pinned exactly in both ports (C-6);
- the writer creating a missing configuration directory in Swift: Rust
  `the_release_catalog_key_reads_its_default_and_writes_through_the_writer` (in
  `rust/tests/integration/settings_tests.rs`) writes into a directory the test does not create and reads
  the value back, but no Swift `writeValues` test has the writer create a missing
  configuration directory, so the Swift `writeValues` twin is owed (R-14); the nested
  writer's Swift test `write_nested_values_missing_directory`
  (`WriteNestedValuesTests.swift`) does create one;
- the Rust platform reader treating an empty `XDG_DATA_HOME` or `LOCALAPPDATA`
  as unset;
- every Windows branch (`LOCALAPPDATA`, `USERPROFILE`, the Windows folder);
- the key order the writers, the remover and the seeder produce (B-20).

The hyphen rule of I-2 is not in the list above: it is covered by Swift
`everyReverseDomainFixtureValueIsHyphenFree` and Rust
`every_reverse_domain_fixture_value_is_hyphen_free` (C-3).

**C-9: Writes through `config.json` links, the kept mode, and failed writes (B-18, B-19).**
Each entry names the Swift test, then the Rust test, for one vector. Both ports run every vector.
V12 and V17 skip only as root: the Rust tests return early and the Swift tests are
guarded by `.enabled(if:)`, because POSIX permission checks do not bind root.

- Mode kept (B-18 rule 2): V1 `v1_regular0600_writeValuesWritesTheValueAndKeepsMode` /
  `v1_write_values_keeps_a_0600_mode_on_a_regular_file`; V2
  `v2_regular0640_writeValuesKeepsMode` / `v2_write_values_keeps_a_0640_mode_on_a_regular_file`;
  V3 `v3_regular0600_seederWritesTheDefaultAndKeepsMode` /
  `v3_seed_keeps_a_0600_mode_on_a_regular_file`; V4
  `v4_regular0600_removeValuesDropsTheKeyAndKeepsMode` /
  `v4_remove_values_keeps_a_0600_mode_on_a_regular_file`.
- Links resolved and written through (B-18 rule 1): V5
  `v5_absoluteLink_writeValuesWritesThroughTheLink` /
  `v5_write_values_through_an_absolute_link_writes_the_target`; V6
  `v6_relativeLink_writeValuesWritesThroughTheLink` /
  `v6_write_values_through_a_relative_link_writes_the_target`; V7
  `v7_linkChain_writeValuesWritesThroughEveryLink` /
  `v7_write_values_through_a_two_link_chain_keeps_every_link`; V8
  `v8_absoluteLink_seederWritesThroughTheLink` /
  `v8_seed_through_an_absolute_link_writes_the_target`; V9
  `v9_absoluteLink_removeValuesRemovesTheKeyThroughTheLink` /
  `v9_remove_values_through_an_absolute_link_edits_the_target`; V15, a chain of 33 links
  under the 40-hop cap, `v15_thirtyThreeLinkChain_writeValuesMergesIntoTheTarget`,
  `v15_thirtyThreeLinkChain_seederAddsTheStatsStoreToTheTarget`,
  `v15_thirtyThreeLinkChain_removeValuesRemovesTheKeyInTheTarget` /
  `v15_write_values_through_a_33_link_chain_keeps_the_target_keys_and_links`,
  `v15_seed_through_a_33_link_chain_keeps_the_target_keys_and_links`,
  `v15_remove_values_through_a_33_link_chain_keeps_the_target_keys_and_links`.
- Dangling link (B-18 rule 4): V10 `v10_danglingLink_writeValuesCreatesTheTargetAndKeepsTheLink`,
  `v10_danglingLink_seederCreatesTheTargetAndKeepsTheLink`,
  `v10_danglingLink_removeValuesIsANoOp` /
  `v10_dangling_link_write_and_seed_create_the_target_and_remove_is_a_noop`; V11
  `v11_danglingLinkIntoMissingDirectory_writeFailsAndLeavesTheLink` /
  `v11_dangling_link_into_a_missing_directory_fails_the_write`.
- Failed write through a link (B-18 rule 5, B-19): V12
  `v12_failedWriteThroughLink_keepsTheTargetBytesAndTheLink` /
  `v12_failed_write_through_a_link_leaves_target_and_link_unchanged`.
- Loops and chains past the cap (B-18 rule 1, B-19): V13
  `v13_twoLinkLoop_seederRefusesAndLeavesTheLinks`,
  `v13_twoLinkLoop_writeValuesFailsAndLeavesTheLinks`,
  `v13_twoLinkLoop_removeValuesFailsAndLeavesTheLinks` /
  `v13_seed_refuses_a_two_link_loop_and_keeps_the_links`,
  `v13_write_values_refuses_a_two_link_loop_and_keeps_the_links`,
  `v13_remove_values_refuses_a_two_link_loop_and_keeps_the_links`; V14
  `v14_fortyOneLinkChain_seederRefusesAndLeavesTheChain`,
  `v14_fortyOneLinkChain_writeValuesFailsAndLeavesTheChain`,
  `v14_fortyOneLinkChain_removeValuesFailsAndLeavesTheChain` /
  `v14_seed_refuses_a_41_link_chain_and_keeps_the_target_and_links`,
  `v14_write_values_refuses_a_41_link_chain_and_keeps_the_target_and_links`,
  `v14_remove_values_refuses_a_41_link_chain_and_keeps_the_target_and_links`.
- Link to a directory (B-19, row 1): V16
  `v16_linkToDirectory_seederRefusesAndLeavesTheDirectory`,
  `v16_linkToDirectory_writeValuesRefusesAndLeavesTheDirectory`,
  `v16_linkToDirectory_removeValuesRefusesAndLeavesTheDirectory` /
  `v16_seed_refuses_a_link_to_a_directory`,
  `v16_write_values_refuses_a_link_to_a_directory`,
  `v16_remove_values_refuses_a_link_to_a_directory`.

- Unexaminable paths (B-18 rule 1, B-21, B-22): V17
  `v17_unsearchableConfigDirectory_removeValuesFailsAndLeavesTheFile` /
  `v17_remove_values_refuses_an_unsearchable_config_directory`; V18
  `v18_configDirectoryIsAFile_removeValuesFailsAndLeavesTheFile`,
  `v18_linkThroughAFile_removeValuesFailsAndLeavesTheLink` /
  `v18_remove_values_refuses_a_config_directory_that_is_a_file`,
  `v18_remove_values_refuses_a_link_through_a_file`.

The write-failure prefix `config.json could not be written:` is asserted in V11 to V14:
in Swift for `writeValues` and `removeValues`, and in Rust for the seeder and both
writers. V17 and V18 assert the prefix for the remover in both ports. No test asserts
the platform detail after the prefix, or the encode reason.

Run through make from the repository root:
`make test-one DIR=packages/libs/MootProductIdentity` (Swift) and
`make test-one DIR=packages/libs/MootProductIdentity/rust` (Rust). Run the real-file group with `make test-one DIR=packages/libs/MootProductIdentity GROUP=integration` and `make test-one DIR=packages/libs/MootProductIdentity/rust GROUP=integration`.

## § 8: Out of scope

- The estate catalog, its layout and its open posture → `GENIUSLOCUSKIT_SPEC.md`
  § ESTATE_CATALOG, § ESTATE_OPEN_POSTURE.
- How the duty limits are used → `GENIUSLOCUSKIT_SPEC.md` § DUTY_LIFECYCLE.
- The install routine, required models, `MootPaths` →
  `INSTALLER_INTERFACE.md`.
- The meaning of the fact-extraction keys to the resident daemon →
  `MOOT_MGR_SPEC.md` § 3a and `FACTEXTRACTIONKIT_SPEC.md`.
- Keychain custody of the items these services name → `GENIUSLOCUSKIT_SPEC.md`,
  `VAULTKIT_SPEC.md`.
- Which family owns an install and how it is taken over →
  `docs/decisions/DECISION_INSTALL_TAKEOVER_2026-09-08.md`.

## § 9: Open questions

- **Closed 2026-10-16: seeder with a `daemon` value that is not an
  object.** Ruling: the seeder refuses such a file, leaves it unchanged and reports
  failure, in both ports (B-14, § 10.1 D-7).
- **Rust platform statement.** The Rust source header no longer states a platform
  target; the 2026-10-16 comment-trim removed the sentence that said the port targets
  Linux and Windows (see the changelog). The code carries Windows branches
  (`LOCALAPPDATA`, `USERPROFILE`). Whether Windows is a supported production target
  needs a ruling; this spec documents the branches as they exist.
- **Closed 2026-10-21: the Rust spelled-once rule.** The rule applies to
  Rust sources and is checked on added lines in change review (`moot-review-rules`,
  rule 4; I-3, C-4).
- **An Enterprise configuration folder.** No code creates `com.mootx01.ee`; an
  Enterprise build uses `com.mootx01.ce` (B-3). Whether an Enterprise install beside
  a Community one should have its own folder, and how it would be
  selected without a product environment value or build flag (I-6), needs a
  ruling.
- **Closed 2026-10-20 (R-173): the hyphen rule against the shipped values.**
  I-2 stands. The seven values that broke it are renamed, in the fixture and in both
  ports together (I-4), with symbol names unchanged: each hyphenated segment has its
  hyphens removed and is lower case, and the segment count is unchanged. The hyphen
  rule covers reverse-domain identifiers only; the four exempt groups in I-2 keep
  their values, hyphens included.
- **Closed 2026-10-16: readable text that the ports parse
  differently** (§ 10.1 D-14). Ruling: both ports apply the shipped FactExtractionKit
  well-formedness rule to `config.json` before any parse (B-8a), so a byte-order mark
  or UTF-16 file is unreadable in both.

## § 10: Known divergences

### § 10.1: Defects

Each entry is a defect against this specification, not intended behaviour. Line
references are anchored to the code as of 2026-10-23; each fix is its own change,
in both ports where the behaviour is shared, with a test that pins it.

**D-3: Stale comments say the seeder never runs on upgrade.** Fixed 2026-10-16,
comment-only, both ports. The comments at `MootProductIdentity+Settings.swift:12-13` and
`:253-254`, and at `settings/seed_defaults_if_absent.rs:29-30`, now say that `mootx01 upgrade` runs the install
routine, whose first step is the seeder. B-16 is the behaviour.

**D-4: Stale Rust `Default` comment.** Fixed 2026-10-16, comment-only. The comment at
`settings/product_settings_default.rs:5-9` now describes the values an empty `{}` file gives, which are the
§ 5.4 defaults, and no longer mentions a 32768-byte ceiling or disabling distillation.
`ProductSettings` has no such field.

**D-7: Seeder with a `daemon` value that is not an object.** Fixed 2026-10-16, both
ports, by the ruling (§ 9). The seeder refuses a root whose `daemon`
value is present and is not an object (B-14): Swift returns `false`, Rust returns
`Err`, and the file keeps its bytes. The defect as found is recorded in the 1.4.0
changelog entry.

**D-8: Seeder on a file it cannot read.** Fixed 2026-10-16, both ports. An
existing `config.json` that cannot be read (an I/O error, or bytes that are not
UTF-8) is left byte-for-byte unchanged, and the seeder reports failure. Swift
`seedDefaultsIfAbsent` returns `false` (`MootProductIdentity+Settings.swift:306-308`);
Rust `seed_defaults_if_absent` returns `Err` at its read (`settings/seed_defaults_if_absent.rs:46-53`), before
any write. A missing file is created (B-14), and a readable file that is not a
JSON object is refused (B-14). Pinned by Swift
`seed_leavesInvalidUTF8FileUntouched`, `seed_leavesPermissionDeniedFileUntouched`
and `seed_leavesWriteOnlyFileUntouched`, and by the Rust twins
`seed_leaves_invalid_utf8_file_untouched`, `seed_leaves_permission_denied_file_untouched`
and `seed_leaves_write_only_file_untouched`. The `0o200` write-only case is the
one that isolates the read guard, since a write would succeed on that file.

**D-10: Comment defects in the code.** Fixed 2026-10-16, comment-only, both ports.
Each comment now says the following:

- Swift `Settings` JSON-shape comment (`MootProductIdentity+Settings.swift:11-45`) lists
  `duties`, `context_distill`, `fact_extraction.native_package`, the `mootai` keys and
  the signal-log keys.
- Rust `settings` module comment (`lib.rs:61-81`) gives the full JSON shape: every
  `fact_extraction` key, `duties`, `context_distill`, `signal_log` and
  `signal_log_run`, `mootai` and the release catalog.
- Swift header (`MootProductIdentity.swift:23-24`) makes the camelCase preference
  keys an exception to the lowercase rule (I-2).
- Rust header (`lib.rs:13-15`) no longer calls the Swift library "the reference"; the
  fixture pins both ports (I-10).
- Rust `paths` module comment (`lib.rs:84-88`) says each layout is spelled once in
  that module, with no history of callers that "previously inlined" the join.
- Swift header (`MootProductIdentity.swift:15-17`) and the `applicationSupportFolder`
  comment (`MootProductIdentity+Storage.swift:14-16`) say no code creates an Enterprise folder (B-3, § 9).
- The `load` docs (`MootProductIdentity+Settings.swift:152-166`, `settings/load.rs:12-14`) say an absent
  optional string reads as `nil` / `None`, and that the integer fields and the release
  catalog take their defaults (B-9 to B-11).
- Swift `WriteError` doc (`MootProductIdentity+Settings+WriteError.swift:5-9`) names both `writeValues`
  and `removeValues` (B-22).
- The headers of both settings test files (`Tests/Integration/MootProductIdentityIntegrationTests/SettingsTests.swift:1-23`,
  `rust/tests/integration/settings_tests.rs:1-37`) no longer claim a mutation guard.
- `rust/tests/integration/settings_tests.rs:926-927` says the canonical path is under
  `${XDG_DATA_HOME:-~/.local/share}` on every non-Windows target, macOS included (B-6).

The tests' `C-2` labels on the configuration-directory checks
(`Tests/Integration/MootProductIdentityIntegrationTests/SettingsTests.swift:541`, `:551`, `:576`; `rust/tests/integration/settings_tests.rs:914`,
`:924`, `:953`) predate this specification. They are not defects: § 7 numbers
C-2 as the configuration-directory requirement so the labels agree with it.

**D-14: Readable text is parsed differently by the two ports.** Fixed 2026-10-16,
both ports, by the ruling (§ 9). Found by probing on Darwin,
2026-10-16: the two ports disagreed about which encodings they accept as readable
settings text. Both ports now apply the readability rule of B-8a before any parse. A
UTF-8 file with a byte-order mark, a BOM-less UTF-16LE file and a UTF-16LE file with a
byte-order mark are each unreadable in both ports: the reader returns defaults, and
the seeder and the writers refuse the file and leave its bytes unchanged.

### § 10.2: Port differences outside the contract

These differ between the ports, or between builds of one port, in a property the
contract does not cover. They are documented exceptions to I-10 (R-235), not defects.

**D-11: Key order of written files.** Only the JSON value is the contract
(B-20, R-235). Swift's writer and remover write keys sorted. The Rust writer, remover
and seeder serialise a `serde_json::Map`, whose order depends on the features
Cargo unifies into the build (§ 3). The shipped `mootx01` CLI and moot-mgr
enable `preserve_order` through GeniusLocusKit (and QueueKit); there the writer
and the seeder keep the existing file's key order and append new keys, and the
remover swap-removes: `Map::remove` is `swap_remove` under `preserve_order`, so
`object.remove(*key)` (`settings/remove_values.rs:32`) moves the section's last key into the
removed key's slot and `root.remove(section)` (`settings/remove_values.rs:33`) moves the file's
last top-level key into the dropped section's slot. Removing `x` from
`{"x":1,"y":2,"z":3}` gives `{"z":3,"y":2}`; dropping an emptied first section
moves the last top-level section to the front. A build graph that compiles this
crate without any member enabling `preserve_order` writes sorted keys (for
example this crate's standalone test build). The files' text therefore differs
between the ports and between Rust builds; the JSON value does not.
