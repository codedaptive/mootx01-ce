---
title: moot-mgr Specification
version: 13.1.4
status: active
spec_type: kit
authors: MOOTx01 maintainers
date: 2026-12-28
description: "Specification for moot-mgr, the GUI control and monitor surface for the headless mootx01 daemon: store ownership, the global monitoring switch, retention, the CLI, the resident host, the HTTP read and control planes, the local control channel, the admin plane, and the read-plane wire deltas. 1.4.0: spec-sync to the code in both ports; 1.4.1: one control-token contract default and a single stop contract; 2.0.0: estate destroy leaves moot-mgr (R-13); admin-plane estates have no targeted removal and are trashed wholesale by mootx01 install reuse/replace and uninstall --purge at the default location (BUG-16); 2.1.0: the Rust resident host loads the install key at start and never creates it (R-12). 2.1.2: SPEC and INTERFACE carry one version (R-2). 2.2.0: the Rust resident host creates the install key when its load finds none, and reaches key custody through PersistenceKit (R-36, R-37). 2.3.0: the Rust resident host refuses to create an install key over a directory that holds an encrypted estate (R-78): the start fails with the create's own message, which names the key path, the backup record and the estate, and nothing is written. 2.4.0: the HTTP request gate runs on every method before routing and checks Host, then Origin, then the request body (413); the 64 KiB body cap, the Rust drain after the reply and the no-CORS rule are stated. 2.5.0: `stop()` removes `mgr.port` only when `start()` wrote it successfully; a failed write means `stop()` does not remove the file. 2.6.0: the Rust resident host states once on stderr when an absent `db.key` is recreated from its backup record (R-79); `ResidentHost::start` is the only code that prints it. 2.6.1: comment-only edits to the Rust and Swift ports; no normative change. 2.6.2: version moves with MOOT_MGR_INTERFACE.md (the connection gate is one phase, R-120); no normative change. 2.7.0: optional dutyState and the local-first union of local and daemon admin rows, with whole daemon entries winning UUID collisions; the proxy HTTP-status difference remains explicit. 2.7.1: private-doc nicknames re-cited to published sections; no normative change. 3.0.0: MAJOR (K-73, VERSIONING §3.3): Swift now refuses non-200, 3xx and bodies reaching 10 MiB through one shared daemon fetch for admin-estates and lattice; per-manager daemonBase injection and real-route tests; duty-badge accessibility label. 3.0.1: the retention pass also deletes rows stamped in the year-9999 clamp-ceiling second (ObserverSink 1.7.0); no moot-mgr behaviour change. 4.0.0: MAJOR (VERSIONING §3.3, a redefined requirement): the Rust daemon proxy's 10 MiB cap counts body bytes only, as Swift does, so the Rust status line and headers no longer count toward it; the 64 KiB head bound is a per-stack guard, not a shared contract; the Swift fetch is internal for raw-byte boundary tests; no public symbol changes. 4.0.1: PATCH (R-190, K-211): the 3-second daemon-proxy timeout is one total budget per request in both ports, covering connect, head and body; no public symbol, wire or contract change. 5.0.0: MAJOR (VERSIONING §3.3, a redefined requirement; R-219, K-274): the Rust admin plane takes an identity folder, `EstateAdmin::new(estates_directory, identity_folder)` and `with_cache_config(estates_directory, identity_folder, cache_config)`, replacing the one-argument shapes; a durable SQLite provision writes the estate identity key to `<identity folder>/<uuid>.key`; the Rust host names the folder `<config-dir>/identity`; an engine built without a folder fails SQLite provision with `IdentityFolderRequired`; Swift is unchanged. 5.0.1: PATCH, lockstep bump with MOOT_MGR_INTERFACE.md 5.0.1; no normative change. 5.0.2: PATCH, correction and internal test seams, lockstep bump with MOOT_MGR_INTERFACE.md 5.0.2: the 5.0.1 account of the Swift stale-read test is corrected (K-407); no normative change. 5.0.3: PATCH, a test-only accessor, lockstep bump with MOOT_MGR_INTERFACE.md 5.0.3: the Rust stale-read test takes its storage from the admin plane through a `#[cfg(test)]` accessor (K-407); no normative change. 5.1.0: MINOR, a 2 s total control-request read deadline on Unix, delayed-write acceptance and stalled-client recovery; Rust Windows named-pipe reads remain blocking and unbounded. 5.1.1: PATCH, K-563: the Rust Windows control channel bounds the request-line read at the same 2 s total deadline as Unix; both OSes enforce it, and the expiry outcome differs in one respect (§15). 5.1.2: PATCH, lockstep documentation sync with MOOT_MGR_INTERFACE.md for ResidentHostConfig.daemonBase forwarding, the existing Swift/Rust resolution difference (BUG-3), shifted host/manager anchors and BUG-16 db delete citations; no normative change. 5.1.3: PATCH, an internal Swift cap parameter and exact-error body-cap tests; the 10 MiB production default and 3 s total budget are unchanged. 5.1.4: PATCH, the Rust twin of the body-cap seam: `get_capped(host, port, path, cap)` with `ProxyGetError::ResponseTooLarge`, boundary tests at a 64 KiB seam cap, and a constant test; no public API or production value changes. 5.1.5: PATCH, K-565: a control-channel request line that is not valid UTF-8 is dropped in both ports with no response, as an over-cap line is (§15). 5.2.0: MINOR (R-14, K-596), the Rust ResidentHostConfig::daemon_base field and MootManager::with_daemon_base constructor forward an optional per-instance base to both public proxies, whose signatures now take Option<&str>; corrects the 5.1.2 account because the public Swift ResidentHostConfig.daemonBase field was added in that push (K-540), not pre-existing; explicit-base no-fallback and absent-base resolution rules, test isolation and current anchors documented. 6.0.0: MAJOR (K-635, VERSIONING §1.1): the Rust public proxy_lattice_snapshot and proxy_admin_estates take daemon_base Option<&str>, and the public Rust ResidentHostConfig gains a daemon_base field, so code built against 5.1.5 no longer compiles; this rebooks the 5.2.0 MINOR entry as MAJOR, with no behaviour change. K-636: Swift proxiedRoutesReachDaemonBaseField and Rust proxied_routes_reach_daemon_base_field pair by name; the Rust environment-rule test is proxied_routes_reach_environment_daemon_base (Rust-only, BUG-3); the Rust status assertion is exact. 6.0.2: PATCH (S-103/S-107): moot-mgr's own estateUUID wire string and hosted/provenance key are uppercase hyphenated in both ports; the Rust formatter moves from lowercase. Daemon row UUID text belongs to the daemon and passes through the union unchanged; a lowercase local UUID is not a lookup alias. Twin tests provisionWireEstateUUIDIsUppercaseHyphenated and provision_wire_estate_uuid_is_uppercase_hyphenated pin the production payload and exact hosted key. 6.0.3: PATCH (S-83; K-617, K-619, K-620, K-621): one strict UTF-8 rule for the local control channel in both ports, with a leading byte-order mark kept as content and refused as an unknown verb; Swift `stop()` wakes and waits for its accept thread to exit, and Rust's stop remains the existing join; the Rust read API drops a request head that is not valid UTF-8 with no response. 6.0.4: PATCH, pathname-independent nonblocking Swift accept polling and completed shutdown; only the Rust request read has a 2 s deadline, not dispatch, response writes or the whole stop; lifecycle test inventory and source anchors refreshed. 6.0.5: PATCH, lockstep metadata sync with the interface's bounded dedicated-worker SSE test support and inventory; no normative change. 6.0.6: PATCH (K-682, K-683): Swift control-channel stop also waits for every accepted control request to finish serving (its read, verb dispatch and reply attempt), and the shared wait rule replaces the statement that the ports differ beyond the accept thread; a failed read gives no reply, the Windows expired-read pipe exception (SPEC §15) is unchanged, and no total deadline is added and no public signature changes. 6.0.7: PATCH (K-714, S-165): the Rust control channel's accept loop checks `running` before each nonblocking accept and serves whatever that accept returns, as the Swift accept thread does, so a connection the accept returns after a stop clears `running` is served in both ports; the internal accept-hook test seams and their paired tests are documented in MOOT_MGR_INTERFACE.md; no public symbol, wire or contract change. 6.0.8: PATCH: history and known-gap wording cites ids and versions only; no normative change. 7.0.0: MAJOR (VERSIONING §1.1; R-298 amending S-209; BUG-9 closed): a new admin-plane SQLite estate takes the default estate's encryption setting in both ports, read at each create and at each host start; only a readable plaintext setting gives a plaintext file and an unreadable one gives an encrypted file; the estates directory's one key is a Keychain item in Swift and `<estates-dir>/db.key` in Rust (S-209 item (a)); the create settles the key before it writes anything and refuses with `estateKeyUnavailable` / `EstateKeyUnavailable` or `plaintextWithEstateKey` / `PlaintextWithEstateKey`; the host start creates a key only under the encrypted posture; Swift `EstateAdmin.init` and `ResidentHostConfig.init` gain required parameters and the Rust `ResidentHostConfig` gains the public field `posture_source`, so code built against 6.0.8 no longer compiles. 7.0.1: PATCH, wording only: the `estateKeyUnavailable` / `EstateKeyUnavailable` detail names each reason (the custody error's text, or moot-mgr's own text for the Swift no-Keychain case, the Rust refused restore over an unusable key file and the Rust no-key fallback); the Rust start's refusal of that restore is stated in §12; the 7.0.0 changelog entry moves to the top, newest first; no normative change. 7.0.2: PATCH, anchors only: the §12 daemon-base citations into `resident_host.rs` follow a one-line comment shift; paired with MOOT_MGR_INTERFACE.md 7.0.2, which records the new Rust shipping-default posture tests; no normative change. 7.0.3: PATCH: Swift names the estates directory key account from the directory with symbolic links resolved, so every spelling and the directory before and after it exists reach one Keychain item; the refusal guarantee is qualified with the Rust create_install_key key-file exception, which Swift does not have; test inventory and anchors refreshed. 7.0.4: PATCH: after that Rust exception, the next start and encrypted create go on under the key file's key when its backup record matches or a missing record can now be written, and refuse while the write fails or for a mismatched, unusable or foreign record. 7.0.5: PATCH: the refusal guarantee is restated as one rule: a refusal never creates the estate file or its manifest; Rust's key-step custody writes (the key file and the backup record, made by EstateEncryption when creating a key, recreating one from its backup, or backing one up) are not atomic, so a failed or raced one can leave a key file (partial or complete), and the next start or create reports its state with the library's fix-it; Swift has no such case. The 7.0.4 account of what the next start or create does is withdrawn. 7.1.0: MINOR (S-222): the default estate whose encryption setting a new admin-plane SQLite estate takes is the catalog record named `default` (the estate `mootx01 install` creates; `install --no-encrypt` writes its plaintext declaration), in both ports, not the active record or the first record; no record named `default` gives encrypted, like every other unreadable outcome; admin-plane estates are upgraded by `mootx01 upgrade` through moot-mgr's estates directory, never by moot-mgr; resident-host and re-export anchors follow the code; no public symbol, wire format, stored state or migration changes. 7.1.1: PATCH, lockstep with MOOT_MGR_INTERFACE.md 7.1.1: the 5.0.1 changelog names the stale-read test without a request label; no behaviour, public symbol, wire format or contract changes. 7.1.2: PATCH, lockstep with MOOT_MGR_INTERFACE.md 7.1.2, which renames the Rust posture tests to their Swift twins' names (K-771, R-14); no behaviour, public symbol, wire format or contract changes. 7.1.3: PATCH, lockstep with MOOT_MGR_INTERFACE.md 7.1.3, whose §5 test inventory adds the SIGPIPE gate twins; no behaviour, public symbol, wire format or contract changes. 7.1.4: PATCH, lockstep with MOOT_MGR_INTERFACE.md 7.1.4, whose §5 rows for the SIGPIPE gate twins state what each test proves; no behaviour, public symbol, wire format or contract changes. 7.2.0: MINOR: every fatal line the moot-mgr binary prints, in both ports, is `moot-mgr: <context>: <detail>`, with the contexts `cannot open store`, `command failed` and `cannot start resident host`; the detail is the error's Display / `String(describing:)` form with every private path the configuration names replaced by `[private-path]` (known-string replace of each path and its ancestors, including their escaped forms, their last components in curly quotes and, in Swift, their file-URL forms); Rust `serve` sends the same redacted line to stderr and the Windows Event Log; new public API in both ports (MOOT_MGR_INTERFACE.md 7.2.0). 7.2.6: PATCH: on Unix, a valid UTF-8 line read in full within the 2 s deadline and 64 KiB cap is dispatched even after client close; Swift waits in poll() on the remaining deadline and retries EINTR; Rust re-arms the receive timeout and switches to nonblocking reads if the re-arm is refused, as on Darwin after full client close, so no read waits past the deadline; regression tests added. 7.2.7: PATCH: comment and citation corrections; interface file:line anchors re-pointed to current source; no normative change. 7.2.8: PATCH, test support only: the Swift UDS provision probes wait on the server's close (`udsRoundTripToClose`), as Rust's do, rather than a 30 s client deadline (R-329); no public symbol, wire format or contract changes. 7.2.9: PATCH: moot-mgr observer timestamp text in both ports follows PersistenceKit ISO8601 (half-up milliseconds, proleptic Gregorian, years 0001-9999 clamp), the ObserverSink store rule; Swift drops its DateFormatters and Rust drops civil_from_days; test inventory and anchors refreshed; no public symbol or wire-format change."
relates_to:
  - docs/reference/MOOT_MGR_INTERFACE.md
  - docs/engineering/STANDARD_CODE_AUTHORING_PRACTICE.md#dependency-manifest-rule
  - docs/reference/OBSERVERSINK_SPEC.md
  - docs/reference/PERSISTENCEKIT_SPEC.md
  - docs/reference/ESTATEENCRYPTION_SPEC.md
  - docs/reference/ARIA_MCP_SPEC.md
---

# moot-mgr Specification

The public symbols, file:line anchors, error enums, test entry points, the
full wire surface and the open port gaps (BUG-n) are in
MOOT_MGR_INTERFACE.md. This document states the behaviour.

## 1. Purpose

`moot-mgr` is the standalone **GUI control + monitor surface for the headless
mootx01 daemon**: the way people who do not use the command line watch and
control mootx01. mootx01 itself is the headless resident server that owns the
whole stack (ARIA → substrate) and triggers its own autonomic governor
cycles (ARIA_MCP_SPEC.md §17); moot-mgr never owns that stack.

"**Pure observer**" is scoped precisely: the **manager core** (store, switch,
retention, status, read plane) **never hosts an estate DB or runs the substrate
stack**. moot-mgr both **observes** mootx01, by reading the central stats store
it owns, **and controls and signals** it: the global monitoring on/off switch,
the retention window, the admin lifecycle (provision / quiesce / drain), and
governor signals all flow from moot-mgr to the mootx01 daemon over the control
channel. moot-mgr does not remove estates (ruling R-13, §16). The estates its
admin plane provisions are outside the mootx01 estate catalog, so
`mootx01 db delete` cannot reach them either: there is no targeted removal of
an admin-plane estate. At `<config>/moot-mgr/estates`, the default when
`daemon.stats_store` is at its default, they are removed only wholesale, to the
Trash, by `mootx01 install` reuse or replace and by
`mootx01 uninstall --purge` (INTERFACE BUG-16).

**Port gap (both ports, BUG-12):** the moot-mgr-to-daemon flow in the previous
sentence is the specified behaviour and is not built in either port. The
control channel (§15) is inbound only: it accepts requests from local clients
and applies them inside moot-mgr. The traffic from moot-mgr to the daemon is
the read proxy (§13), two `GET` requests (`/api/lattice` and
`/api/admin/estates`), and, in both ports, the manager-lane calls behind §14's
`lane/*` verbs (§17.1), which set or prove the lane password and `ping` the
daemon; they carry none of this flow. There is no governor-signal code. What
happens instead:

- The monitoring switch (§4) and the retention window (§5) act on the shared
  stats store. The daemon's sinks read the monitoring flag row from the store;
  no signal is sent.
- The admin lifecycle verbs act on the **admin plane** (§16), which owns its
  own `GeniusLocusKit` instance and reaches only the estates it provisioned in
  its current process (BUG-10), not the daemon's estates. The admin plane is
  reachable only through the gated control surfaces (§14, §15).
- No governor signal exists. The daemon triggers its governor cycles itself.

When the moot-mgr-to-daemon flow is built, it travels over the manager lane,
the daemon's password-guarded port for moot-mgr (§17.1, R-358). moot-mgr can
already connect to the lane in both ports (§14, §17).

This spec describes the manager spine (store ownership, the on/off control,
retention, the CLI), the resident host that serves it (§12), the HTTP read
plane (§13), the HTTP control plane (§14), the local control channel (§15), the
admin plane (§16), the read-plane wire deltas (§11), and the Community features
moot-mgr provides (§17, R-356).

`moot-mgr` is an **app** (a peer to the aria-mcp surface). Both a Swift and a
Rust port are provided. The Swift port is the Apple build (the package declares
macOS 27 and iOS 27). The Rust port is a complete vertical that builds for
Windows, Linux and macOS: the `interprocess` crate gives a Unix-domain socket on
Unix and a named pipe on Windows, and `windows-sys` is a Windows-only
dependency. There is no FFI between the ports. Both serve the same web dashboard
assets. Swift and Rust ship at parity; Swift-only is not the end state. The open
parity gaps are listed in MOOT_MGR_INTERFACE.md "Known gaps" and marked inline
below as **Port gap**.

## 2. Component layout

`apps/moot-mgr`:

| Target | Port | Kind | Contents |
|---|---|---|---|
| `MootManager` | Swift | library | The manager core, HTTP read and control API, control channel, resident host, admin plane. Testable in-process. |
| `moot-mgr` | Swift | executable | The CLI entry point: parse subcommand, then drive `MootManager` (one-shot commands) or `ResidentHost` (`serve`). |
| `GenStaticAssets` | Swift | build-tool plugin | Regenerates `StaticAssets.swift` from `DashboardAssets/` into the plugin work directory on every build. |
| `MootManagerTestSupport` | Swift | test support | Helpers the Swift test groups share, under `Tests/MootManagerTestSupport`. Not a product. |
| `MootManagerTests` | Swift | test | Swift Testing unit suites (`Tests/MootManagerTests`). |
| `MootManagerIntegrationTests` | Swift | test | Swift Testing integration suites (`Tests/Integration/MootManagerIntegrationTests`): tests that start a host or store, provision through GLK, open a socket or spawn a process. Run with `GROUP=integration`. |
| `MootManagerValidationTests` | Swift | test | Swift Testing validation suites (`Tests/Validation/MootManagerValidationTests`): tests that compare a measurement with a target. Run with `GROUP=validation`. |
| `moot-mgr` (lib `moot_mgr`, bin `moot-mgr`) | Rust | crate | The Rust vertical: manager, HTTP API, control channel, resident host, admin plane. Member of the root Cargo workspace. |

Dashboard assets: `Sources/MootManager/DashboardAssets/` holds the editable
source (`index.html`, `app.css`, `app.js`, the page modules in `modules/`,
`three.min.js`, `OrbitControls.js`, the topology views' ES modules in `atlas/`
(view `b`) and `area/` (view `a`), the parts list `app.parts`, the module list
`atlas.list`, and the generator
`gen_static_assets.sh`). The served `/app.js` is composed: the files `app.parts`
names, joined in its order (`app.js` first, then each page module), with nothing
added between them (S-554). The `atlas/` and `area/` modules (kept free of
moot-mgr globals so Mootx01-App can reuse them) are served one file per route:
each entry of `atlas.list` at `"/" + entry` (§13).
`Sources/MootManager/StaticAssets.swift` is the generated copy. It is committed
for the `make check-static-assets` drift lint and excluded from compilation; the
plugin-generated copy is what the Swift binary embeds. The Rust host embeds the
other editable source files with `include_str!`; `rust/build.rs` composes `/app.js`
from the same `app.parts` and writes the table of `atlas.list`'s modules, by the
generator's rules (`rust/src/static_assets/asset_for.rs` includes both), so both ports serve
byte-identical assets.

Dependency hierarchy (downstream → upstream, no inversion). Swift
(`Package.swift`):

```
moot-mgr (app)
  → MootProductIdentity, IntellectusLib, LoopbackHTTP, LatticeLib, AriaLexiconLib,
    ServingLib                                                                       (libs)
  → ObserverSink                                                                     (lib)
  → PersistenceKit (+ PersistenceKitSQLite, PersistenceKitInMemory)                  (kit)
  → GeniusLocusKit, CognitionKit, AriaMcpKit (AriaMCPWire)                           (kits)
```

Rust (`rust/Cargo.toml`): `moot-product-identity`, `observer-sink`,
`persistence-kit`, `locus-kit`, `corpus-kit-providers`, `genius-locus-kit`,
`aria-lexicon-lib`, `lattice-lib`, `cognition-kit`. The Rust port has no
IntellectusLib dependency.

In-repo dependencies are declared in `Package.swift` and `Cargo.toml` per the
package-dependency rule. Zero external (third-party) Swift dependencies. The
Rust crate's third-party crates are `serde`, `serde_json`, `uuid`,
`interprocess`, `libc`, and `windows-sys` (Windows only).

## 3. Store ownership

`moot-mgr` provisions and owns exactly one `ObserverSink.StatsStore` (SQLite).
The store path resolves from:

| Source | Key / path |
|---|---|
| `daemon.stats_store` in `<config-dir>/config.json` | Operator-settable; `mootx01 install` seeds this to the computed default when the key is absent. An empty string is treated as absent. |
| Computed default (fallback) | `<config-dir>/moot-mgr/stats.sqlite` |

where `<config-dir>` is the platform configuration directory (the same directory
the daemon, AriaResident, and EstateCatalog use). No environment variable
overrides the store path: the setting in `config.json` is the variable.
`MootManager.start()` creates the parent directory with mode `0700` (owner
only: the SQLite WAL and SHM files land there), constructs the `StatsStore`,
calls `open()`, and then restores any persisted retention override (§5).
`open()` applies the schema and seeds the control rows **only if absent**, so an
operator-set monitoring flag survives a manager restart.

`start()` is an opener of the stats store (OBSERVERSINK_SPEC §4.5): a store
stamped below ObserverSink's current schema version is refused with
ObserverSink's `migrationRequired` error before anything is written, and
moot-mgr never upgrades it; `mootx01 upgrade` does. Swift `start()` throws
ObserverSink's error unchanged; Rust maps it to `ManagerError::ObserverSink {
reason }`, whose text is ObserverSink's own. The binary then exits with the
fatal line `moot-mgr: cannot open store: <ObserverSink's text>`.

The store schema (its tables, the `topology_snapshots` row shape, the control
rows, and the schema version) is owned by `ObserverSink` and specified in
OBSERVERSINK_SPEC.md. moot-mgr does not restate
it. The autonomic governor upserts one topology snapshot row per estate on each
topology duty cycle; moot-mgr's `GET /api/graph` reads it (§11). Consumers write
their dropbox rows **directly** into this store; SQLite WAL handles concurrent
writers.

## 3a. Fact-extraction config keys (EE)

The resident daemon reads optional keys from the `fact_extraction` object in
`<config-dir>/config.json` to provision the CoreAI NuExtract extractor. They are
parsed by `MootProductIdentity.Settings.load()`; moot-mgr does not read them.
They are documented here because they share `config.json` with
`daemon.stats_store`. They are not seeded by `mootx01 install`: the operator
adds them manually when deploying CoreAI assets.

```json
{
  "daemon": { "stats_store": "…" },
  "fact_extraction": {
    "coreai_asset":     "/Volumes/llm_models/coreai/nuextract-tiny-v1.5-v11s-8k-b1-q8.aimodel",
    "coreai_tokenizer": "/Volumes/llm_models/gguf/nuextract-tiny-v1.5/tokenizer.json",
    "model_version":    "1.5"
  }
}
```

| Key | Type | Required | Description |
|---|---|---|---|
| `fact_extraction.coreai_asset` | `string` | No | Absolute path to the `.aimodel` directory for CoreAI NuExtract. An empty string is treated as absent. |
| `fact_extraction.coreai_tokenizer` | `string` | No | Absolute path to the `tokenizer.json` file. An empty string is treated as absent. |
| `fact_extraction.model_version` | `string` | No | Version label used in the recipe ID (`providerID:modelID:modelVersion`). When absent, the extractor builder uses its bundled model version (`FactExtractorBuilder.bundledModelVersion`). An empty string is treated as absent. |
| `fact_extraction.native_package` | `string` | No | Opt-in native qualification/extraction package manifest. An empty string is treated as absent. |

Asset resolution (`FactExtractorBuilder`, Swift):

- Both `coreai_asset` and `coreai_tokenizer` set: those paths are used.
- Exactly one of the two set: no CoreAI assets are resolved from settings.
- Neither set: the builder searches the installed-share model directories for
  the bundled model and uses the first directory that holds both the asset
  directory and a readable tokenizer.

When no CoreAI assets resolve, the daemon falls back to the Apple Foundation
Models extractor (EE builds, macOS 27+) or leaves Signal 14 inert.

The Rust settings parser reads `model_version` and its own Rust-side keys; the
two CoreAI path keys are read by the Swift port only.

## 4. The global monitoring on/off switch

The manager owns the global report/don't-report switch. It is the `control`
table's `monitoring` flag row (`"1"` = on, `"0"` = off): the **flag-row signal**.
Setting it IS the broadcast: every consumer's `PersistenceStatsSink` reads the
row on each `receive(_:)` and discards samples when the flag is `"0"`.

| Operation | Effect |
|---|---|
| `MootManager.setMonitoring(true)` / `false` | Write the flag row (the broadcast) and the `monitoring_source` control row as `user`. |
| `MootManager.isMonitoring()` | Read the current flag value. |

Both ports route the set through ObserverSink's `setMonitoringEnabled` /
`set_monitoring_enabled`, which writes the flag and then `monitoring_source =
"user"`. So every manager set, from the CLI, the HTTP control plane or the
control channel, is recorded as an operator choice.

The store's defaults and its `monitoring_source` row belong to ObserverSink
(OBSERVERSINK_SPEC.md): a fresh store seeds monitoring **ON** (`"1"`) with
`monitoring_source = "default"`; an existing store passes a one-time migration
on `open()` that turns monitoring on when the source is `default`, preserves
an off flag with no source row as `unknown`, and never overrides a `user` value.
The switch is **persistent**: it survives a manager restart.

## 5. Retention

`moot-mgr` rolls off samples older than a configurable window:

| Env var | Meaning | Default |
|---|---|---|
| `MOOT_MGR_RETENTION_SECONDS` | Retention window (whole seconds) | `604800` (7 days) |
| `MOOT_MGR_RETENTION_CADENCE_SECONDS` | Resident retention-loop cadence (whole seconds) | `3600` (1 hour) |

A non-positive or non-numeric value for either falls back to its default (a
zero window would roll off everything immediately).

`MootManager.runRetention(now:)` computes `cutoff = now - effectiveWindow` and
deletes metric and event rows with `ts < cutoff`, where `effectiveWindow` is the
runtime override when one is set, else the configured window. The store's
retention engine also deletes every metric and event row stamped in the
year-9999 clamp-ceiling second (`9999-12-31T23:59:59Z`, any fractional part),
whatever the cutoff: rows written by pre-fix callers that stamped epoch
milliseconds as seconds sit there. Those rows are counted in the returned total
(`run_retention` in Rust returns the same count). The app reads the
clock at this boundary (its own loop); the computed cutoff is then passed
**into** `StatsStore`'s retention engine, which takes the cutoff as a
parameter: no `Date()` inside the engine (determinism). The manager records the
cutoff of the last pass in-process and reports it as `retentionCutoff` on
`GET /api/config` (epoch zero until the first pass runs).

A retention pass runs in two ways:

- **On demand**: `moot-mgr retention run` (one pass, then exit).
- **The resident loop**: `moot-mgr serve` runs a pass every
  `MOOT_MGR_RETENTION_CADENCE_SECONDS`. The first pass runs one cadence after
  start. Swift: `ResidentHost.start()` launches `startRetentionLoop()`, a task
  cancelled by `stop()`. Rust: the binary's main thread sleeps one cadence
  (at least 1 second) and calls `ResidentHost::run_retention_tick`, for the life
  of the process.

**Runtime override.** The gated control verb `retention` (§14) sets the window
at runtime (`setRetention(window:)`; a non-positive window is rejected). The
override is persisted to a JSON sidecar beside the store, named
`<store-stem>-prefs.json` (`stats-prefs.json` for the default store), holding <!-- external -->
`{"retentionWindow": <seconds>, "topologyDefaultView": "<view id>"}`, each key
optional; the second is set by the `topology/default-view` verb (§14). Each write
reads the file, changes its own key and writes it back, so the other key is kept.
`start()` restores both. A stored window is kept only as a positive whole number
no greater than `Int64.max` (`3600` or `3600.0`); a missing window, or a fraction,
zero, a negative, a larger number or a non-number, leaves the configured window in effect, and a missing or unknown view gives `b`. A
failed write is logged and does not fail the verb: the in-process value
applies regardless.

## 6. Read / status surface (CLI)

The read surface is exposed as a CLI summary (`status`).
`MootManager.status(now:recentEventLimit:)` returns a `StatusReport`:

- **monitoring**: the global flag state.
- **totals**: metric and event sample counts. The metric total is a `COUNT(*)`
  over the store; the event total is the number of event rows.
- **by dropbox**: per-dropbox metric + event counts, sorted by dropbox id. The
  dropbox set is the dropboxes seen in events plus those returned by the
  per-dropbox metric aggregate query.
- **by estate**: per-estate event counts, sorted by estate id (estate is an
  event-level field; metric samples carry no estate id, so the metric count of
  each estate group is `0`).
- **recent events**: newest-first, capped by `recentEventLimit` (default 20;
  the CLI passes 20).
- **store health**: the store's own DB-layer stats (size, page/freelist counts,
  WAL frames, cache-hit) via PersistenceKit's `StorageIntrospection`
  (`as? StorageIntrospection` → `StorageStats`); absent when the backend does
  not support introspection.

By-dropbox **and** by-estate granularity is a settled contract:
all-estates views show per-group breakdowns rather than a single collapsed figure.

### Registration

Registration is consumers emitting rows carrying a `dropbox_id`; the
manager reads and groups by it. A formal registrations/heartbeat table is a
noted **follow-up**.

## 7. CLI command surface

```
moot-mgr monitoring on        Enable monitoring fleet-wide (broadcast)
moot-mgr monitoring off       Disable monitoring fleet-wide
moot-mgr monitoring status    Print the current monitoring state (ON/OFF)
moot-mgr retention run        Run one retention pass now
moot-mgr status               Print the full status surface
moot-mgr serve                Run the resident host (blocks)
moot-mgr help                 Print usage (also --help, -h, or no argument)
```

`serve` starts the resident host (§12): it opens the store, binds the loopback
HTTP read and control API (§13, §14) with port hunting, binds the local control
channel (§15), writes the `mgr.port` file, starts the admin plane (§16), and
runs the retention loop (§5) until the process is terminated. The other
commands are one-shot: open the store, run, print, close.

Unrecognised commands print usage to stderr and exit `2`; operational failures
print one fatal line (below) to stderr and exit `1`; success prints to stdout and exits `0`. One-shot
outputs: `monitoring: ON` / `monitoring: OFF`, `retention: rolled off <n> rows`,
and the rendered status text. Rust `serve` prints one more stderr line each time its key step recreates an absent `db.key` from its backup record: at most once per start, and again at an encrypted SQLite create that finds the file absent (§12, §16, R-79).

**The fatal line.** A failure that stops the binary prints exactly one line, the
same in both ports:

```
moot-mgr: <context>: <detail>
```

The context names the step that failed, one of three exact strings:

| Context | Step |
|---|---|
| `cannot open store` | a one-shot command's manager start |
| `command failed` | a one-shot command's run, after the store opened |
| `cannot start resident host` | the `serve` start (§12) |

The detail is the error's Display form (Rust `to_string()`, Swift
`String(describing:)`), never its Debug form. `ManagerError` reads
`manager not started`, `invalid retention window` and `unknown topology view` in both ports, and Rust's
`Storage { reason }` reads `storage error: <reason>`. Other errors (Swift's
`StorageError` and the key step's errors) print their own description.

Before the line is printed, every private path the configuration names is
replaced in the detail by `[private-path]`. The paths are the ones the manager or
host configuration holds: the store file and its directory; for `serve` also the
estates directory, the control socket, the port file when one is set and the home
directory (the root of the default locations, such as the Rust key backup record);
in Swift the key step's key directory, in Rust the identity folder and a named key
backup folder; and the symlink-resolved form of each where it differs
(MOOT_MGR_INTERFACE.md §3 lists them per port). They are collected before any attempted start or one-shot command run, in both
ports; symlink resolution observes the filesystem at that time, not after a
start has created directories. Redaction is a known-string replace of whole paths, never a regex and
never a guess at what a path looks like: a path the configuration does not name
is not redacted, unless it is an ancestor of one that is. Each path is trimmed of
trailing `/` and `\`, and an empty path is skipped. Its ancestors are the prefixes
that end just before each `/` or `\` in it, kept only if they hold a character that
is not a separator and do not end with `:`, so `""`, a bare `/` or `\` and a drive
root such as `C:` are never forms (`/tmp/q/x` gives `/tmp` and `/tmp/q`; `C:\a b\c`
gives `C:\a b`). A path or ancestor made only of `.` and `..` components and
separators (`.`, `..`, `./..`) contributes no form; `./x/..` is still a kept
ancestor because it contains the named component `x`. Ancestors are matched because an error about a path that cannot be
created names the first ancestor that blocks it: Swift's store-open failure prints
`NSFilePath=<the blocking folder>`. The path and each kept ancestor are matched:

- as written, and in its escaped form one, two and three layers deep (Rust `{:?}`,
  Swift `String(reflecting:)`, each without its outer quotes), because the errors
  that reach a fatal line format paths that way and nest one such text in another;
  on Windows each layer doubles every backslash;
- in Swift also as its percent-encoded file-URL form (`file://` and any trailing `/`
  dropped), which Foundation errors print;
- as its last component (the text after its final separator) inside curly quotes
  `“` and `”` (U+201C, U+201D), as Foundation quotes a single file or folder name
  ("couldn’t be saved in the folder “q”"); a component that is empty or ends with
  `:`, or is `.` or `..`, is skipped. The quotes are replaced with the name, so the line reads
  `in the folder [private-path]`.

All forms of all paths are compared, deduplicated, ordered and matched by their
UTF-8 bytes, longest first (byte length, ties in byte-lexical order). Swift keys
forms by byte arrays, not canonically equivalent `String` equality, so NFC and
NFD spellings remain separate and both are replaced. Swift also compares each
symlink-resolved config path with its source by bytes. A path or ancestor inside
a longer known form never leaves the longer one's tail behind. Replacing an
unrelated string that shares an ancestor or a last component with a known path
is accepted: it errs toward hiding text.

The common forms, contexts and placeholder agree across ports. Swift additionally
matches the file-URL form because Foundation errors print it; Rust has no such
error source. Escape layers use each language's own reflection/Debug spelling,
so escaped forms agree where those spellings agree, not for arbitrary text.
Rust's config readers enumerate `vars_os` and convert keys and values with
`to_string_lossy`, replacing invalid sequences with U+FFFD instead of panicking
and printing the raw environment value outside the fatal-line path.

Rust `serve` sends the same redacted line to stderr and, on Windows, to the
Application Event Log through `platform_log::report_fatal`, which applies its own
redaction pass on top. Swift prints it to stderr. This departs, by ruling
(Orc-Moot #3881), from `platform_log.rs`'s note that callers keep the complete
diagnostic on stderr: stderr carries the redacted line too, so neither sink
prints a configured private path. The rule covers fatal lines only; the other
stderr lines `serve` prints are listed in §12.

## 8. One real consumer wired end-to-end (headless aria-mcp)

A headless aria-mcp server is wired as the first real consumer. The wiring is
**always active**: `mootx01 install` seeds `daemon.stats_store` in
`<config-dir>/config.json` to the computed default path before any client is
wired, so the key is present on every fresh install. When the resident daemon
starts in HTTP mode on a **registered** estate, `AriaResident.statsStorePath`
reads `daemon.stats_store` from `config.json` (falling back to the computed
default) and opens that store unconditionally. A **transient** estate (a `--db`
benchmark or scratch estate, `EstateRecordKind.transient`) opens no store in any
mode: it is not the operator's daemon, and its topology snapshots and samples
landing in the install's store put a one-drawer benchmark estate in front of the
operator's own estate on the dashboard's default (newest-snapshot) view. Both
ports apply the same rule at the serve command's telemetry wiring. stdio mode
opens no store (`statsStorePath(useDefault: false)` returns nil). The HTTP wiring
installs a `PersistenceStatsSink`, drives `Intellectus.setEnabled` from the
store flag, and emits a startup metric. No reader consults any environment
variable for the store path; the setting is the only override (W-6 ruling,
2026-09-09). The AriaMcpKit JSON-RPC library is untouched. (A finer-grained
per-tool-call metric is a follow-up.)

**Resident-daemon note.** The consumer that matters for an installed user is the
**resident `mootx01` HTTP daemon**: `mootx01` is the headless server that wraps
the full stack and triggers its own autonomic governor (ARIA_MCP_SPEC.md §17).
`mootx01 install` seeds `daemon.stats_store` in `<config-dir>/config.json` to the
computed default path so the daemon is observable out of the box. Because the
daemon is resident, its self-report is continuous rather than per-session: which
is what makes the dashboard's "observed estates" view populate. The monitoring
flag in the store governs whether any sample flows.

## 9. Verification

The authoritative proof is the end-to-end integration test: manager monitoring
ON → consumer `PersistenceStatsSink` reports a metric + event → rows land →
retention with a cutoff rolls off old rows but keeps new → manager monitoring
OFF → consumer emission stops. Each step is asserted. The pipeline is also
verified across the two real binaries (`moot-mgr` + `aria-mcp`) sharing one store.

The resident host, the read and control planes, the control channel, port
hunting and the admin plane are covered by the per-surface suites in both ports;
MOOT_MGR_INTERFACE.md §5 lists them.

The §15 Unix-domain-socket vectors in both ports cover a request written after
a 250 ms delay (answered) and a stalled client (closed without a reply while a
second client is answered).

## 10. Follow-ups

- A formal **registrations / heartbeat** table (instance → dropbox liveness).
- A **per-tool-call** aria-mcp metric (requires the AriaMcpKit library + its tests).
- The macOS **menu-bar shell**.
- The open port gaps in MOOT_MGR_INTERFACE.md "Known gaps".

## 11. Read-plane wire deltas

The HTTP read-plane carries these wire fields for the topology visualization.
The route table, the gates in front of it, and the other payloads are in §13.

### `GET /api/events`: `drawerId`

Each event row carries `drawerId`: the estate row UUID
(`EventRow.rowIDStr`; the `event_samples` schema always stored it: this
projects it onto the wire). Empty string maps to an explicit JSON `null`.
UUID only: content-safe. The SSE stream emits the identical shape
(`projectEvent` is the single projection for both paths). Consumers: the
dashboard's live node-pulse targeting and radar-loop playback.

### `GET /api/graph`: store-read + community enrichment

moot-mgr reads the topology snapshot from its own `topology_snapshots` table
(the same stats.sqlite the aria-mcp daemon's sink writes: §3 store ownership).
Authoritative source: `StatsStore.latestTopologySnapshot(estate:)`. When a snapshot
is present, moot-mgr decodes the stored `StoredGraphPayload` and enriches
`communities` at the content boundary: the governor's `{id, size, dominantUdcCode}`
becomes `{id, code, label, size}` where `label = FDC.label(for: dominantUdcCode)`
(LatticeLib; every code resolves to its own frame label) or `null` when
unresolvable, and `code` is the dominant classification code passed through
(`null` when empty/absent). The code crosses on the same basis as
`GET /api/lattice`, which already serves raw codes: a classification code is a
pure function of the pinned public frame, never memory content. The dashboard
derives community colors from the code digits (hundreds → hue, tens → shade,
ones → brightness). `generatedTs` from the stored snapshot is forwarded
verbatim on the `GraphPayload` wire.

When no snapshot has been written yet (governor first duty cycle not complete),
or when no estate key is provided, the local fallback serves `{id: runningIndex,
code: null, label: null, size: 0}` rows derived from the `community.assignment`
analytic metric and `structurePending: true` with empty `nodes`/`edges`. The row count is the metric's latest value rounded half away from zero and clamped
to 0 through 10,000: NaN and values that round to zero or below give no rows, and +infinity and values above 10,000
give 10,000 rows.

Full node/edge contract (createdTs, tombstonedTs, Louvain communityId, normalised
centrality): ARIA_MCP_SPEC.md § response shapes.

### `GET /api/graph`: level dispatch

`level` selects the payload, identically in both ports:

- `level` absent or `full`: the full `GraphPayload` (below). Its snapshot is read
  under the `estate` query value exactly as given; absent, empty or `all` reads
  the newest snapshot across estates.
- `level=wings`, `wing` or `room`: the topology-v4 level payload (next section),
  status `200`.
- Any other value, `estate`, `community`, `local` and the empty value included:
  `400` `{"error":"unknown topology level"}`.
- `wing` or `room` with `focus` absent or empty: `400`
  `{"error":"topology focus required"}`.

A store read failure is `500 {"error":"internal"}` on every level.

### `GET /api/graph`: the full payload's compact positions

The full payload carries the snapshot's nodes, edges, communities, folds and
bridges. Its `viewLevel` is always `full`, `focusKey` is null, `activityIds` and
`activityKeys` are empty and `lodTruncated` is false.

Per-node coordinates use `positionQ16`: RFC 4648 base64 over interleaved
little-endian signed 16-bit normalized values (`x0,y0,z0,...`). This is a
fixed 6 bytes per node before base64 and keeps the 50k-node/70k-edge full-view
fixture below 5 MB in both ports. `representatives` is a sparse node-index list.

### `GET /api/graph`: the topology-v4 levels (`wings`, `wing`, `room`)

The levels are served from the same stored snapshot as the full payload, decoded
with the levels' own light types: a node needs only `id`, an edge only `source`,
`target` and `edgeType`, a container only `id`; every other field may be absent or
null, and a null reads as absent (a container's null `hidden` reads as hidden).
The snapshot is looked up by the ASCII-uppercase of `estate`, the key the
governor writes rows under (as `/api/topology/estates` does); absent, empty or
`all` reads the newest snapshot across estates. The full payload keeps its
exact-match key, so a lowercase estate id can find a level and miss the full
payload.

The envelope is `wireShape` `topology-v4`, `level`, `focus` (absent on `wings`),
`estate` (the query value, `all` when absent or empty), `structurePending`,
`generatedTs` (the snapshot's; absent when none), `totalDrawerCount`,
`truncated`, and the arrays `wings`, `rooms`, `chestGroups`, `drawers`, `edges`,
`wingBridges` and `roomBridges`. Keys are sorted in both ports, and an absent key
is omitted, never null. The row shapes are in MOOT_MGR_INTERFACE §6.

**Pending.** No snapshot row, bytes that do not decode, or a snapshot marked
`"structurePending": true` give `structurePending: true`, every array empty,
`totalDrawerCount` 0, `truncated` false and no `generatedTs`, still `200`.

**Placement.** A drawer is a node whose `nounType` is 0 or absent; it sits in the
room its `roomId` names, and in that room's wing when the room's `wingId` names a
wing of the snapshot. A drawer with no `roomId`, or one naming no room of the
snapshot, is placed nowhere. `totalDrawerCount` counts every drawer, placed or
not, on every level. An edge whose `tombstonedTs` is non-null is on no level.

**Rows.** A wing or room row's `drawerCount` (and a chest group's) is the
snapshot's `liveDrawerCount`; `roomCount` counts the rooms whose `wingId` is the
wing, `chestGroupCount` the chest groups whose `roomId` is the room.
`tunnelCount` and `kgFactCount` count the live edges of that type with at least
one endpoint placed inside (once when both are). `createdTs` is the least
`createdTs` and `lastActiveTs` the greatest `lastActiveTs` (byte order) of the
drawers placed inside, absent when none. A bridge counts the live `tunnel` or
`kgFact` edges whose endpoints are placed in two different containers: one row
per unordered pair and edge type, `source < target` in byte order, ordered by
`edgeCount` descending, then `source`, `target` and `edgeType` ascending.

**The levels.**

- `wings`: every wing in snapshot order (GLK tree pre-order) and every wing
  bridge; the other arrays are empty.
- `wing&focus=<wing id>`: that wing, its rooms in snapshot order, and the room
  bridges among them, at most 2,000 by the bridge order.
- `room&focus=<room id>`: the room, its wing, its chest groups in snapshot
  order, its placed drawers (at most 2,000: representative first, then
  centrality descending, then id ascending) and the live edges with both
  endpoints among those drawers (at most 12,000: a deterministic spanning forest
  of the non-classification edges first, then tunnel, kgFact, association and
  other edges, those touching a representative first, then by weight).
- A focus that names no wing (room) of the snapshot gives every array empty; it
  is not pending.

Any cut sets `truncated`.

**What crosses (R-354).** Only ids, counts, words, timestamps and the names of
containers that are not hidden. GLK marks a wing, room or chest group `hidden`
when no live drawer under it is bulk-exportable; a container whose snapshot
entry has no `hidden` reads as hidden. A hidden container's `label` is absent on
every level, even when the snapshot carries a name. A chest group and a drawer
never carry a label. A drawer's `udcCode` is sent only when its `sensitivity` is
`normal` or `elevated`; an absent or any other tier withholds it. Room ids are
GLK UUIDs and never embed a wing's id or name.

### `GET /api/graph`: per-node classification codes (`codes`/`codeIndex`)

Stored topology snapshots carry an optional per-node `udcCode` (the node's
FDC/UDC classification code) so the dashboard can color nodes by meaning.
moot-mgr decodes it tolerantly (absent key or empty string both mean "no
code") and both legs (Swift `GraphNodePayload.udcCode: String?`, Rust
`GraphNodePayload.udc_code: Option<String>` with `#[serde(default)]`)
decode a snapshot written before this field existed without error.

The code never crosses the wire per-node. `GraphPayload` dictionary-encodes
it into two top-level members, built from the decoded node array in the
same pass as the other parallel arrays (`ids`, `communityId`, …):

- `codes: [String]`: the deduped code dictionary, first-seen order over the
  node array.
- `codeIndex: [Int]`: parallel to `ids`; the index into `codes` for that
  node, or `-1` when the node has no code.

At up to 50k nodes and ~10^2 distinct codes, dictionary encoding keeps this
addition inside the existing 5 MB `/api/graph` ceiling (stated under
"`GET /api/graph`: the full payload's compact positions" above: the
50k-node/70k-edge full-view payload stays below 5,000,000 bytes, a bound both
ports assert in their tests): a per-node string would have cost tens of bytes × 50k nodes,
the dictionary costs bytes × ~135 distinct codes plus one small integer per
node. Both arrays are always present, even on the local-fallback path
(`codes: []`, `codeIndex: []`), never omitted or null. Codes cross this
surface on the same basis as `GET /api/lattice` and the community `code`
field above: a classification code is a pure function of the pinned public
FDC/UDC frame, never memory content.

### `GET /api/graph`: enrichment cache

The proxy caches the decoded + FDC-enriched product of the latest snapshot
in a single slot keyed by `(estate filter, raw snapshot bytes)`
(`MootManager.topologyEnrichmentCache`, read and filled by `readTopologySnapshot`). The governor rewrites the snapshot
only when estate content changes (see ARIA_MCP_SPEC.md §topology duty:
fingerprint dirty-check), while the dashboard polls far more often: a cache
hit skips the ~1MB `JSONDecoder` pass and every `FDC.label` lookup, leaving
a SQLite row read + byte compare (~50µs) + response encode. Measured serve
time ~55 ms warm at 2,220 nodes (from ~115 ms uncached; the residual is the
per-request encode, kept because `snapshotTs` is stamped per response).
Invalidation is the key itself: new snapshot bytes miss and repopulate.
The cache serves the full payload only; the topology-v4 levels decode the
snapshot on every request. The Rust port has no cache.

### Topology views (dashboard)

The Topology view shows one of the topology views through a view switcher
(`modules/topologyViewSwitcher.js`), which changes view with no page reload and
hands the new view the old one's place. View `b`, "City at night"
(`modules/topologyBView.js`, which wraps the atlas, `DashboardAssets/atlas/`
(listed in `atlas.list`), entered through `atlas/atlasView.mjs`), is first; view `a`,
"Area map" (`modules/topologyAView.js`, which wraps the area map,
`DashboardAssets/area/` (listed in `atlas.list`), entered through
`area/areaView.mjs`), is second. Each reads `GET /api/topology/estates`, then `level=wings` per
selected estate, `level=wing` in the background and `level=room` when a room
opens; neither asks for `level=full`. A view's place is
`{estates: [ids], wing: id|null, room: id|null}`. An open room shows its chest
groups unnamed and a hidden group drawn withheld (R-361): in `b` as blocks on the
floor plate with its drawers on each group's shelves, in `a` as packed regions
with each drawer inside its own group's region. Every name on the page goes through
`atlas/atlasDisplayName.mjs`, which withholds a hidden container's name (R-354).
On first entry the page reads `topologyDefaultView` from `GET /api/config`
once and shows that view when it is one of the switcher's views, else the first
(`modules/topologyDefaultView.js`, entered through `modules/topologyViewEntry.js`). The view picker (`#topoViewPicker`)
and the Make-default button (`#topoMakeDefault`, `modules/topologyMakeDefault.js`)
are hidden while there is one view. The button stores the shown view through the
gated `topology/default-view` verb (§14, §15), with the typed control token, and
shows the outcome in `#topoDefaultStatus`.

## 12. Resident host

`ResidentHost` (both ports) is the long-running process `moot-mgr serve`
starts. One instance owns one `MootManager`, one `EstateAdmin`, one HTTP API
listener and one control channel.

**Configuration** (`ResidentHostConfig.fromEnvironment`):

| Env var | Meaning | Default |
|---|---|---|
| `MOOT_MGR_HTTP_PORT` | Loopback HTTP port | `4200`, hunting (below) |
| `MOOT_MGR_CONTROL_TOKEN` | HTTP control bearer token (§14) | none: without a configured token the HTTP control plane stays closed (§14) |
| `MOOT_MGR_CONTROL_SOCKET` | Control channel path (§15) | `<store-dir>/control.sock` |
| `MOOT_MGR_ESTATES_DIR` | Admin-plane estates directory (§16) | `<store-dir>/estates` |
| `MOOT_MGR_HTTP_MAX_CONNECTIONS` | HTTP connection cap (§13) | `16` |

plus the two retention variables (§5) and `ARIA_MCP_API_BASE` (§13). `<store-dir>`
is the directory holding the stats store (§3).

Both ports also expose an optional per-host daemon base, not a new environment
variable: Swift `ResidentHostConfig.daemonBase: String?`
(`ResidentHostConfig.swift:46`, init parameter default `nil` at `:67`) and
Rust `ResidentHostConfig::daemon_base: Option<String>`
(`resident_host/resident_host_config.rs:38`).
Rust's `new` defaults it to `None` (`resident_host/resident_host_config_constructors.rs:33`),
and `from_environment` leaves it `None` (`:95` of the same file); Swift's
`fromEnvironment` leaves it `nil`. The host forwards
it to its manager: Swift at `ResidentHost.swift:74`, Rust through
`MootManager::with_daemon_base(config.manager.clone(), config.daemon_base.clone())`
at `resident_host/resident_host_new.rs:13-16`. An explicit base serves both proxies without
fallback; absence keeps each port's environment/default rule (§13; BUG-3).

Both ports carry the new-estate posture source of §16, not an environment
variable: Swift `ResidentHostConfig.postureSource` and Rust
`ResidentHostConfig::posture_source`. The production configuration
(`fromEnvironment` / `from_environment`) reads the default estate, the catalog
record named `default` (`defaultEstate` / `DefaultEstate`, §16). Rust's memberwise `new` is always encrypted
(`Encrypted`), so a test host's outcome never depends on the machine's own
configuration directory. Swift's memberwise `init` has no default: every caller
names the source, and also `estateKeyService`, the Keychain service of the estates
directory's key item, which `fromEnvironment` sets to
`MootProductIdentity.Keychain.estateKeyService`. The host hands the same source
(and, on Swift, the same service; on Rust, the same `install_key_backup`) to its
admin engine, so a start and a create settle one key in one place.

**Port gap (Rust, BUG-2):** when the variable is unset or empty, the Rust host
reads `<store-dir>/control.token` and uses its trimmed contents as the control
token (an absent, unreadable or blank file leaves no token). Swift has no
fallback. Whether that fallback becomes contract (in both ports, or recorded as a
divergence) is an open ruling; until it is made the contract default above is
none.

**Port selection.** A non-empty `MOOT_MGR_HTTP_PORT` is explicit: the host binds
exactly that port and `start()` fails when it is busy. (A non-empty value that
does not parse as a port is still explicit and binds `4200` exactly.) Unset or
empty, the host starts at `4200` and hunts upward through the next 100 ports
(`4200`–`4300`), retrying the bind on each candidate rather than probing first,
so there is no probe-then-bind race. The first port that binds is used.

**The `mgr.port` file.** The production host writes the bound port, as decimal
text followed by a newline, to `<config-dir>/mgr.port` (the configuration
directory of §3, beside the daemon's `daemon.port`) after both listeners are up,
so `mootx01 status` and the dashboard find the manager. A write failure is
logged and does not fail the start. The two ports differ in what a failed write
leaves behind: Swift writes a temporary file and renames it, so the old file
survives; Rust writes in place, so a write that fails after the file is opened can
leave it truncated. `stop()` removes the file only when this host's `start()`
wrote it, that is, when its write succeeded, so a failed write means `stop()`
does not remove the file. Removal does not check the file's contents: if another
instance overwrote the path after our write, our `stop()` still removes that
file. Hosts built for tests or embedding maintain no port file unless one is
named.
**Port gap (both ports):** the `serve` entry points never call `stop()` on
termination, so a killed host leaves `mgr.port` behind (BUG-5).

**Start order.** Rust first locks memory (below). Both ports then resolve the
new-estate posture (§16) and settle the estates directory's one key before the
manager's store opens, so a refusal leaves nothing running. Under the encrypted
posture the start obtains the key, creating it when there is none. Under the
plaintext posture it only loads: it creates no key, a directory with no key lets
the start continue without one, and a key that is present but cannot be read still
stops the start, with nothing replaced (R-12). The start never opens, rewrites or
re-keys an existing estate file (S-172 part 2).

*Swift* keeps the key in the Keychain (S-209 item (a)): one generic-password item,
service `ResidentHostConfig.estateKeyService`, account
`KeychainKeyStore.estateAccount(for:)` of the estates directory with symbolic links
resolved (§16, Key custody), no access group. A Keychain add is atomic, and a
duplicate add adopts the existing item, so a key step that fails leaves no key behind.
The encrypted posture calls `loadOrCreateKey(inDirectory:)`: an existing item is
returned; with no item the estates directory is scanned first, and no key is
minted while it holds an encrypted estate (R-78). The plaintext posture calls
`loadExistingKey()`, which never mints. An item that cannot be read (wrong length,
Keychain locked or access denied) stops the start and is left as found (R-12). The
key step throws `StorageError`. Swift keeps no backup record of this key, so R-79
does not apply to it. On a platform with no Keychain an encrypted start fails with
`StorageError.backendUnavailable`, and a plaintext start continues. Tests reach this
custody step through PersistenceKit's `DatabaseKeyStore` with
`InMemoryDatabaseKeyStore`; the host start and its admin share the same in-memory
items (R-326 item 2, S-348 R1, S-350/S-377). Production uses `KeychainKeyStore`.

*Rust* loads the install key from the estates directory, `<estates-dir>/db.key`,
through PersistenceKit (R-36). Under the encrypted posture the host creates the key
only when that load returns `InstallKeyUnrecoverable` and nothing is at the key path
(R-36); under the plaintext posture it creates none, and with nothing at the key
path the start continues without a key. The load's restore runs under either
posture: an absent key file with a good backup record is recreated from it (R-79,
below), even when the posture is plaintext. The create makes
the estates directory, a `0700` backup folder, the key file (created exclusively,
mode `0600`) and the backup record. These custody writes, and the load's recreate
and backup writes below, are made by EstateEncryption and are not atomic: a failed
or raced write while creating a key, recreating one from its backup, or backing one
up can leave a key file (partial or complete) in place, and the next start or
create reports its state with the library's fix-it (§16, Key custody). Any other
load error stops the start with its fix-it message. When the create is refused because an unusable leftover backup
record is in the way (`InstallKeyExists` naming the record), the start reports
the load's fix-it message instead: it says no new key will be made and names the
record. The create writes nothing in that case, except when the record appears
after the create's own check, where the key file is already written. Any other
refusal from the create, including `InstallKeyExists` naming the key path (a key
file that appeared after the load), stops the start with the create's own message.
A directory that holds an encrypted estate and no key file is refused by the create
before it writes anything (R-78). The create refuses on a `*.sqlite` file that
classifies as ciphertext, or on an `estate.json` that records an encrypted estate.
moot-mgr's estates directory holds `<uuid>.sqlite` estates and never an
`estate.json`, so the `.sqlite` case is the one it meets. The start fails
with the create's message, which names the key path, the backup record and the
estate file. The host does not start. A corrupt or
unreadable key file is never replaced (K-2). When its backup record is good, the load
would restore the key from that record; the start refuses that load with moot-mgr's own
text, which names the key file and the backup, because every estate opener reads
`db.key` itself (§16). A link or directory at the key path
fails the start and nothing there is replaced. A good key gets its backup record
written (`$HOME/.mootx01-key-backup`, the registry on Windows; one record per
key directory). An absent key file with a good backup is recreated from it. That
recreate prints one line on stderr, at most once per start, of the form `moot-mgr: restored
the estate key file <estates-dir>/db.key from its existing backup in ` followed by the
backup in its Debug form, for example `Directory("/…/.mootx01-key-backup")` (R-79).
It prints only for that recreate: a usable key file, a key created fresh, and an
unusable key file (which fails the start) print no restore line. Library code prints nothing;
moot-mgr's key step prints it, which the start runs and which an encrypted SQLite
create runs again (§16), so a create that finds the file absent after the start
prints the same line. Swift has no such line: its Keychain item has no
backup record. An
unreadable key file (read error, wrong length) fails the start even when the
backup is good, and the file is left as found: the estate openers read `db.key`
themselves and would treat an unreadable file as no key. Installers and `mootx01`
do not create this key (R-36).
The key custody rules are ESTATEENCRYPTION_SPEC.md §8. Both ports then open the manager's store, bind the HTTP
API (with port hunting), bind the control channel, write `mgr.port`, and (Swift)
launch the retention loop. Rust drives the retention loop from the binary's main
thread (§5).

**Stop.** `stop()` is idempotent. The order of its steps is unspecified. When
it returns, all of these hold:

- the retention loop the host drives is cancelled: Swift cancels its retention
  task without awaiting it, so a pass that had already begun may still be
  running when `stop()` returns; in Rust the binary's main thread drives the loop
  (§5) and the host has no loop of its own to stop;
- the control channel is closed, its socket file removed, its accept thread has
  exited, and every control request accepted before that exit has returned from
  serving it (its read, verb dispatch and reply attempt; the shared wait rule
  below states the limits). Swift clears its running flag, attempts `shutdown(SHUT_RDWR)` before
  close, removes the socket file, and waits for the per-start thread's actual
  completion off the cooperative pool. Its listener is nonblocking and polls
  readiness with a 20 ms idle wait, checking the running flag before accept.
  Exit does not depend on shutdown waking accept or on the socket
  pathname still naming that listener: there is no self-connect wake. Each
  accepted connection is registered with the start's request group on the accept
  thread before its task is spawned, so a request that races a stop is counted.
  Once the accept thread has exited, `stop()` waits for that group to empty (a
  `DispatchGroup.notify` continuation, so no cooperative thread blocks); a task
  leaves the group only after its serve has returned and its descriptor is closed. A `start()` that runs while a
  stop is still waiting is a no-op, because that generation is still recorded.
  The first concurrent stop retains ownership of the listener descriptor and
  closes it only after both waits, preventing reuse while the accept thread can
  still use it. Rust clears its running flag and joins the accept thread, which
  owns the nonblocking listener and drops it on exit, then removes the socket
  file. Its accept loop checks the running flag before each nonblocking accept and
  serves whatever that accept returns, so a connection the accept returns after a
  stop clears the flag is served, not dropped, as Swift serves it. A concurrent
  Rust `stop()` blocks on the same accept-thread handle until that join ends;
- `mgr.port` is removed when `start()` wrote it: a port file is configured and
  its write succeeded. The removal does not check the file's contents, so a file
  another instance wrote over the path after our write is removed too;
- the HTTP listener is closed;
- the store is closed.

**Shared wait rule (control channel, both ports).** `stop()` returns only after
the accept thread has exited and every control request accepted before that exit
has returned from serving it: its read, verb dispatch and reply attempt. No
accepted verb is still running when `stop()` returns. Rust gets this because it
serves each accepted connection inline on the accept thread, so the join waits for
each serve to return; Swift gets it from the per-start request group. A concurrent
`stop()` observes the same completion in both ports. The rule establishes that
serving has ended, not that a reply was delivered: a failed read returns with no
reply, Rust does not check its reply's write or flush results, and on Windows an
expired read can keep its pipe after serve returns (§15). No reply is promised for
a request whose read failed. The rule covers accepted control-channel requests only. It does not drain HTTP read-plane
connections (§13) or a retention pass. Only the request read is bounded by the 2 s
deadline (§15). Dispatch, reply writes and `stop()` as a whole have no total
deadline, so neither the whole request nor `stop()` has a 2 s completion bound.

During shutdown a reader may briefly see `mgr.port` present for a listener that
has closed, or absent while the listener still answers. Readers must treat
`mgr.port` as advisory, which BUG-5 already requires: no `serve` entry point
calls `stop()`, so a killed host leaves a stale file. The removal rule has one
residual: a file another instance wrote over the path after this host's
successful write is removed by this host's `stop()`.

**Memory locking (Rust, Unix).** At start the Rust host raises
`RLIMIT_MEMLOCK` to unlimited and calls `mlockall(MCL_CURRENT | MCL_FUTURE)`, so
decrypted estate content held in RAM stays out of swap. When the limit cannot
be raised it locks only current pages (`MCL_CURRENT`) and never requests
`MCL_FUTURE`, which could fail later allocations. A failure is non-fatal and is
reported on stderr. Windows applies no process-wide lock. The Swift port does
not lock memory.

**What `serve` prints on stderr.** A failed start prints the fatal line of §7,
`moot-mgr: cannot start resident host: <detail>`, in both ports, and exits `1`;
Rust sends the same line to the Windows Event Log. Every start refusal above
reaches the operator that way, so a path a refusal's text names (the key path,
the backup record, the estate file) prints with the configured path that holds it
replaced, for example `[private-path]/db.key`. The other stderr lines are not
fatal lines and carry no redaction:

| Line | Port | When |
|---|---|---|
| `moot-mgr: restored the estate key file <estates-dir>/db.key from its existing backup in <backup>` | Rust | the key step recreates an absent key file from its backup record (R-79, above) |
| `moot-mgr: mlockall failed (<os error>); RAM swap-protection off (estate data is still encrypted at rest)` | Rust, Unix | memory locking fails (above) |
| `moot-mgr: port <n> busy; hunted to <port>` | Rust | port hunting moves off the default port |
| `moot-mgr: cannot write port file <path>: <error> (continuing)` | Rust | the `mgr.port` write fails (above) |
| `moot-mgr: resident host serving (HTTP :<port>)` | Rust | the start succeeded |
| `moot-mgr: warning: could not chmod stats store dir to 0700: <error>` | Rust, Unix | the store open cannot set its directory's mode (§3) |
| `moot-mgr: failed to persist prefs to <path in Debug form>: <error>` | Rust | the prefs sidecar cannot be written when a retention window or topology default view is saved (§5; `manager_prefs.rs:76`); the best-effort save can run through the control plane or a direct library call, and prints the prefs path without redaction |
| `moot-mgr: worker thread spawn failed: <error>` | Rust | the HTTP listener cannot start a connection's worker (§13) |

Swift prints its success line, `moot-mgr resident host running — HTTP
127.0.0.1:<port>, control UDS <socket path>`, on stdout.

## 13. HTTP read plane

The HTTP listener binds `127.0.0.1` only; off-host peers cannot reach it. The
read routes are unauthenticated. The routes in the table below return metadata:
counts, enums, ISO-8601 timestamps, UUIDs and classification codes. They may
also carry the names of wings and rooms that are not hidden, so the topology
view can label what it draws (R-354). A wing, room or chest group has no
sensitivity tier of its own: GLK marks it `hidden` when no live drawer under it
is bulk-exportable, and then writes no name (S-517). No topology level carries a
hidden container's name, even when the snapshot holds one, and a container whose
snapshot entry has no `hidden` reads as hidden. Chest groups are unnamed
(R-361), drawers carry no name, and a drawer's `udcCode` crosses only when its
`sensitivity` is `normal` or `elevated` (§11). Observer
timestamp text follows PersistenceKit ISO8601: half-up millisecond rounding,
proleptic Gregorian calendar, and clamping to years 0001-9999. No memory
content crosses the routes in the table. The Community features of §17 are not
on this unauthenticated plane: a §17 route that changes state passes §14's gate,
and no §17 route that returns record text is served unauthenticated (§17.1).
`GET /api/lane` (feature 1, both ports) is served on this plane, ungated past the
request gate, because it returns no record text: a state code,
a refusal code from a fixed list, a retry delay and a timestamp (§17.1, §17.2).
It serves the last result of §14's lane check from a cache and never calls the
daemon, so a read sends nothing over the lane.

### Routes

| Route | Swift | Rust | Payload |
|---|---|---|---|
| `GET /api/server` | yes | yes | Store totals, store health, uptime, process metrics, per-dropbox summary, capabilities; `rpc_count` and `connections` are the latest `server.rpc_count` and `server.connections` samples truncated toward zero: NaN gives 0, +infinity and values above Int64.max give Int64.max, -infinity and values below Int64.min give Int64.min |
| `GET /api/estates` | yes | yes | Per-estate summaries plus the admin section (below) |
| `GET /api/config` | yes | yes | `monitoringEnabled`, `retentionSeconds` (effective window), `retentionCutoff`, `topologyDefaultView` (the dashboard's default topology view id, `b` unless set; §5, §14) |
| `GET /api/graph` | yes | yes | Topology (§11); query `estate`, `level` (absent or `full`: the full payload; `wings`, `wing`, `room`: the topology-v4 levels; anything else `400`), `focus` (the wing or room id `wing` and `room` require) |
| `GET /api/topology/estates` | yes | yes | Per-estate topology counts, wire shape `topology-v4` (below) |
| `GET /api/events` | yes | yes | The newest 100 events, one-shot JSON |
| `GET /api/events` as SSE | yes | yes | Live tail (below) |
| `GET /api/lexicon` | yes | yes | ARIA grammar and LatticeLib metadata; no store access |
| `GET /api/lattice` | yes | yes | Lattice addresses proxied from the daemon (below) |
| `GET /api/review` | yes | **no** | Review summary (below). **Port gap:** BUG-1 |
| `GET /api/perf-health` | yes | **no** | Performance-health indicator (below). **Port gap:** BUG-1 |
| `GET /api/lane` | yes | yes | The last manager-lane result: `{state, error?, retryAfterSeconds?, checkedAt?, automatic}` (§14) |
| any other `GET` | allow-list | allow-list | Dashboard assets |

The asset allow-list is the fixed names `/`, `/index.html`, `/app.css`,
`/app.js`, `/three.min.js` and `/OrbitControls.js`, plus every module
`DashboardAssets/atlas.list` names, each at `"/" + entry` (`/atlas/<name>.mjs` or
`/area/<name>.mjs`, `text/javascript; charset=utf-8`). Nothing else under
`/atlas/` or `/area/` is served. A
query suffix is stripped before matching. There is no directory mapping, so no
path can traverse the filesystem; anything off the list, including an unknown
`/api/*` path, is `404`. The `404` body differs by port: Swift sends
`application/json` `{"error":"not_found"}`; Rust sends `text/plain` `not found`.
**Port gap:** BUG-14. A payload builder failure is `500 {"error":"internal"}`.

`/api/estates` returns the manager's event-derived per-estate rows in `estates`
and a separate optional `admin: {hosted: [...]}` section. `admin.hosted` is the
union of the local `EstateAdmin` entries (§16) and the daemon's
`/api/admin/estates` entries, not a choice between the two sources:

Local admin rows use uppercase hyphenated `estateUUID` in both ports (S-103/S-107).
Daemon UUID text belongs to the daemon and is preserved unchanged; only union
matching folds ASCII case.

1. Keep local entries in their current order. If a local `estateUUID` matches
   a daemon entry by ASCII case-insensitive comparison, replace the **whole**
   local entry with that daemon entry, including the daemon's UUID text, name,
   kind, backend, mount state and duty state.
2. Append daemon-only entries in the daemon's order. Do not re-sort the union
   by UUID. For duplicate daemon UUIDs, the first daemon row wins a local match;
   unmatched daemon rows, duplicates included, are appended in daemon order.

An unavailable, refused or undecodable daemon section leaves the local section
unchanged. Both ports refuse non-200 responses (including unfollowed 3xx) and
responses whose body reaches the 10 MiB cap; both ports count body bytes only,
and Rust separately bounds its status line and headers at 64 KiB (Daemon proxy
below). An older daemon that omits
`dutyState` still decodes and participates in the same union: local-only entries are unchanged, and a matching daemon row
still replaces the whole local row with no duty state. If just one source is
present, keep it unchanged; if both are absent, `admin` is absent. A present
empty section remains present as `{"hosted":[]}`. Both resident hosts always
wire a local engine; only Swift permits an API constructed without one.

Entries carry `estateUUID`, `estateName`, `kind`, `backend`, `mountState` and
optional `dutyState`. The daemon's duty vocabulary is `notStarted`, `starting`,
`running`, `stopped`, `unhosted`; strings pass through unchanged, without
validation or remapping. Local-only rows and older daemon rows have no duty
state (`nil` / `None`), omitted from JSON. Absence means **unknown**, not
`unhosted`; the shared dashboard shows `—` beside the mount-state badge.
The duty badge carries `aria-label="duty: unknown"` when absent and
`aria-label="duty: <state>"` when present (`DashboardAssets/app.js:692`).
Daemon rows widen the reflected `backend` vocabulary to `SQLite`, `PostgreSQL`,
`InMemory`, `closed`, and `mountState` to `mounted`, `quiesced`, `draining`,
`unmounted`, `closed`. A no-longer-open estate reports `backend: "closed"` and
`mountState: "closed"`; the daemon fixture permits `unmounted`, though neither
port currently emits it. These vocabularies follow
`packages/kits/AriaMcpKit/Tests/Conformance/aria_admin_estates_shape.json`; they
do not add provision backends to the local admin plane.

The public merge helpers are Swift
`EstateAdminPayload.merged(local:daemon:)` (`EstateAdminPayload.swift:26`) and Rust
`merge_admin_sections` (`admin_payloads/merge_admin_sections.rs:10`, re-exported by `lib.rs:84-87`).
`/api/estates` invokes them at `HTTPReadAPI+Routing.swift:40` and
`http_read_api/server_route.rs:37`, and `/api/topology/estates` at
`HTTPReadAPI+TopologyEstates.swift:14` and `http_read_api_topology_estates.rs:15`.

### `GET /api/topology/estates` (wire shape `topology-v4`)

`{"wireShape":"topology-v4","estates":[...]}`: one row per entry of the merged
`admin.hosted` list `/api/estates` serves, in the same order; no list gives
`"estates":[]`. Each row carries `id` (that entry's `estateUUID`, as listed),
`label` (its `estateName`), `primary` (true for the first row only) and
`structurePending`. When the estate's latest topology snapshot can be counted,
the row also carries `drawerCount` (nodes whose `nounType` is 0), `wingCount`
and `roomCount` (the lengths of `wings` and `rooms`, 0 when absent),
`communityCount` (the length of `communities`, 0 when absent), `edgeCounts`
`{"tunnel","kgFact","lattice"}` (edges typed `tunnel`, `kgFact` and `nmf_bond`;
an edge of any other type, or none, is not counted) and `generatedTs` (the
snapshot's, absent when it has none). The snapshot is looked up by the
ASCII-uppercase of `id`, the key the governor writes rows under. No snapshot, a
failed store read, an undecodable snapshot or one marked
`"structurePending": true` gives a pending row: `"structurePending": true` with
the six count keys omitted (not null), and the route still answers `200`. A
failed `/api/estates` read is `500`. Only ids, the estate name `/api/estates`
already serves, counts and timestamps cross (R-354).

This wire shape, with the `/api/graph` topology-v4 levels (§11), is the
documented contract for the topology views and for Mootx01-App, which reuses it
(MOOT_MGR_INTERFACE §6). Views `a` and `b` read it first (§11, Topology views).

### Request gate (DNS rebinding and CSRF)

Every request passes the same gate, whatever its method, before routing. On
`GET /api/events` with an SSE request the gate also runs before the SSE upgrade.
The checks run in this order, and the order is contractual. A header name that is
not a token never reaches the gate (Request head encoding, below):

1. **Host.** A `Host` header that is present and not empty after trimming must be
   a loopback host, else `421 {"error":"misdirected_request"}`. The value is
   trimmed of SP and HTAB only and lowercased before the test. Loopback is `127.0.0.1`, `localhost`
   or `[::1]`, followed by nothing or by `:` and one or more ASCII digits. So
   `[::1]evil`, `localhost:`, `127.0.0.1:abc` and an unbracketed `::1` are
   refused. An absent or empty `Host` is allowed (curl, native clients). A
   rebinding attack uses a non-loopback name that resolves to `127.0.0.1`; the
   browser sends that name as `Host`, so the check refuses it.
2. **Origin.** An absent or empty `Origin` is allowed. Otherwise it must be an
   exact loopback origin (§14), else `403 {"error":"forbidden_origin"}`. This
   blocks CSRF from other local pages.
3. **Body.** A body that is truncated is `413 {"error":"payload_too_large"}`.
   The rule is stated under Body cap below.

The verb handlers do not repeat the Host or Origin checks. No response from
either port carries `Access-Control-Allow-Origin`, so a cross-origin page cannot
read a response even when the request passes the gate.

### Request head encoding

The request head is the request line and the headers, up to the blank line that
ends them. One rule covers both listeners: the entire head must be valid UTF-8,
header values included. Head decoding runs before the request gate, so a head
that contains bytes which are not valid UTF-8 gets no response at all: the
connection closes with zero response bytes, and nothing is routed, gated or
applied. The body is not decoded and is not covered by this rule. Rust decodes
the head with `String::from_utf8`, which refuses malformed bytes rather than
substituting replacement characters. Percent-decoding of the path is a separate
step and is not covered by this rule.

A header name that is not an RFC 9110 token (one or more ASCII letters, digits or
``!#$%&'*+-.^_`|~``; U+00A0 and U+212A are not tokens) is handled the same way, in
both ports and before the request gate: no response, the connection closes, and a
valid request on a new connection is still served. It is not a gate step and has no
status code. Rust `read_request` returns `None` for it.

The Swift head decode is outside this zone: `LoopbackHTTP`'s `HTTPRequest.parseHead`
(`HTTPRequest+ParseHead.swift:17`, which gives every refusal as 400 at `:21`, over
`parseHeadThrowing` at `HTTPRequest+ParseHeadThrowing.swift:24`) refuses an undecodable
head with 400. The Swift
listener is this zone's `HTTPReadAPI` (`HTTPReadAPI+Connection.swift`): it reads through
`HTTPRequest.read` (:45), which turns that refusal into nil, and `serve` closes the
connection with no reply (:52). The no-response
behaviour is pinned against the current Swift listener by
`nonUTF8RequestHeadGetsNoResponseInTheRequestLine` and
`nonUTF8RequestHeadGetsNoResponseInAHeaderValue` (`ControlChannelParityTests.swift`).
Each sends one head whose request line, or header value, is not valid UTF-8 and
checks that a valid `/api/server` request is still served after it. The Rust
listener is pinned by `non_utf8_request_head_gets_no_response_in_the_request_line`
and `non_utf8_request_head_gets_no_response_in_a_header_value` in
`tests/integration/http_gate_tests/non_utf8_head.rs`. The non-token name rule is pinned by Swift
`nonTokenHeaderNameGetsNoReplyAtTheWire`, `nonTokenHeaderNameWithForeignHostGetsNoReply`
and `nonASCIIFieldNamesGetNoReply`, and by Rust
`non_token_header_name_gets_no_reply_at_the_wire`,
`non_token_header_name_with_foreign_host_gets_no_reply` and
`non_ascii_field_names_get_no_reply`.

The head must also be well formed, and a malformed head gets no response in the
same way. Only CRLF ends a line. The head is refused when it holds a bare CR or
LF in any line, a header line that starts with SP or HTAB (obs-fold, RFC 9112
§5.2), a header line whose colon has an empty name before it, or SP or HTAB
between the name and the colon (RFC 9112 §5.1), a header name that is not an RFC 9110
token (ASCII letters, digits and ``!#$%&'*+-.^_`|~``; U+00A0, U+212A, any other
non-ASCII character or a delimiter such as `(`, `@`, `/` or `"` fails), a `Content-Length` value that is
not `1*DIGIT` after the SP/HTAB trim, or a `Content-Length` repeated with
differing values (RFC 9112 §6.3). A header line with no colon is
ignored. Header names are kept as written, with only ASCII A-Z folded to a-z
for matching. In Swift, LoopbackHTTP's read returns nil for such a head
(LOOPBACKHTTP_SPEC §7, S-689) and moot-mgr closes the connection unanswered; the
Content-Length rule is LoopbackHTTP's `ContentLength.parse` and the header loop in
`HTTPRequest+ParseHeaders.swift`. In Rust, `read_request` returns `None` through
`has_malformed_head_line` (`http_read_api_head_line_check.rs`), for a non-token name
through `is_token` (`http_read_api_header_name_check.rs`), and for the
Content-Length cases through `parse_content_length`
(`http_read_api_content_length.rs`) and a comparison with the earlier value. The request line is split on SP only; a
TAB, VT, FF or U+00A0 is part of the token beside it. The pins are Swift
`HTTPRequestGateHeadRefusalTests` (`malformedHeaderLinesAreRefused`,
`bareCRorLFInHeadIsRefused`, `nonASCIIFieldNamesGetNoReply`) and
`HTTPRequestGateHeaderNameTests`, and Rust `http_gate_head_refusal_tests.rs`
and `http_gate_header_name_tests.rs`, in each port's integration group. The
Content-Length cases are pinned by Swift `HTTPRequestGateContentLengthTests`
(`absentOrAgreeingContentLengthRunsTheVerb`, 2 cases, and
`invalidOrDifferingContentLengthGetsNoReply`, 3 cases) and Rust
`http_gate_content_length_tests.rs`
(`absent_or_agreeing_content_length_runs_the_verb` and
`invalid_or_differing_content_length_gets_no_reply`), and for the Rust value rule
by the 22 rows of `http_read_api_content_length_tests.rs`, twins of LoopbackHTTP's
CL-1 to CL-22. Each no-response pin checks that a valid `/api/server` request is still served after
it.

### Body cap

Both ports read at most 64 KiB (65536 bytes) of request body: Swift
`MootMgrMaxBodyBytes`, Rust `MAX_BODY_BYTES`. A declared `Content-Length` above
the cap, or a body that falls short of its declared length (end of stream,
timeout or read error), is `413 {"error":"payload_too_large"}`, returned after
the Host and Origin checks. An absent `Content-Length` counts as 0 and is not
truncated. A `Content-Length` value that is not `1*DIGIT` (RFC 9110 §8.6) after an
SP and HTAB trim (ASCII digits only, no sign, within Swift `Int` and Rust `i64`),
or a `Content-Length` repeated with differing values (RFC 9112 §6.3), gets no
response and the connection closes, as for a malformed head (Request head
encoding); repeats that agree (`5`, `005`) are accepted. A declared length of exactly the cap is not
refused. This 413 is the HTTP body rule only; the 64 KiB line limit on the local
control channel is a separate rule (§15).

After the Rust host writes its reply it drains the unread request bytes
(`drain_unread`: up to `DRAIN_MAX_BYTES`, 1 MiB, or `DRAIN_WINDOW`, 2 seconds,
whichever comes first). The drain keeps the close from resetting the reply
before the peer has read it. An SSE stream that ran closes with no drain, as in
Swift; a `503` stream refusal is drained like any reply.

### Connection cap

At most `MOOT_MGR_HTTP_MAX_CONNECTIONS` connections are served at once
(default `16`, clamped to `1`–`1024`). The accept thread checks the cap without
blocking; a connection over the cap is answered
`503 Service Unavailable` with `Retry-After: 1` and body
`{"error":"service_unavailable","retry_after":1}`, then closed, **before any
request parsing or auth check**. An admitted connection holds its slot until its
handler exits, and the slot is released exactly once on every path: normal
completion, read timeout, disconnect, and (Rust) a failed worker-thread spawn.
Each admitted connection has a 30-second read timeout. **Port gap:** Swift and
Rust parse a negative value differently (BUG-6).

### Server-Sent Events: `GET /api/events?stream=1`

A `GET /api/events` whose `Accept` header contains `text/event-stream`, or whose
query has a `&`-separated parameter exactly `stream=1` (`stream=10` and
`xstream=1` do not count), opens a live tail instead of the JSON snapshot. In
both ports the stream:

- passes the request gate (§13) before the upgrade, so a non-loopback `Host` is
  `421 {"error":"misdirected_request"}`, a non-loopback `Origin` is
  `403 {"error":"forbidden_origin"}` and a truncated body is `413`, with no SSE
  head written;
- is capped at 8 concurrent streams per server (else
  `503 {"error":"sse_capacity_exceeded"}` and the connection closes); a stream's
  slot is freed however it ends;
- writes the head `HTTP/1.1 200 OK`, `Content-Type: text/event-stream`,
  `Cache-Control: no-cache`, `Connection: keep-alive` once;
- polls the store every second for up to the newest 200 events and sends each
  event newer than the last one sent, oldest first, in the `GET /api/events`
  event shape (§11): the event JSON split into lines on CRLF, LF or CR, each
  line written as `data: <line>\n`, then `\n`;
- ends after 3600 seconds, when a write fails (the peer hung up), when a store
  read fails or when the server stops. The browser's `EventSource` reconnects.

Neither port sets a write timeout on a stream, so a reader that stops reading
keeps its slot until the deadline (or a failed store read, or the host stopping), and past it while a write is blocked
(MOOT_MGR_INTERFACE.md, Known gaps, BUG-22). The shared dashboard
opens `EventSource("/api/events?stream=1")`.

### `GET /api/review` (Swift)

`{pending, estateCount, captureCount, recentEvents}`: the number of distinct
estates in the event rows, the number of events whose kind is `capture`, and the
newest 20 events in the `GET /api/events` shape. `pending` is `true`, with zero
counts, only when the manager has no open store. **Port gap:** BUG-1.

### `GET /api/perf-health` (Swift)

The daily performance-health indicator that the estate performance-health duty
writes into the stats store as eleven `neuronkit.perf_health.*` metrics.
Optional `?estate=<uuid>` filters to rows whose `estate` tag matches. Payload
`{pending, estate, latestSample, trend}`:

- `latestSample`: the newest value of each of the eleven metrics (ingest
  p50/p95, vector/novel/dreamt cycle p50/p95, novel and dreamt unbounded counts,
  ingest sample count), stamped with the `ingest_p50_ms` row's time; absent when
  no sample exists.
- `trend`: the ingest-p50 series, oldest first, capped at the newest 366 points.

The store query is bounded to the store's named-query row cap, newest rows
first. Display only: no alert thresholds, no general query surface. **Port
gap:** BUG-1. The shared dashboard calls this route.

### Daemon proxy: `/api/lattice` and the admin section

Both reads move onto the manager lane (§17.1, R-358). **Port gap (both ports):**
not built. moot-mgr can connect to the lane in both ports (§14), but both still
send these reads to the daemon's port with no password, as described below.

`GET /api/lattice` and the `/api/estates` daemon admin source proxy the resident
daemon's `GET /api/lattice` and `GET /api/admin/estates`. Both ports accept an
optional per-instance daemon base, forwarded from `ResidentHostConfig` (§12).
An explicit base serves both proxies and never falls back to the environment,
`daemon.port` or the loopback default on parse or request failure.

- **Swift:** `init(config:daemonBase:)` (`MootManager.swift:139-144`) resolves
  one base per manager at initialization: an explicit `daemonBase` verbatim,
  else `ARIA_MCP_API_BASE` (an `http://host:port` URL), else
  `http://127.0.0.1:4242`. Later environment changes do not alter an existing
  manager's base.
- **Rust:** `MootManager::with_daemon_base(config, daemon_base: Option<String>)`
  (`manager/moot_manager_lifecycle.rs:21-34`) stores the base; `new(config)` delegates with `None`
  (`manager/moot_manager_lifecycle.rs:13-15`). `estates_payload` and `lattice_payload` pass the stored base
  (`manager/moot_manager_estates_payload.rs:118`, `manager/moot_manager_lattice_payload.rs:19`)
  to `proxy_admin_estates(daemon_base: Option<&str>)`
  (`manager/proxy_admin_estates.rs:14`) and `proxy_lattice_snapshot_with`
  (`manager/proxy_lattice_snapshot_with.rs:22`), respectively. The public
  `proxy_lattice_snapshot(daemon_base: Option<&str>)` (`manager/proxy_lattice_snapshot.rs:11`) delegates to the
  latter with `LatticeFdc`. Private `daemon_addr` (`manager/daemon_addr.rs:3`) parses `Some` without
  fallback. With `None`, `daemon_client::resolved_addr()`
  (`daemon_client/resolved_addr.rs:12-24`) reads `ARIA_MCP_API_BASE` on each proxy call,
  then the daemon's bound port from `<config-dir>/daemon.port`, then `4242`
  if neither source yields an address.

**Port gap (BUG-3):** without an injected base, Swift reads the environment only
at manager init and does not read `daemon.port`; Rust re-reads the environment
and port file per call. Swift therefore misses a daemon that hunted off 4242
unless its base is configured.

The two ports parse explicit bases and `ARIA_MCP_API_BASE` values differently.
**Port gap (Rust, BUG-13):**

- Swift appends the route path to the raw value and lets `URLSession` resolve
  it, so a host name such as `http://localhost:4242` works.
- Rust accepts only `http://<host>:<port>` with an explicit non-zero port, then
  connects to `<host>:<port>` parsed as a socket address, which takes an IP
  literal only. A host name such as `localhost` parses as a base URL but never
  connects, so every proxy request degrades.
- A value Rust cannot parse (no `http://` prefix, no port, a zero port) is
  ignored only on the `None` / environment path: Rust falls back to
  `daemon.port` and then `4242`. An explicit `Some` value that fails parsing
  instead returns the degraded result with no fallback: a pending, empty
  lattice payload or `None` from the admin proxy (the route retains local rows).
  Swift uses an explicit base verbatim, with no fallback, and degrades if the
  appended URL cannot be formed or the request fails.

Tests that inject a base do not consult the daemon environment. Rust uses
`common::closed_loopback_daemon_base()` (`tests/common/mod.rs:37-48`) for
closed-base tests and the shared recording `DaemonStub`
(`tests/common/daemon_stub.rs:83-134`) for routed vectors. The
`serial::DaemonBase` guard (`tests/serial/mod.rs:33-60`) is now used only by
`proxied_routes_reach_environment_daemon_base` (`tests/integration/http_control_tests/read_endpoints.rs:89`)
to test `None` / environment resolution, and
`unparseable_daemon_base_does_not_fall_back_to_environment`
(`tests/integration/manager_tests/daemon_proxy_tests.rs:71`) to prove that an explicit invalid base never
reaches the environment's stub. It holds the global lock and restores the
previous value on drop, including unwinding. Other injected-base tests need no
such lock. Swift's `closedLoopbackDaemonBase()` lives in the shared
`closedLoopbackDaemonBase.swift:15-40` helper.

Both proxies in both ports accept only HTTP `200`. Redirects are not followed:
3xx is delivered as a final response and refused. Swift uses one shared
`fetchARIAData(from:cap:session:)` (`MootManager+ARIAProxy.swift:51-70`) for the admin-estates fetch
(`MootManager+EstatesPayload.swift:107`) and lattice fetch (`MootManager+LatticePayload.swift:41`); its
redirect-refusing session delegate is at `MootManager+ARIAProxy.swift:20-29`. Rust uses
`daemon_client::get` (`daemon_client/get.rs:13-15`), which
delegates to the core `get_capped` (`daemon_client/get_capped.rs:18-41`), for both proxies. `get_capped` hands the
socket to `read_capped_response` (`daemon_client/read_capped_response.rs:18-78`), which refuses non-200 at `:52`.

Each proxy request has one total 3-second budget and a 10 MiB response cap. The
budget covers connect, the status line and headers, and the body together. No read
restarts it, so a daemon that trickles bytes is cut off at 3 seconds in both ports.
Swift's `ariaSession` (`MootManager+ARIAProxy.swift:39-44`) sets 3 s request and resource
timeouts, and the resource timeout is the total bound. Rust holds one deadline per
request (`TIMEOUT` at `daemon_client/timeout.rs:5`, `deadline` at `daemon_client/get_capped.rs:24`) and re-arms every
socket call with the time remaining, so the reads inside the head and body parsers
share the same budget.

A response is refused when its counted body bytes **reach** the cap (`>=`, not just `>`).
Both ports count **body bytes only**. Swift (`MAX_PROXY_RESPONSE_BYTES`,
`MootManager+ARIAProxy.swift:17`) refuses early on Content-Length at or above the cap,
and bounds the streamed `bytes(from:)` read even without that header
(`:62-68`). Rust (`MAX_PROXY_RESPONSE_BYTES`, `daemon_client/max_proxy_response_bytes.rs`) reads the
body through a bounded `take` in 8 KiB chunks inside `read_capped_response` (called by `get_capped`) and refuses `body.len() >= cap`. The
boundary is exact in both ports under Content-Length and close-delimited framings:
with C the cap (10 MiB), a body of C-1 bytes (10 MiB minus one byte) is accepted
byte for byte, and a body of C bytes is refused. The status line and headers are not counted toward
the cap. Rust bounds them separately, at 64 KiB inclusive through the CRLFCRLF
terminator (`MAX_PROXY_HEADER_BYTES`, `daemon_client/read_capped_response.rs`), a per-stack heap
bound that is not part of the cross-port contract. Swift's URLSession header limit
is likewise a per-stack heap guard, not part of the cross-port contract; this spec
states no numeric Swift header value.

Swift's internal `fetchARIAData(from:cap:session:)` accepts a body-byte `cap` parameter
whose default is the internal `MAX_PROXY_RESPONSE_BYTES` (10 * 1024 * 1024).
Both production callers omit `cap:` and `session:`, retaining that 10 MiB limit
and the shared 3 s session. The four raw-byte tests use a 64 KiB cap and an
ephemeral session with the same redirect-refusing delegate and generous timeouts
(S-370), assert the 10 MiB default, and require the internal, `Equatable`
`ARIAProxyError.responseTooLarge` at the cap; a timeout is not a cap refusal.
The Rust port has the same seam: the private `read_capped_response(reader, cap, remaining)`, where `remaining` returns the time left in the request budget (`get_capped` passes `remaining_timeout` on its deadline; the tests pass a fixed budget).
`get_capped(host, port, path, cap)` is the internal `pub(crate)` core of `get`
and calls it on its socket, and `get` is `get_capped` at
`MAX_PROXY_RESPONSE_BYTES` with any error mapped to `None`. Its four raw-byte
boundary vectors run `read_capped_response` over in-memory bytes at a 64 KiB cap, with that fixed budget, and require `Err(ProxyGetError::ResponseTooLarge)`
at the cap. `ResponseTooLarge` is a distinct variant that `Timeout` and the other
failures do not share, so a timeout is not a cap refusal there either. A Rust
test asserts the 10 MiB constant and the 3 s `TIMEOUT`. Neither seam is public
API in either port.

A refusal, transport failure or decode failure leaves `/api/estates` with its
local admin rows only; `/api/lattice` degrades to
`{"addresses":[],"pending":true}`. On success the lattice proxy serves the
daemon's addresses with FDC labels and `pending:false`.

## 14. HTTP control plane

`POST /api/control/<verb>` on the same loopback listener. In Swift the `lane/*`
verbs also connect moot-mgr to the daemon's manager lane (§17.1); the dashboard's
Daemon lane view calls them with the control token the user types, and only on
a button press; the Topology view's Make-default button calls
`topology/default-view` the same way (§11). Each request first
passes the request gate of §13 (header names, then Host, then Origin, then body), which runs for
every method. Then it passes items 1 and 2 below, in this order, before any verb
runs:

1. **Origin.** The request gate's Origin check, applied to every request, not
   only control `POST`. An absent or empty `Origin` (curl, same-origin fetch) or
   an exact loopback origin is accepted: scheme `http` or `https`, host
   `127.0.0.1`, `localhost` or `[::1]`, followed by nothing or `:<digits>`.
   Anything else, including `http://localhost.evil` or a path suffix, is
   `403 {"error":"forbidden_origin"}`. This blocks CSRF from other local pages.
2. **Bearer token.** `Authorization: Bearer <token>` must equal the configured
   control token. The comparison folds every byte difference into one
   accumulator, so its time does not reveal the first mismatch (constant-time
   over equal lengths; a length mismatch fails first). A configured token shorter
   than 16 characters closes the surface: every request is
   `401 {"error":"unauthorized"}`. A missing or wrong token is also `401`.
   The scheme word `Bearer` is matched without regard to ASCII case in both
   ports (RFC 9110 §11.1).
   **Port gap (BUG-15):** the ports count length differently. Swift counts
   characters (grapheme clusters) for the 16 minimum and the length pre-check;
   Rust counts UTF-8 bytes. For an ASCII token the two agree. For a non-ASCII
   token they can disagree on whether the surface is open: a token of 8
   two-byte characters is 16 bytes, so Rust accepts it as a credential and
   Swift closes the surface. The equality itself is a byte comparison in both
   ports.

The verb's result is the response body; the status is `200` when the result's
`ok` is true and `400` otherwise. Verbs:

| Verb path | Body | Result |
|---|---|---|
| `/api/control/monitoring/on` | none | `{ok, detail:"monitoring: ON"}` (§4) |
| `/api/control/monitoring/off` | none | `{ok, detail:"monitoring: OFF"}` (§4) |
| `/api/control/retention` | `{"seconds":N}`, N > 0 | `{ok, detail:"retention: Ns"}` (§5); else `invalid retention seconds`. **Port gap:** a fractional N is truncated by Swift and rejected by Rust (BUG-11) |
| `/api/control/topology/default-view` | `{"view":"<id>"}`, a known view (`b` or `a`) | `{ok, detail:"topology default view: <id>"}`, stored in memory and in the prefs sidecar (§5) and served as `topologyDefaultView` on `/api/config`; a missing, non-string or unknown view is `{ok:false, detail:"unknown topology view"}` and stores nothing |
| `/api/control/estate/provision` | `EstateAdminRequest` | `EstateAdminResult` (§16) |
| `/api/control/estate/quiesce` | `EstateLifecycleRequest` | `EstateAdminResult` |
| `/api/control/estate/drain` | `EstateLifecycleRequest` | `EstateAdminResult` |
| `/api/control/lane/setup` | `{"code","password"}`: the setup code the mootx01 app shows and the new password (first connect, or reset; S-522 items 1-2) | `LaneControlResult`, below |
| `/api/control/lane/connect` | `{"password"}` | `LaneControlResult` |
| `/api/control/lane/status` | none | `LaneControlResult`: re-proves the held credential; `needs_password` when moot-mgr holds none |
| any other `/api/control/*` | | `{ok:false, detail:"unknown control verb"}` |

A malformed admin body yields `ok:false` with `malformed admin request body: …`.

**Lane verbs (Swift only).** The reply, `LaneControlResult`, is
`{ok, state, error?, retryAfterSeconds?}`:

- `state` is `connected`, `needs_password` or `refused`; `ok` is true for the
  first two, so they answer `200` and `refused` answers `400`.
- `error`, on `refused`, is one of `lane_not_running` (no lane port
  published), `lane_unreachable`, `password_too_short` (a new password under
  12 characters, refused by moot-mgr before it derives anything or calls the
  daemon), `password_not_set`, `unauthorized` (the daemon refused the proof: a
  wrong password), `setup_refused`, `throttled`, `busy`, `unavailable`,
  `bad_response`, `weak_verifier` (a server-first message whose iteration
  count is not exactly 600,000), `daemon_not_verified` (the server signature
  did not check), `credential_stale` (the daemon's salt or iteration count
  changed), any other refusal code the daemon sends (for example
  `bad_verifier` or `exchange_invalid`; `refused` when it sends none), and
  `invalid_request` for a malformed body.
- `retryAfterSeconds` is the daemon's `Retry-After` on `throttled` or `busy`,
  when it sent one. Nothing retries on its own, except Swift's automatic
  connection check (§17, feature 1; S-555, S-573), which waits at least that
  long.

The lane's wire and refusals are mootx01's (MOOTX01_CLI_INTERFACE §5.6). moot-mgr
proves the password with SCRAM-SHA-256 and never sends it (S-527 item 1): the
password is NFC-normalized and encoded as UTF-8 on setup and on every connect,
the SCRAM username is empty, and a server-first message whose iteration count
is not exactly 600,000 is refused before any proof. The setup call sends a
fresh 16-byte salt, the 600,000 iteration count and the derived StoredKey and
ServerKey, never the password (S-527 item 2). moot-mgr holds the derived keys
in memory only, for its own run, and never the password (S-522 item 3, S-527
item 1). With them it holds the session token of the last exchange whose
server signature checked, in memory only, and never a token from a listener
that failed to prove itself (S-573). A `lane/status` pings with the held token.
It runs the exchange (start, the salt and count check, finish, the `v=` check)
only when no token is held or the ping answers `token_invalid`, then pings with
the new token; a refusal of that ping is `refused`. A ping answer that is
neither the daemon's JSON result nor its 401 `token_invalid` (a malformed 200,
any other status, any connection error, `lane_unreachable` included) drops the
held token, so the next check runs the exchange, which stops after one
unverified `finish`: a held token is never sent again to a listener that has
not answered as the daemon (S-577). One proof is made per
token's life, not one per check, so the automatic check does not reset the
daemon's failed-attempt count every 5 s (Perkins keepalive F-1, S-573). A
wrong password, `password_not_set` or `credential_stale` drops the held
credential; every other failure, an unverified daemon included, keeps the keys
for a later `lane/status` in the same run. A reply over 16 KiB is
`bad_response`; a lane method call's reply (§17) is capped at 1 MiB instead, and
over it the call fails `reply_too_large`. A port file longer than 16 bytes is
refused (at most 17 bytes are read). No reply carries any
part of the request body, and the lane verbs log nothing. **Port gap (Rust,
S-527 item 4):** the Rust port has no lane client; its `apply_control` gives
the three paths the unknown-verb result.

There is no estate-removal verb (R-13, §16): `/api/control/estate/destroy` is an
unknown control verb and returns `{ok:false, detail:"unknown control verb"}`
(status `400` over HTTP) on both gated surfaces.

**No admin engine.** Swift's `HTTPReadAPI` takes the admin engine as an optional
constructor argument. When it is constructed without one, every
`/api/control/estate/*` verb passes the gates and then returns
`{ok:false, detail:"admin plane not available on this host"}` (status `400`),
not a `404`, so the gate boundary is the same with or without the engine. The
Swift resident host always wires an engine, so `moot-mgr serve` never returns
this result; it is reachable by an embedder or a test that constructs the API
directly. Rust's `HttpReadApi` requires the admin engine at construction, so the
case cannot arise and Rust has no equivalent result. This is a difference in
construction surface, not a wire divergence on the resident host.

The same verb dispatcher (`applyControl` / `apply_control`) serves the control
channel (§15), so both gated surfaces have identical semantics.

## 15. Local control channel

The preferred privileged path. A browser cannot speak it.

- **Unix (Swift; Rust on Linux and macOS):** a Unix-domain socket at
  `MOOT_MGR_CONTROL_SOCKET` (default `<store-dir>/control.sock`). Any stale file
  at the path is removed before binding; the socket file is set to mode `0600`.
  The permission bits are the access gate: the OS admits only processes running
  as the owning user. No token is used.
- **Windows (Rust):** a named pipe named `mootx01-mgr-<16 hex digits>.sock`,
  where the hex is the FNV-1a hash of the configured socket path, so each data
  directory gets its own pipe. The pipe carries the process's default ACL, which
  admits the owner and Administrators.

**Line protocol.** A client connects and writes one request line terminated by
`\n`: the control path, optionally followed by a tab and a JSON body:

```
request : /api/control/monitoring/on\n
request : /api/control/retention\t{"seconds":3600}\n
response: {"detail":"monitoring: ON","ok":true}\n
```

The path is trimmed of surrounding whitespace. A request line longer than
64 KiB is dropped without a response. The server applies the verb through the
same dispatcher as §14 and writes the JSON result followed by `\n`, then closes
the connection. `stop()` removes the socket file.

In both ports, on Unix and on Windows, the client must deliver its full request
line within 2 s of the server beginning to read it. This is a total read
deadline, not a per-read allowance: trickling bytes does not reset the budget.
If the line is not delivered in time, no response is written, no verb is
dispatched, and the channel serves the next client. A request written after a
short delay within the deadline is answered.

The request line must also be valid UTF-8 in both ports, on Unix and on Windows.
The check covers the whole line, the control path and any JSON body. A line that
is not valid UTF-8 is dropped exactly as an over-cap or expired line is: no
response is written, no verb is dispatched, and the channel serves the next
client. This holds whether the line is newline-terminated or its bytes end at EOF
without a newline. Both ports apply one strict rule: the bytes are validated and
never replaced. Swift decodes with the standard library's
`String(validating:as: UTF8.self)`, and Rust with `String::from_utf8`. Neither
strips a leading byte-order mark (EF BB BF), which is kept as content. A line that
begins with a BOM is therefore a valid line whose control path is unknown: it is
answered with the unknown-path refusal (`ok:false`), and the monitoring state is
unchanged. Swift does not use Foundation's text decoding for this, because that
decoding strips the BOM.

On Unix, a client's full close before the server reads does not by itself drop
the request. A valid UTF-8 line that the server reads in full within its 2 s
deadline and the 64 KiB cap is dispatched even if the client has already closed;
the reply write then finds no reader. The deadline, cap and UTF-8 rules still
apply: a line not read before expiry is dropped as before. Swift waits for
readability with `poll()` on the remaining deadline; Rust re-arms the receive
timeout and switches to nonblocking reads if the re-arm is refused, as on
Darwin after full client close. Buffered bytes and EOF are read at once; a read
that would wait fails with `WouldBlock` and drops the request. A stream that
cannot be made nonblocking is dropped, so no read waits past the deadline.

At expiry the outcome differs by OS in one respect. On Unix the connection is
closed, so the client sees end of stream. On Windows the named-pipe connection
stays open at expiry, so the client sees no end of stream. The server keeps that
pipe instance and its read thread until the read ends: the client disconnects,
finishes writing its line, overruns the 64 KiB cap, or the read errors. Only
then is the pipe dropped, without a reply. Each expired Windows connection holds
one server thread and one pipe instance until then, and nothing limits how many
such connections can be held at once.

Swift keeps its listener nonblocking with a 20 ms readiness poll. On the accept
thread it restores each accepted stream to blocking mode and registers the
request with the start's request group before the request task starts. If the
restoration fails, the stream is closed and nothing is registered. Once accepted,
a request is not cancelled by a `stop()` that races the handoff: it is read and
dispatched; `stop()` waits for its serve to return (§12), and a failed read gives no reply. The read runs on a GCD worker off the channel actor; the
2 s window begins when that worker starts reading. Rust serves the accepted stream in blocking mode inline
immediately after accept and measures the 2 s window from the start of `serve`
on both OSes; the listener remains nonblocking with a 20 ms accept poll. On
Windows, Rust performs the line read on a worker thread and waits for it within
the remaining budget. These are request-read deadlines, not dispatch or
response-write deadlines.

`stop()` removes the socket file in both ports. It returns only after the accept
thread has exited and every control request accepted before that exit has
returned from serving it (its read, verb dispatch and reply attempt). A failed
read gives no reply, and the Windows exception above still applies. §12 states the shared wait rule and what it does
not cover.

## 16. Admin plane

`EstateAdmin` provisions estates and runs their lifecycle (quiesce, drain)
through GeniusLocusKit. It does not remove estates (see Estate removal below). It is
reachable only through the gated verbs of §14 and §15; no read route mutates it.
It holds the estates it provisioned in an in-memory map keyed by the uppercase
hyphenated estate UUID string in both ports. There is no persisted-map migration.
On a Swift `HTTPReadAPI` built without an engine the admin verbs return
`admin plane not available on this host` (§14); Rust always has an engine.

**Provision** (`EstateAdminRequest`: `estateName`, `kind`, `backend`,
`zoomWindowLow`, `zoomWindowHigh`, `frameworkProfile`, `syncMode`, `owner`).
The request is validated before any storage is created, so a bad request never
leaves a file behind: `estateName` and `owner` non-empty, `kind` a known
`EstateKind`, `backend` a known backend, `syncMode` a known `SyncMode`,
`zoomWindowLow <= zoomWindowHigh`. The engine then builds the backing storage
and calls GLK `provision`, which wires the manifest, write gate, audit, clock and
the sub-stores the kind needs. A new estate's manifest `created_at` and
`last_modified` are the provision instant at a whole second, equal to each other, in both
ports. Swift `EstateAdmin.provision(_:now:)` floors the caller's instant to whole epoch
seconds before it reaches GeniusLocusKit, so UDS, HTTP and direct callers stamp the same
value; Rust's provision takes whole epoch seconds (`i64`). The HTTP admin dispatch reads its
host's clock once per request: Swift the host's injected clock, Rust whole wall-clock
seconds. The result carries the new estate UUID as an
uppercase hyphenated string (8-4-4-4-12) in both ports, identical to the hosted/
provenance key and the local payload row's `estateUUID`, plus its mount state.

**Identity folder.** On Rust the engine takes the folder that the GeniusLocusKit
coordinator writes estate identity keys into: `EstateAdmin::new(estates_directory,
identity_folder)` and `EstateAdmin::with_cache_config(estates_directory,
identity_folder, cache_config)` both require it, and the engine builds its
coordinator with `EstateCoordinator::new().with_identity_folder(identity_folder)`.
There is no default; an embedder that builds an admin engine passes a folder. A
durable (SQLite) provision is a federating open in GeniusLocusKit: it writes the
estate's identity key to `<identity folder>/<estate UUID>.key`, and creates the
folder at mode `0700`. A coordinator with no folder fails that open with
`IdentityFolderRequired`, which the admin plane returns as `EngineFailure` with the
reason `IdentityFolderRequired`. The production host
(`ResidentHostConfig::from_environment`) names the folder `<config-dir>/identity`.
A host built with the memberwise constructor, as tests build it, names
`<estates-dir>.identity`: a sibling of the estates directory, never inside it. An
InMemory provision never touches the folder. Swift has no identity folder and
needs none: its identity-key custody is the Keychain, reached inside LocusKit `Estate.open`,
so the Swift admin plane takes no folder parameter.

**Backends:**

| `backend` | Storage |
|---|---|
| `InMemory` | Volatile; nothing touches the filesystem, and the identity folder is never touched. |
| `SQLite` | A file `<estates-dir>/<uuid>.sqlite`. The `<uuid>` in the file name, here and wherever this document names `<uuid>.sqlite`, is a storage id the engine mints for the file with each create: Swift `UUID().uuidString` (uppercase), Rust `Uuid::new_v4()` in its default display (lowercase). It is not the estate UUID that `provision` returns, which the estate's store mints when it creates its schema. The posture and the key are settled first (New-estate posture, below); only then is the directory created, on demand, and the file. Encrypted posture: whole-file encrypted (SQLCipher) under the estates directory's one key. Plaintext posture: a plaintext SQLite file. Rust: the provision also writes the estate identity key to `<identity folder>/<uuid>.key`, named by the estate UUID (Identity folder, above). |

**New-estate posture (R-298, amending S-209; S-172; S-222).** A new SQLite estate
takes the encryption setting the owner gave the default estate: the `encryption`
declaration in the `estate.json` of the estate catalog's record named `default`,
read through GeniusLocusKit's `EstateCatalog` (`load`, then the record named
`EstateCatalog.defaultName` / `EstateCatalog::DEFAULT_NAME` through
`record(named:)` / `record_named`, then `readManifest(of:)` / `read_manifest`).
The default estate is the estate `mootx01 install` creates, which is named
`default`; `install --no-encrypt` writes its plaintext declaration. The active
record plays no part, nor does the record that sits first in the catalog: an
activate can make another estate active, and an estate created plaintext for
itself alone (`mootx01 db create --no-encrypt`) is not the install's choice. The
setting is read afresh at each SQLite create and at each host start (§12), so a
change the owner makes while the host runs applies to the next create. The read
never creates, opens or writes the catalog or an estate. A readable `plaintext`
declaration on the record named `default` gives a plaintext estate, and a readable
`off` declaration gives an Off estate: it is created with `EstateEncryptionConfig`
Off, and no key is minted, loaded or restored for it (GENIUSLOCUSKIT_SPEC
§ ESTATE_OPEN_POSTURE, Encryption off). Every other outcome gives an encrypted estate: an `encrypted` declaration, no
catalog file, an empty or unreadable catalog, no record named `default`, no
`estate.json` on that record, or a manifest the reader refuses (fail secure).
Whether a key exists never decides the posture (R-32).

Off is a create-time posture for an admin estate. The file `<estates-dir>/<uuid>.sqlite`
carries no persisted posture declaration and none is written: no sibling manifest, no
posture field in the store, no moot-mgr record that other openers read. After the
create the file decides, as GeniusLocusKit reads a URL form with no declaration and no
`estate.json` beside it: a plaintext file opens plaintext, and it reads encryption
pending only once the estates directory has a key. That key comes only when the owner
later makes the default encrypted, so an Off-created file then follows the owner's
newer choice (fail secure). moot-mgr opens an admin file only at its create today; how
a later open reaches moot-mgr's own key custody is settled with the first admin-estate
conversion step. Status: the Off create is in moot-mgr's encryption-off change, not
yet on develop.

The engine reads the posture through `NewEstatePostureSource`. `defaultEstate`
(Rust `DefaultEstate`) reads the default estate as above; the production host uses
it. `encrypted` (Rust `Encrypted`) is always encrypted and reads nothing; the Rust
memberwise host and a bare Rust `EstateAdmin::new` use it. Swift's `EstateAdmin.init`
has no default: the caller names the source and the Keychain service.

**Key custody (S-209 item (a)).** The estates directory has one key, in each port's
own custody. Swift keeps it in the Keychain, under the service the engine was given
(production `MootProductIdentity.Keychain.estateKeyService`) and the account
`KeychainKeyStore.estateAccount(for:)` of the estates directory with symbolic links
resolved, with no access group. Rust keeps it in `<estates-dir>/db.key`, through
PersistenceKit's install-key
calls, with its backup record (R-36). A bare Rust engine names its backup folder
`<estates-dir>.key-backup`, a sibling of the estates directory; `with_install_key_backup`
names another, and the resident host passes its own `install_key_backup`, where
`None` is the product location, resolved only when an encrypted create needs it.

Swift tests inject PersistenceKit's `InMemoryDatabaseKeyStore` through the internal
`DatabaseKeyStore` factory and use `.ephemeral` identity-key lifetime (R-326,
S-348 R1/R2, S-350/S-377). The account directory and posture checks are the same;
production custody and the public constructors' durable lifetime are unchanged.

**One account for every spelling (Swift).** The account is derived from the
estates directory standardized and with every symbolic link resolved
(`EstateKeyCustody.keyDirectory(for:)`, computed once when the engine or the
start builds its custody), and the R-78 scan reads that same resolved directory.
A symbolic link to the directory, `/var` against `/private/var`, and a `..`
spelling all name one Keychain item, so a create or start through an alias finds
the key a create through the real path made: an encrypted create through an alias
uses it and mints no second key. The estates directory does not exist until the first SQLite create makes it,
while the start may mint the key before that, so the deepest ancestor that exists
is resolved and the missing components are put back after it; the account is the
same before and after the directory exists. Rust needs no such rule: its key is
the file `<estates-dir>/db.key`, which every spelling reaches.

A SQLite create runs in this order: the estates directory is checked against the
install tree (below); the posture resolves; the key is obtained (encrypted) or
checked absent (plaintext); only then are the estates directory and the file
created. A refusal never creates the estate file or its manifest, and moot-mgr
creates the estates directory only after the key step.

**Not inside the install tree (INSTALLER_INTERFACE, No estate inside the tree;
ADR 0103).** Every uninstall removes `~/.mootx01` whole, so no new estate is made
there. A SQLite provision passes the estates directory, the new estate's directory,
to GeniusLocusKit's check, `EstateCatalog.refuseInsideInstallTree(_:)` in Swift and
`EstateCatalog::refuse_inside_install_tree` in Rust, after the request is validated
and before the posture resolves. When the directory is inside the tree, the create
is refused before any write: no key, backup record, directory, estate file,
manifest or identity key. The refusal is a verb result with `ok:false`, status
`400`, like every admin refusal (§14), carried by an `AdminError` case that holds
GeniusLocusKit's error; its verb detail is that error's text, the line
INSTALLER_INTERFACE gives, the same in both ports:
`refused: <path> is inside <tree>, which uninstall removes; choose a path outside it`,
with `<path>` the estates directory, absolute. An InMemory provision writes nothing
and is not checked. The default estates directory, `<config>/moot-mgr/estates`, is
outside the tree; the refusal meets only an estates directory placed inside it, by
`MOOT_MGR_ESTATES_DIR` or by a `daemon.stats_store` there. The host start is not a
create and is not refused: under the encrypted posture its key step may still make
the directory's key there (§12), and no estate is ever created beside it. Status:
built in both ports.

- **Rust.** The key step's custody writes (the key file and the backup record) are
  made by EstateEncryption, and those writes are not atomic. A failed or raced write
  while creating a key, recreating one from its backup, or backing one up can leave
  a key file (partial or complete) in place, and the next start or create reports
  its state with the library's fix-it. The key step reaches those writes through
  PersistenceKit's `create_install_key` (a first key: the key file, then its backup
  record) and `load_install_key` (an absent key file recreated from a good backup
  record, R-79, or a missing record written for a good key file). moot-mgr calls
  them and cannot make them atomic.
- **Swift.** Swift has no such case: a Keychain add is atomic, and a duplicate add
  adopts the existing item, so a refusal leaves no key and no directory.

- **Encrypted posture.** The key is loaded, or created when there is none (Swift
  `loadOrCreateKey(inDirectory:)`; Rust the R-36 load, then the create). No key is
  created while the directory holds an encrypted estate and no key (R-78), and a
  key that is present but cannot be read is never replaced (R-12). Rust also
  refuses a load that restores from the backup because the key file is unusable,
  because each estate opener reads `db.key` itself. When no key can be had, the
  create is refused with `estateKeyUnavailable(detail:)` / `EstateKeyUnavailable
  { reason }`, verb detail `estate key unavailable: <detail>; no estate was
  created`. The detail depends on the reason. A load or create that the key
  custody fails carries the custody error's own text: on Swift the Keychain key
  store's reason; on Rust PersistenceKit's fix-it text, including a product backup
  location that cannot be resolved, and, after a create refused over an unusable
  backup record, the load's text in place of the create's (§12). moot-mgr writes the
  detail itself in three cases: on Swift with no Keychain, `this platform has no
  Keychain to hold the estate key`; on Rust the refused restore over an unusable key
  file, a sentence that names the key file and the backup and says the file is
  neither used nor replaced; and in both ports `the key step returned no key`, a
  fallback for an encrypted posture whose key step returns no key, which that step
  does not do (Swift `EstateAdmin+MakeStorage.swift:47-48`, Rust
  `estate_admin/make_storage.rs:92-96`). Each refusal comes before the estates
  directory or any file is made. Otherwise the new file is whole-file encrypted
  under the key.
- **Plaintext or Off posture.** The key step reads and creates no key (Swift
  `EstateKeyCustody+Keys.swift:18-19`, Rust `estate_admin/new_estate_key.rs:14-15`),
  and the new file is opened with `EstateEncryptionConfig` off in both ports (Swift
  `EstateAdmin+MakeStorage.swift:49-50`, Rust `estate_admin/make_storage.rs:97-99`),
  whether or not a key is beside it. The file is plaintext SQLite, and any key for
  the directory is left untouched.
- **No Keychain.** Where the Swift port has no Security framework, an encrypted
  create is refused with `estateKeyUnavailable` and a plaintext create proceeds.

InMemory estates read neither the posture nor the key. No create or start opens,
rewrites or re-keys an existing estate file (S-172 part 2): a plaintext estate
created earlier stays plaintext. The key refusal is a verb result with `ok:false`,
status `400`, like every admin refusal (§14).

**Upgrades (S-222; R-285, R-286, R-36).** moot-mgr does not upgrade, convert or
migrate its admin-plane estates, and no moot-mgr code does. `mootx01 upgrade` is
the one vehicle: it reaches these estates through moot-mgr's estates directory
(at the default location `<config>/moot-mgr/estates`, the custody path R-36 gives
moot-mgr, one key per directory), since they are not in the mootx01 estate
catalog, and runs the same steps on each `<uuid>.sqlite` there, in both ports.
Until an admin estate needs a conversion this is a rule with no step behind it:
the posture rule above changes only how a new file is created.

Every provisioned estate runs the PersistenceKit hot row cache, on by default:
`MOOTX01_ESTATE_CACHE` set to `0`, `false`, `off`, `disabled` or `no` turns it
off; `MOOTX01_ESTATE_CACHE_BYTES` overrides the 64 MiB ceiling; content up to
sensitivity level 2 is cacheable.

**Quiesce** stops new work and keeps the estate mounted. **Drain** waits for
in-flight work, then quiesces. Both take `EstateLifecycleRequest`
(`estateUUID`) and return the post-verb mount state. Lookup is exact in both
ports: a lowercase spelling of a local UUID returns `unknown estate`, not an
alias of the uppercase key. Keys the body carries
beyond `estateUUID`, such as a `confirmName` from an older client, are ignored.

**Estate removal** is not an admin-plane verb (ruling R-13): moot-mgr does not
remove estates. `/api/control/estate/destroy` falls to the unknown-verb result
of §14 on both gated surfaces, and the estate it names stays hosted with its
mount state unchanged.

**Port gap (both ports, BUG-16):** there is no targeted removal of an
admin-plane estate. `provision` creates `<estates-dir>/<uuid>.sqlite` and does
not register it in the mootx01 estate catalog. `mootx01 db delete` acts only on
catalog-registered estates, so it refuses these as unregistered.

The estates directory defaults to `estates/` beside the stats store (§12),
which is `<config>/moot-mgr/estates` only when `daemon.stats_store` is at its
default (§3). At that location the estates are removed
only wholesale, to the Trash, as a side effect of other commands:
`mootx01 install` reuse (the answer `--yes` gives when the install prompts) and
replace (`--replace-db`) move the whole `<config>/moot-mgr` directory to the
Trash, and `mootx01 uninstall --purge` moves the whole configuration directory.
Each takes every admin-plane estate with it: each `<uuid>.sqlite` with its
`-wal` and `-shm` sidecars and, on Rust, the shared `db.key`. The Rust identity
keys under `<config-dir>/identity` sit outside `<config-dir>/moot-mgr`, so install
reuse and replace leave them behind orphaned; `uninstall --purge` removes them.
**Data hazard:**
install describes reuse as resetting the moot-mgr history store, and it
silently takes every admin-plane estate with it. An estates directory outside
`<config>/moot-mgr`, set by an explicit `MOOT_MGR_ESTATES_DIR` or by a
`daemon.stats_store` outside `<config>/moot-mgr`, escapes install: inside
`<config>` it is reached only by `uninstall --purge`, and outside `<config>`
nothing shipped removes them.

At rest each file keeps the posture it was created with (New-estate posture,
above): encrypted under the estates directory's key unless the default estate was
plaintext or `off` at its create; an Off-created file is plaintext at rest and keeps
no record of having been created Off. The Swift key is a Keychain item outside the directory,
so wholesale removal leaves it in place, and a new estates directory at the same
path derives the same account and finds that item. The ruling is open: a removal path in
moot-mgr's upgrade backlog alongside R-11, or mootx01 registering
admin-plane estates in its catalog.

**Scope.** A lifecycle verb acts only on an estate this host provisioned in its
current process, using its exact uppercase hyphenated UUID key: any other
UUID spelling is `unknown estate '<uuid>'`. The map is not
persisted, so estates the daemon serves, and estates this host provisioned
before a restart, are out of reach (BUG-10, BUG-12).

The admin section of `GET /api/estates` lists local hosted estates followed by
daemon-only estates in the local-first order of §13. A matching daemon entry
replaces the whole local row in place, including its unchanged daemon-owned UUID
text; local-only rows keep their uppercase hyphenated UUID. Entries carry
`estateUUID`, `estateName`, `kind`, `backend`, `mountState` and optional
`dutyState`; the local engine leaves `dutyState` absent. The widened reflected
backend and mount-state vocabularies describe daemon rows, not additional
backends or lifecycle verbs for this engine.

## 17. Community features (R-356)

moot-mgr provides every feature the Mootx01-App Community edition provides
through its user interface, apart from entering new memories (R-356). Capture
and Quick Capture are out; recall and search stay in. The page is served the
same way by both ports. The features below, and their numbers, are those of
R-356's step-2 feature list, as marked in and out:

| # | Feature | What the page does | Daemon calls (§17.1) |
|---|---|---|---|
| 1 | Connection status | Shows whether the daemon answers, with its reason, and reconnects on request | `ping` every 5 s |
| 2 | Estate setup | Create, open, recover (destructive recovery behind a confirm step), migrate with progress, cancel a migration | Community estate-lifecycle endpoints |
| 3 | Hosted estates | The estates the daemon serves, with mount and duty state and the default badge | Hosted-estate list (ARIA_MCP_SPEC §12.3) |
| 4 | Recall | A search field, result rows and the estate's verbatim reply | `moot_memory_search` |
| 6 | Review Center | Morning, end-of-day and weekly reviews; sessions; apply and reverse actions; resolve duplicate groups; complete with a receipt | Community review endpoints |
| 7 | LAN Control | Sharing policy counts, serving status, start and stop LAN sharing, refresh eligibility | Community LAN endpoints |
| 8 | Obsidian Sync | Choose a vault (§17.5), enable, disable, retry, sync status | Community Obsidian endpoints |
| 9 | Transfer | Import and export: choose a source or destination (§17.5), plan, run, job status, cancel | Community transfer endpoints |
| 11 | Start and stop the moot server | Starts and stops the daemon | None: the service manager (§17.4) |
| 12 | Contradictions | Lists the memories that contradict each other | `moot_lens_contradiction` |
| 13 | Fact review | Lists newly extracted facts, each with a checkbox; approves or rejects one, or every checked fact (§17.3) | `moot_fact_search` (`filter: provisional`), `moot_review_fact` |
| 14 | Proposal review | The same list and actions for proposed contradiction and relationship tunnels (§17.3) | `moot_connection_proposals`, `moot_review_tunnel` |

Features 5 (Capture and Quick Capture) and 10 (native window behaviour) are out.
The topology view keeps its own rules: R-354 (§13), R-355, R-360 and R-361.

**Port gap (both ports): not built.** Every feature in the table is target
behaviour except feature 1's connection, in both ports, and, in Swift, features 2, 3, 4, 6, 7,
8, 9, 11, 12, 13 and 14 (below).
moot-mgr makes none of the other calls; apart from Swift's lane calls of features
2, 3, 4, 6, 7, 8, 9, 12, 13 and 14, it reads the daemon's estates only through §13's proxy. The daemon side of the manager lane is
mootx01's (§17.1). Of the lane's client, both ports have the connection, and Swift also the method call: §14's
`lane/*` verbs set or prove the password with SCRAM-SHA-256 (S-527;
MOOTX01_CLI_INTERFACE §5.6), hold the credential in memory as derived keys, with the session
token of the last exchange whose server signature checked, and `ping` the daemon with that
token. Both check the connection every 5 s on their own (S-555, S-573): each check pings
with the held token, and runs one exchange only when no token is held, the ping answers
`token_invalid`, or the ping's answer was not the daemon's, which drops the token (S-577); the page shows the last result through `GET /api/lane`.
The Rust server also judges a user's lane verb as a check, so a user verb's
`finish` that fails before the server signature checks stops the automatic
check too (S-572 item 1), and drops a fresh token on any failed ping with it.
**Rust daemon.** The Rust daemon serves the manager lane and, on it, the
Community endpoints and the stable first-party provider, with Swift's outputs
and errors (MOOTX01_CLI_SPEC § 5.8 and § 5.23; ARIA_MCP_SPEC § 13.2; S-529,
S-533; R-364). It serves no LAN listener: its five LAN endpoints answer as
production Swift's do, `lan_start` with `denied{lan-authority-missing}`
(MOOTX01_CLI_SPEC § 5.18; S-538).
Swift also calls one lane method at a time with the held token. A `token_invalid`
answer runs one exchange and sends the method once more; any other answer that is
not the daemon's drops the token (S-577). After a `finish` that failed before the
server signature checked, a call sends nothing until the user runs a lane verb
(S-572 item 1). A call's reply is capped at 1 MiB. With it, Swift serves feature 3
at `GET /api/lane/hosted-estates` behind §17.1's gate: the daemon's estates in
its order, each with its mount and duty state, and the default badge on the first.
Swift serves features 4, 12, 13 and 14 under `/api/lane/` behind the same gate,
each route with one lane call: one first-party provider operation per route
(§17.3).
Swift serves feature 2 under `/api/lane/estate` behind the same gate, each
route with one Community estate-lifecycle call (§17.7), and feature 6 under
`/api/lane/review` behind the same gate, each of its six routes with one
Community review call (§17.8).
Swift serves features 7, 8 and 9 under `/api/lane/lan`, `/api/lane/obsidian` and
`/api/lane/transfer` behind §17.1's gate, each of their twenty routes with one
Community call (§17.9).
Swift serves feature 11 on macOS under `/api/lane/service` behind the same
gate: the state read and the start and stop call `launchctl` on the daemon's
LaunchAgent and never the daemon (§17.4).
**Port gap (Rust):** the Rust server has the connection, its automatic check and
`GET /api/lane`, but not the method call: it answers every other `/api/lane/` route
`404`, and each feature panel says the feature is not available on that port.
**Port gap (Rust):** a default Rust daemon build serves no Community endpoint
(MOOTX01_CLI_SPEC D-23) and has no first-party provider, so on Windows and Linux the
lane waits for the Rust daemon to serve those calls first. Features 7, 8 and 9 wait
for its Community LAN, Obsidian and transfer endpoints, and the form a typed path
takes there (§17.5) for what those endpoints define.

### 17.1 The manager lane (R-358; S-515 item 1; S-522)

Each daemon, Swift and Rust, serves moot-mgr on its own loopback port, apart
from the first-party lane and the public v2 lane. Every call moot-mgr makes to
the daemon goes over this lane, including the two reads §13's daemon proxy
makes today (`GET /api/lattice` and `GET /api/admin/estates`), and the §1
moot-mgr-to-daemon flow (BUG-12) when it is built.

- **Password (R-358; S-522; S-527).** The user sets a password on the first
  connect, and moot-mgr proves it on every connection after that, without
  sending it.
  - **Proof, both ways (S-527).** Every connect is a SCRAM-SHA-256 exchange
    (RFC 5802, RFC 7677) with an empty username and no channel binding, over
    the verifier's own derivation: PBKDF2-HMAC-SHA256 at the lane's fixed
    600,000 iterations.
    - The daemon proves it holds the verifier before moot-mgr makes any call.
      A listener that cannot is refused, and moot-mgr tells the user it could
      not verify the daemon.
    - moot-mgr refuses an iteration count below the lane's fixed count, or a
      hash other than SHA-256, before it computes or sends a proof.
    - The password never crosses the lane. A listener that is not the daemon
      gets at most one proof, to attack offline at the fixed cost per guess.
      moot-mgr's automatic check keeps to that: after any `finish` failure
      before the server signature checks (a 429, a malformed reply, any code),
      as after `daemon_not_verified`, it stops until the user asks (S-572
      item 1).
  - **First connect.** The daemon accepts a set-password call only inside a
    setup window that the owner opens from the signed app (Pro or Community).
    The request to open it travels over the authenticated first-party lane,
    which tells a team-signed caller from any other same-user process
    (FIRST_PARTY_PROVIDER_SPEC §2).
    - Opening the window shows a one-time setup code in the app. The first
      connect presents that code with a verifier moot-mgr derives from the new
      password (its own random salt, the fixed iteration count, and the two
      SCRAM keys), never the password itself, so another local process cannot
      set the password first.
    - The window is single-use and short-lived.
    - A call outside a window, or one with a wrong code, is refused and
      changes nothing.
    - Opening the window is a lane method, like `mootx01/host/hosted-estates`.
      It is not a provider operation.
  - **Reset.** A forgotten password is replaced the same way. The owner opens a
    setup window, and the next connect that presents its code sets the new
    password. The old one works until then. Nothing over the manager lane
    clears it.
  - **What is saved.** moot saves the password as a salted slow-hash verifier,
    never as text. The daemon keeps the verifier in its own state and never
    logs the password. moot-mgr holds the password, or the keys it derives
    from it, in memory only, for its own run: the user types it into moot-mgr's
    page once each time moot-mgr starts, and moot-mgr never writes either to
    disk or a log. R-358 rules out a credential
    file that any process could read.
  - **Session token (S-573, S-577).** moot-mgr also holds, in memory only,
    the session token of its last exchange whose server signature checked,
    bound to the lane port of that exchange. When the lane's port changes, or
    goes, the token is dropped, so a listener on another port, or on the old
    one again, gets a fresh exchange, never that token.
  - **Off the Mac (S-547, S-549).** The Rust daemon has no signed app and no
    first-party lane. On Windows and Linux the owner opens the window, and
    resets, with `mootx01 manager-lane setup`, which shows the code on its
    controlling terminal, never on standard output, and refuses with no
    terminal. The daemon opens a window only for a caller that proves it runs
    as the daemon's own OS user, never for a bare loopback call
    (MOOTX01_CLI_SPEC § 5.23, "Rust port").
  - **Before the lane ships,** a security review checks the verifier's hash
    and its cost, throttling of failed attempts, the window's length and single
    use, the code's length, that the code is never logged or stored, and that
    moot-mgr refuses an iteration count below the fixed one (R-358; S-527).
  - When moot's OAuth layer arrives (R-95, R-98), it can replace the password.
- **What the lane serves.** A fixed list, through the handlers the Community
  app's first-party lane already uses, so the two apps behave the same:
  - every community-1.1 endpoint except `moot_community_capture_choices` and
    `moot_community_capture`;
  - from the stable first-party provider: `moot_memory_search`,
    `moot_lens_contradiction`, `moot_fact_search`, `moot_review_tunnel`, and
    the two review operations of provider 1.3.0, `moot_review_fact` and
    `moot_connection_proposals` (§17.3);
  - the hosted-estate list and `ping`;
  - `GET /api/lattice` and `GET /api/admin/estates`, still as HTTP GET.

  Any other call is refused. The lane's port is not fixed. The daemon binds a
  loopback port and publishes it beside its existing bound-port record, and
  moot-mgr reads it there. The record's name and form are stated in the
  daemons' INTERFACE documents (S-522). The daemon's existing read endpoints
  on its public port stay as ARIA_MCP_SPEC §12.1 defines them. moot-mgr stops
  calling them once it uses the lane.
- **moot-mgr's own routes for these features.** Every feature route is under
  `/api/lane/` and passes §14's gate in full, for `GET` and `POST` alike: the
  request gate (Host, Origin, body), then the bearer token, compared in
  constant time.
  Without the token the route answers `401` and makes no lane call. A route that
  changes state is a `POST`. A route that returns record text passes this same
  gate and is never served unauthenticated; the gate is part of the same
  security review. Without that gate, any local process could read through
  moot-mgr what the lane's password guards (R-358). The estate setup and
  Review Center routes' Community calls (§17.7, §17.8) carry no provider tuple:
  Community calls keep their own grammar (MOOTX01_APP_INTERFACE §2). A review
  write is sent only with ids that the latest session read for its session
  offered: an action in the session's actions, a choice in that duplicate
  group. Otherwise it is `400` with no lane call. Every accepted write drops
  what every session read offered before its lane call, so the next write
  needs a new session read. A session read records its offers only when no
  review write is in flight when it starts and when it records, and no write
  began in between; a review write records no offers from its own reply.
- **The page's control calls.** Besides the `lane/*` verbs (§14) and the
  `/api/lane/` feature routes, the page makes one more control call: the
  Topology view's Make-default button posts `topology/default-view` (§11, §14) through `modules/laneCall.js`,
  the feature panels' call, with the typed control token.

### 17.2 What the page may show (R-354, R-363; S-515 item 2)

The lane's session reads at the no-grant policy: `.elevated`, any
exportability. The provider's operations keep that policy whatever unlock grant
is live (FIRST_PARTY_PROVIDER_SPEC §5), so features 4 and 12-14 read at
`.elevated` in both apps.

- A restricted or secret record never reaches the page. The reads already leave
  out what is above the ceiling: fact search drops a fact whose source drawer is
  above it, tunnel reads drop a tunnel above it, and Community review hides
  such records and counts them (`skippedCount`). Where a read reports such a
  count, the page shows it; moot-mgr adds no count of its own. Under community
  contract 1.2 the daemon reports the count on every review session reply and
  on resolve-duplicate's `partiallyApplied` outcome. moot-mgr's decoder still
  accepts a session reply without `skippedCount`, from a daemon older than
  contract 1.2, and shows no count for it.
- The contradiction lens reports its own counts, the withheld ones included.
  The page shows each under its own name. Memory search, fact search and
  connection proposals report no skipped count, so the page shows none for
  recall, fact review or proposal review. Fact review's `filter: provisional`
  selects the ordinary fact search, which returns only the facts; the counts
  (`coverage`) and `enumerationComplete` belong to the canonical fact query,
  which this call does not select. Neither list says when the daemon cut it, so
  moot-mgr asks for 500 rows, the daemon's largest limit, and treats a list
  that reaches 500 as possibly cut (§17.3).
- **An unlock grant does not lift the session (R-363).** Whatever
  `mootx01 unlock private|secret` grant is live, the lane holds the session at
  `.elevated`. The Review Center (feature 6), whose calls read up to the grant
  in the signed app, shows no restricted or secret item over the lane, only the
  count Community review reports (`skippedCount`). Those items are reviewed in
  the signed app.
- The transfer family reads at a fixed `.secret` ceiling today, whatever the
  caller's policy. Nothing it returns over the lane may carry record text.

### 17.3 Review: features 12, 13 and 14 (S-515 items 3 and 4)

- **Recall (4)** takes one query and calls `moot_memory_search` with it. It
  names no estate, so it reads the lane session's estate, the daemon's default.
  The page has no estate selector.
- **Contradictions (12)** lists the active and proposed contradiction edges
  that `moot_lens_contradiction` returns.
- **Fact review (13)** lists the facts awaiting review (`moot_fact_search` with
  `filter: provisional` and `limit: 500`, the daemon's largest limit). Each row
  has a checkbox. Approve and Reject act on one fact; "Approve checked" and
  "Reject checked" act on every checked fact. The page says the list is
  partial when the daemon's list reaches 500 facts, counted before moot-mgr
  drops any that are not provisional, or when the daemon reports it incomplete
  (`enumerationComplete` false).
- **Proposal review (14)** lists the proposed contradiction and relationship
  tunnels the same way, with the same actions (`moot_connection_proposals` with
  `limit: 500`, the daemon's largest limit). The page says the list is partial
  when it reaches 500 tunnels.
  Approve sends `moot_review_tunnel` with decision `accept`. The manager lane
  reviews as the user (ARIA_MCP_INTERFACE, security boundaries for review), so
  accept activates the proposed tunnel and the page shows the outcome.
- **Bulk actions are a loop of single calls.** The page sends one `POST` per
  checked row, in row order, each after the last one answers: one
  `moot_review_fact` or `moot_review_tunnel` each. The page shows each row's own
  outcome; one refusal neither stops nor undoes the others. There is no batch
  operation.
- **Provider 1.3.0 carries both features.** The stable first-party provider has
  28 operations from contract version 1.3.0 (FIRST_PARTY_PROVIDER_SPEC §1, §3),
  two more than 1.2.0's 26:
  - `moot_review_fact` (`fact.review`) accepts or declines one provisional
    fact;
  - `moot_connection_proposals` (`connection.read`) lists an estate's proposed,
    untombstoned tunnels of every kind, with an optional `limit` (default 50,
    at most 500). `moot_connection_search` and `moot_connection_map` work per
    memory.

  From 1.3.0 the provider's `moot_fact_search` also takes the v2 tool's
  optional `filter` (`provisional` or `accepted`), which lists the facts
  awaiting review. The Community app reaches features 13 and 14 through the
  same operations. A caller that claims an older contract version is refused
  a 1.3.0 operation, or the filter, before dispatch (FIRST_PARTY_PROVIDER_SPEC
  §4). The native client admits a daemon only on an exact capability tuple and
  digest. It builds that tuple from the provider catalog's own constants, so
  the tuple moves with the provider in the same build.

### 17.4 Starting and stopping the server (R-359)

moot-mgr starts and stops the daemon through the system's service manager,
never by a call to the daemon:

- **macOS:** `launchctl`, on the LaunchAgent the installer writes, labelled
  `DaemonBundle.launchAgentLabel`, in the user's GUI domain
  (`gui/<uid>/<label>`). The installer writes it with `RunAtLoad` and
  `KeepAlive` both true, so launchd starts the daemon at login and starts it
  again whenever it exits. A stop therefore unloads the job (`bootout`), and a
  start loads a job that is not loaded (`bootstrap`) and then runs it
  (`kickstart`). A daemon moot-mgr stops stays stopped until it is started
  again or until the next login. The state the page shows is what
  `launchctl print` reports.
- **Linux:** `systemctl --user`, on the `mootx01.service` user unit the Rust
  installer writes (`core/service.rs`). Its `Restart=on-failure` does not
  restart a unit that was stopped.
- **Windows:** the Task Scheduler, on the per-user `mootx01` logon task the
  Rust installer registers (`core/service.rs`).

The page shows the state the service manager reports and, once the daemon
answers, the connection status of feature 1.

### 17.5 Folder and file choices (S-516)

The page takes a path the user types: the Obsidian vault, the export
destination, the import source. The path goes only from the page to moot-mgr's
own server. On macOS, moot-mgr's Swift server makes a plain bookmark from it
(`bookmarkData(options: [])`, no security scope, the form the Community app
sends; S-492) and sends it base64-encoded, as community-1.1 wire rule 2
requires. On Windows and Linux, moot-mgr's Rust server makes the bookmark S-530
defines: the typed absolute path as a percent-encoded UTF-8 `file:` URL
(RFC 8089), sent as standard padded base64 of the URL's UTF-8 bytes (S-530 items
1 and 3); MOOT_MGR_INTERFACE §3 (Bookmark paths (Rust)) gives the Windows drive
and UNC mapping. A path the server cannot turn into a bookmark, a path that is
not absolute included, is refused on the page, before any daemon call.

### 17.6 Relation to the admin plane (§16)

The admin plane stays. It provisions and runs moot-mgr's own estates, apart from
the daemon's. Feature 2 acts on the daemon's estates through the Community
estate-lifecycle endpoints. The two do not share estates, and neither replaces
the other.

### 17.7 Estate setup: feature 2

The page shows the daemon's estate state and offers the actions that state
allows, through the six Community estate-lifecycle endpoints, one lane call per
route:

- **Inspect.** The panel reads the state (`moot_community_estate_inspect`) when
  asked, and after every action. It shows what the state carries: the estate's
  name, id and schema version; the estates to choose from; the migration plan
  (source and target version, expected effect); a running migration's progress
  as completed out of total units; the corrupt diagnosis; the recovery choices;
  or the daemon's reason.
- **Create and open.** Create takes a name, at most 256 UTF-8 bytes and not all
  whitespace. Open takes one of the estate ids the state listed; an estate whose
  id the daemon does not know (all zeroes) is not offered.
- **Recover is destructive.** On the page, choosing a recovery choice sends
  nothing: a confirm step names the choice and its consequence, and says when
  it cannot be undone. Only Confirm sends it. That confirm is a page step (UX),
  not a server gate. The server's gate is the offered set: the recover route
  accepts only a choice id that the latest estate state moot-mgr read offered;
  it holds no default, and a choice not offered is `400` with no lane call.
- **Every write clears the offers.** Each estate write (create, open, migrate,
  cancel, recover) clears the offered recovery choices and migration plan
  before its reply is read. It then holds only what its own reply's state
  offers: nothing when the reply has no state that reads, a refusal or a failed
  call included. A read records its offers only when no write is in flight
  when it starts and when it records, and no write began in between; a write
  records only its own reply's offers, and only when no later write began.
- **Migrate with progress, and cancel.** Migrate sends the plan id the state
  named. The migrate route accepts only the plan id the latest estate state
  moot-mgr read offered; any other is `400` with no lane call. While the
  state is `migrating`, the page reads it again every 2 s and offers cancel
  with the operation id the progress names. The reads stop when the state is
  no longer `migrating`, or when the panel is closed.
- **Replies.** An action's outcome is the action moot-mgr sent and its
  target, taken from its own request, plus the state the daemon's reply
  carries. moot-mgr reads no argument back from the daemon's reply, whether or
  not the daemon echoes it; a reply with only its envelope answers with no
  state.
- **Refusals.** The daemon's reasons are reason codes; moot-mgr passes only the
  estate-lifecycle codes of the Community contract and shows any other as
  `unknown`. The page shows each code's text from the lane panel's table. An
  argument error is a JSON-RPC error, of which moot-mgr keeps only the code.
- **Today's daemon refuses two actions.** Migrate answers `blocked` with
  `migration-interrupted`, and recover answers `blocked` with
  `authority-insufficient`, whatever the plan or choice. The page shows those
  reasons; the daemon (mootx01) closes the gap.

### 17.8 Review Center: feature 6

The page runs the morning, end-of-day and weekly reviews through the six
Community review endpoints, one lane call per route:

- **Dashboard.** `GET /api/lane/review` (`moot_community_review_dashboard`)
  shows each review kind with its status: available, due, in progress,
  completed with its receipt, or blocked with its reason.
- **Session.** `GET /api/lane/review/session?kind=` takes `morning`,
  `endOfDay` or `weekly`; any other kind is `400` with no lane call. It returns
  the session (`moot_community_review_session`): its sections and items, its
  actions, its duplicate groups and their choices, and its completion status,
  or `blocked` with a reason. This is record text: each item's subject and
  detail (the daemon's 120-character content preview) and each action's
  expected effect, read at the lane's `.elevated` session (R-363). The page
  shows `skippedCount` when the read reports it, which a contract 1.2 daemon
  does on every session reply (§17.2).
- **Writes.** Apply, reverse, resolve-duplicate and complete are `POST`s under
  `/api/lane/review/`, each one Community call
  (`moot_community_review_apply`, `_reverse`, `_resolve_duplicate`,
  `_complete`). Each body has exactly its keys, every value a UUID: apply and
  reverse `{actionID, sessionID}`, resolve-duplicate `{groupID, choiceID,
  sessionID}`, complete `{sessionID}`. A bad body is `400` with no lane call.
- **Only what the session offered.** The server accepts an id only if the
  latest session read for that session id offered it: an action in its
  actions, a choice in that duplicate group, the session itself for complete.
  Nothing has a default. Every accepted write drops every offered session
  before its lane call, in the same step as its id check, and counts as in
  flight until its lane call answers, whatever the answer. A session read
  records its offers only when no review write is in flight when it starts
  and when it records, and no write began in between; a read that overlapped
  a write records nothing. So the next write needs a new session read; the
  page reads the session once more after each write.
- **Confirm steps.** Apply and complete send at once. Reverse, offered only
  when the action's reversal is available, and a duplicate choice, which may
  retire records, each wait for a confirm step; Cancel sends nothing.
- **Replies.** moot-mgr's reply to a write names the action and the ids
  moot-mgr sent, taken from its own request, plus the outcome the daemon's
  reply carries. moot-mgr reads no argument back from the daemon's reply,
  whether or not the daemon echoes it; a reply with only its envelope has no
  outcome. Complete shows the receipt as
  the daemon gives it. Resolve-duplicate's `partiallyApplied` outcome carries
  the kept memory ids and `skippedCount`; the page shows how many records were
  kept and how many were skipped, not the ids.
- **Refusals.** Reasons are reason codes. moot-mgr passes only
  `action-conflict`, `action-refused`, `authority-insufficient`,
  `daemon-blocked`, `review-session-stale`, `unexpected-failure`,
  `ever-accepted` and `above-unlock`, and shows any other as `unknown`. The
  page shows each code's text from the lane panel's table, never the daemon's
  message. Today's daemon sends `ever-accepted`, `above-unlock` and the
  `partiallyApplied` outcome, which the community-1.1 contract does not name.

### 17.9 LAN control, Obsidian sync and transfer: features 7, 8 and 9

The page runs LAN sharing, Obsidian sync and transfer through the Community
LAN, Obsidian and transfer endpoints, one lane call per route, each route behind
§17.1's gate. A route that changes state is a `POST`; so are the two plan
routes, whose body carries a typed path.

- **LAN control (7).** `GET /api/lane/lan` (`moot_community_lan_status`) shows
  the serving state: stopped, starting, active with its endpoint and credential
  state, or interrupted, blocked or failed with a reason.
  `GET /api/lane/lan/policy` (`moot_community_lan_policy`) shows how many
  records the sharing policy serves and withholds, and its description. Start,
  stop and refresh eligibility are `POST`s of `{}` under `/api/lane/lan/`. Stop
  waits for a confirm step; Cancel sends nothing.
- **Obsidian sync (8).** `GET /api/lane/obsidian` (`moot_community_obsidian_status`)
  shows the sync state with its counts and the last checkpoint;
  `GET /api/lane/obsidian/authorization` shows the vault's authorization and
  display name. Select vault posts a typed path; enable, disable and retry post
  `{}`. Disable waits for a confirm step.
- **Transfer (9).** Import: choose a source (`POST /api/lane/transfer/import-source`,
  a typed path), plan (`/import-plan`, a typed path) and run (`/import-execute`,
  the plan's token). Export: choose a destination (`/export-destination`, a typed
  folder and a file name), read the scopes (`GET /api/lane/transfer/export-scopes`),
  plan (`/export-plan`, the folder, the file name and a scope) and run
  (`/export-execute`, the plan's token). A run returns a job id.
  `GET /api/lane/transfer/job?jobID=` reads the job's state, and
  `POST /api/lane/transfer/job-cancel` cancels it after a confirm step. The page
  reads a running job every 2 seconds while its panel is open, and stops when
  the job ends, the daemon no longer knows it, a read fails, or the panel
  closes. A completed job's receipt is selectable text.
- **Bodies.** Every `POST` body has exactly its keys, each value a non-empty
  string. The server checks, in this order and each with no lane call: the
  body (`400` `invalid_request`), the export file name (`400`
  `invalid_file_name`: 1 to 255 UTF-8 bytes, no `/`, `\` or NUL, not `.` or
  `..`), an offered id (`400` `invalid_request`, below), and the path (`400`
  `invalid_path`, below).
- **Paths (§17.5).** On macOS the Swift server makes a plain bookmark from the
  typed path (`bookmarkData(options: [])`, no security scope) and sends it
  base64-encoded, with the path's last component as the display name where the
  call takes one (select vault, import source). A path that is not absolute,
  names nothing that exists, ends in an empty, `.` or `..` component, or cannot
  become a bookmark is `400` `invalid_path`, before any daemon call. The path is
  never sent to the daemon, never logged and never echoed in a reply, and the
  daemon's vault location (`vaultURL`) is never read.
- **No record text (§17.2).** The transfer replies pass on only ids, counts,
  states, progress and filtered codes. A format name passes only when it is one
  of the daemon's own two names (`MOOT JSON`, `Unknown`), a scope description
  only when it is the daemon's one literal, and a receipt only in the shape
  `import-<job id>-<digits>` or `export-<job id>-<digits>` of its own job; any
  other format is shown as `unknown`, and any other description or receipt is
  dropped. Plan and scope tokens go back to the server but are never shown.
- **Only what a read offered.** Export plan takes only a scope the latest scope
  read offered. Import and export execute take only the token of a plan the
  latest plan read of that direction offered, and a plan is offered only when
  the daemon permits it to run. Job status and job cancel take only a job id
  the latest run, job read or cancel offered. Anything else is `400` with no
  lane call, and nothing has a default. Every accepted run or cancel drops every
  transfer offer before its lane call, in the same step as its check, and counts
  as in flight until its lane call answers, whatever the answer; it then offers
  only the job id its own reply carries, and only when no later run or cancel
  began. A read records what it offered only when no run or cancel is in flight
  when it starts and when it records, and none began in between. A read that
  does not read (a failed call, a refusal, a reply that does not decode, or an
  outcome that offers nothing) clears its offer under the same rule. Import source and export destination take
  no offered id, and LAN control and Obsidian sync take no ids.
- **Replies.** moot-mgr's reply to a write names the action and the ids
  moot-mgr sent, taken from its own request, plus the outcome the daemon's
  reply carries. moot-mgr reads no argument back from the daemon's reply,
  whether or not the daemon echoes it; a reply with only its envelope has no
  outcome.
- **Refusals.** Reasons are reason codes. moot-mgr passes only these, and shows
  any other as `unknown`: for LAN control `lan-authority-missing`,
  `lan-policy-forbidden`, `lan-network-unavailable`, `lan-credential-expired`,
  `unexpected-failure` and `daemon-blocked`; for Obsidian sync
  `vault-authorization-missing`, `vault-access-revoked`, `sync-not-retryable`,
  `unexpected-failure` and `daemon-blocked`; for transfer `plan-stale`,
  `policy-refused`, `permission-revoked`, `job-interrupted`, `destination-exists`,
  `unexpected-failure` and `daemon-blocked`. The page shows each code's text
  from the lane panel's table, never the daemon's message.
- **Daemon gaps.** The daemon denies an export plan whose file name it refuses
  with reason `input-malformed` or `destination-forbidden`. Neither is a known
  code, so the page shows `unknown`. moot-mgr's own file name check refuses
  first every name that gives `input-malformed` (400 `invalid_file_name`).
