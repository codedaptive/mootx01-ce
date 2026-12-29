// The ToolDispatcher struct body: its stored properties and initializers only.
// The stored properties alone exceed the 150-line limit, so this file stays over
// it. Every method lives in a
// `ToolDispatcher+<Concern>.swift` extension file.

import AriaMCPWire

import Foundation
import CognitionKit
import ContextDistillLib
import EideticLib
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LatticeLib
import LocusKit
import MootProductIdentity
import SubstrateML
import VaultKit
// Scoped imports: pull ONLY the lifecycle-cluster classifier from
// SubstrateTypes. A blanket `import SubstrateTypes` collides with LocusKit
// on `LatticeAnchor.udc` (both modules export `LatticeAnchor`), so we import
// just the two enums the fact-timeline tag needs.
import enum SubstrateTypes.RowState
import enum SubstrateTypes.RowStateCluster
// Timing derivation: scoped imports for the same LatticeAnchor-collision
// reason as above — the tool needs only the pure engine and its input tuple,
// plus the HLC cursor type for audit paging.
import struct SubstrateTypes.HLC
import struct NeuronKit.TimingAuditEvent
import func NeuronKit.deriveTimings

/// Dispatch a parsed `tools/call` against one or more GeniusLocusKit
/// estates opened in the same kit instance.
///
/// The dispatcher carries one `GeniusLocusKit` reference and a map of
/// the estates it can address, keyed by `estateUUID`. One of those is
/// the default estate. Each tool call is admitted by name against the v2
/// catalog and routed to the operation that serves it. Outcomes — success
/// payloads or substrate refusals — map to MCP `tools/call` result shapes;
/// out-of-band failures (unknown tool, malformed arguments, unknown
/// `estateID`) surface as JSON-RPC error responses instead.
///
/// ## Multi-estate addressing and the I-13 boundary
///
/// Every estate this dispatcher addresses is already `open` in the one
/// `GeniusLocusKit` actor on this device — entries in the kit's
/// in-process registry. Routing by `estateID` selects among *locally*
/// open estates; it never crosses a device or process boundary. This
/// is the ARIA access surface where federation is *mediated* (spec
/// invariant I-13); the substrate-to-substrate mechanism does not live
/// here. A caller that omits `estateID` targets the default estate.
///
/// The estate map and kit are captured immutably; the dispatcher is not
/// an actor because all mutable state lives inside `GeniusLocusKit`,
/// which is itself an actor and serializes its per-estate work. Adding
/// an estate produces a new dispatcher (`registering(_:)`) rather than
/// mutating in place, keeping the value semantics of a `Sendable`
/// struct. The dispatcher's methods are async because every downstream
/// call into the kit is async.
public struct ToolDispatcher: Sendable {
    public let kit: GeniusLocusKit

    /// The default estate's handle — the target when a tool call omits
    /// `estateID`. Stored as a property for readers of `.handle`.
    public let handle: EstateHandle

    /// Every estate this dispatcher can address, keyed by `estateUUID`.
    /// Seeded with the default estate by `init(kit:handle:)`; grown by
    /// `registering(_:)`.
    let estates: [UUID: EstateHandle]

    /// In-process registry tracking async vault import and export jobs.
    /// Shared across all dispatchers derived from this one via
    /// `registering(_:)` so job polling works regardless of which estate
    /// is the dispatch target. Actor-isolated (Sendable) — safe in the
    /// immutable Sendable struct.
    let jobRegistry: VaultJobRegistry

    /// Session-scoped ledger of drawer ids surfaced by `moot_memory_search`.
    /// Consulted by dereference verbs to trigger reward-trace marking.
    /// Actor-isolated (Sendable) — safe in the immutable Sendable struct.
    /// Shared across dispatchers derived via `registering(_:)` so a search
    /// in one estate and a dereference in another within the same session
    /// are still correlated.
    let recallLedger: SurfacedRecallLedger

    /// sensitivity unlock: daemon-RAM-only grant ledger for the
    /// restricted/secret sensitivity tiers. Actor-isolated (Sendable) — safe
    /// in the immutable Sendable struct. Shared across dispatchers derived
    /// via `registering(_:)` for the same reason `recallLedger` is: exactly
    /// one instance lives for the lifetime of one `mootx01 serve` process,
    /// so "daemon restart = everything locked" falls out of
    /// `ToolDispatcher` construction rather than needing special-cased
    /// reset logic. See `SensitivityGrantLedger`'s own doc comment.
    let sensitivityUnlockLedger: SensitivityGrantLedger

    /// Live or frozen. A frozen dispatcher refuses every tool in
    /// `ToolMutationInventory.frozenRefusedTools`, runs `moot_memory_search`
    /// with internal origin (no recall-trace rows, no dreaming enqueue), and
    /// skips the reward mark in `AriaV2SurfacedRecallUsageLedger`. Resolved once at construction:
    /// from the explicit `posture:` argument when the host passes one
    /// (`mootx01 serve --frozen`), else from `MOOTX01_FROZEN` in the injected
    /// environment. Forwarded unchanged by `registering(_:)` and
    /// `withMonitoringControl(_:)`, so one serve process has one posture.
    public let posture: EstatePosture

    /// Resolved once from the host override or the user's settings and retained
    /// unchanged by `registering(_:)` and `withMonitoringControl(_:)`.
    let referenceExpansionLimits: ReferenceExpansionLimits

    /// Injection seam for daemon telemetry monitoring state.
    ///
    /// Nil when the host has no stats store wired (stdio mode, test harnesses,
    /// provision-less contexts). The concrete implementation (AriaResident's
    /// `StatsStoreMonitoringControl`) wraps the `StatsStore` actor — AriaMcpKit
    /// never imports ObserverSink or IntellectusLib directly. Sendable because
    /// `MonitoringControl` requires `Sendable`.
    let monitoringControl: (any MonitoringControl)?

    /// The build serial for this running executable, surfaced by
    /// `moot_estate_ping` so drivers can confirm they are talking to the
    /// most recently compiled build.
    ///
    /// Computed once at dispatcher construction and stored here — not
    /// recomputed on every ping call.
    public let buildSerial: String

    /// The host identity written into rows this dispatcher files (memories,
    /// tunnels, facts). Injected at construction rather than hardcoded so the
    /// shared `ToolDispatcher` implementation correctly stamps provenance for
    /// whichever binary is hosting it — "aria-mcp-server" for the standalone
    /// reference server, "mootx01" for `mootx01 serve`, etc. Callers that do
    /// not pass an explicit value receive the default "aria-mcp-server".
    public let serverIdentity: String

    /// advisory message when the host has detected a version
    /// mismatch between an installed plugin (e.g. Claude Code's
    /// `mootx01@mootx01`) and this running binary — `nil` when no plugin is
    /// detected or its version matches. Computed once by the host at
    /// construction time (see `MootInstallerCore.VersionSkewAdvisory` in the
    /// `mootx01` app layer — kits do not read `~/.claude/plugins/` or know a
    /// product version themselves; the host injects the precomputed string)
    /// and surfaced verbatim in `moot_estate_ping` / `moot_estate_status` so
    /// a stale plugin or stale binary is visible without a separate check.
    public let versionSkewAdvisory: String?

    /// Upstream-release advisory provider: returns a one-line "a newer
    /// release exists" message (e.g. "v1.0.34 is available (installed
    /// 1.0.33) — upgrade with `mootx01 upgrade`"), or nil when there is
    /// nothing to say. Unlike `versionSkewAdvisory` this is a CLOSURE,
    /// not a startup-computed string: the daemon is long-lived and
    /// releases ship while it is resident, so freshness requires
    /// evaluation at call time. The host owns rate limiting and the
    /// network boundary (see `MootInstallerCore.UpdateAdvisor` — kits
    /// never touch the network themselves); the kit only renders the
    /// returned line. Evaluated in `moot_estate_ping` /
    /// `moot_estate_status` ONLY — the two session-orientation tools —
    /// so every other tool response is untouched and clients are
    /// informed once at orientation time, not nagged per call.
    public let updateAdvisoryProvider: (@Sendable () async -> String?)?

    /// Environment the dispatch-time feature-flag guards read
    /// (`MOOTX01_MEMORY_TOOL`, `MOOTX01_VAULT`). Injected at construction —
    /// defaulting to the process environment — so tests can enable or disable
    /// opt-in surfaces per dispatcher instance instead of mutating the
    /// process-global environment with `setenv`, which races concurrently
    /// running suites under swift-testing's parallel executor.
    public let environment: [String: String]

    /// The selected v2 catalog for this dispatcher's environment and its
    /// capability digest, computed once here. Both are pure functions of
    /// `environment`, which never changes for a dispatcher's life. Computing
    /// them per call would serialize every descriptor to canonical JSON on each
    /// tool call, and those Foundation temporaries accumulate in an
    /// autorelease pool the serve never drains (about 45 MB per call).
    let effectiveRegistry: AriaV2EffectiveRegistry
    let capabilityDigest: String

    /// Pinnable clock for the benchmark replay seam.
    ///
    /// When `MOOT_BENCH_EPOCH_NOW` is set in the process environment (or in the
    /// injected `environment` dict), the clock returns a deterministic sequence
    /// (`base + N seconds`, N incremented per tool call) instead of `Date()`.
    /// Without the env var the behavior is byte-identical to calling `Date()`.
    ///
    /// Every request-path runner calls `benchClock.now()` once at the top of
    /// the `dispatch()` call, then threads the result through to kit entry points.
    /// Daemon and background clocks (dreaming, governor, HLC self-advance) do NOT
    /// route through `benchClock` — they must remain wall-clock for correctness.
    ///
    /// See `BenchClock` for the full contract and `MOOT_BENCH_EPOCH_NOW` for the
    /// env var specification.
    let benchClock: BenchClock

    /// Per-session mode sticky state and call counters for the modes coaching system.
    ///
    /// Actor-isolated (Sendable) — safe in the immutable Sendable struct.
    /// Shared across dispatchers derived via `registering(_:)` and
    /// `withMonitoringControl(_:)` so mode declarations and call counts
    /// accumulate correctly across the full session regardless of which
    /// derived dispatcher a call reaches.
    ///
    /// One instance per `ToolDispatcher` root: stdio = one per process lifetime,
    /// HTTP = one per `mootx01 serve` process (shared across HTTP clients). For
    /// per-client-id stickiness on HTTP, wrap the dispatcher per request with a
    /// fresh `ModeSessionState` keyed by the client's session ID (see
    /// `ModeSessionState` doc comment for the extension point description).
    let modeSessionState: ModeSessionState

    /// Retained current-state cursors for the selected v2 memory inventory.
    /// Shared by every value-semantic dispatcher derived from this session.
    let v2MemoryListCursorSession: AriaV2MemoryListCursorSession

    /// Contradiction analysis references this dispatcher's serve session minted.
    /// Created fresh by the public initializer and shared by every dispatcher
    /// derived from it. Per dispatcher, not process-wide, because references are
    /// minted per serve session and each purge runs on its caller's clock: a cache
    /// shared by dispatchers with different clocks would purge (or LRU-evict)
    /// each other's references, so a valid proposal would read as expired.
    public let contradictionReferences: AriaV2ContradictionReferences

    /// Transform-phase registrations run before argument decode.
    ///
    /// In production this is populated by `ariaV2PreDecodeRegistrations` with the
    /// mode concern's transform hook (strips `mode` global modifier, injects sticky
    /// recall `answer` for `moot_memory_search`). Test code may replace this field
    /// entirely to exercise the transform phase with a custom hook.
    internal var preDecodeRegistrations: [AriaV2ChainRegistration] = []

    /// Construct a single-estate dispatcher. `handle` is registered as
    /// the sole addressable estate and is the default target for calls
    /// that omit `estateID`.
    ///
    /// `buildSerial` defaults to `Self.deriveBuildSerial()` so callers do
    /// not need to know the derivation — pass an explicit value only in
    /// tests or when `MOOTX01_BUILD_SERIAL` is already resolved at a
    /// higher level.
    ///
    /// `serverIdentity` defaults to "aria-mcp-server". Production hosts should
    /// pass their own identity string so rows are stamped with the correct
    /// source (e.g. "mootx01" for `mootx01 serve`).
    /// `referenceExpansionLimits` overrides the user's settings when supplied;
    /// otherwise those settings are loaded once at construction.
    public init(kit: GeniusLocusKit, handle: EstateHandle,
                buildSerial: String = Self.deriveBuildSerial(),
                serverIdentity: String = "aria-mcp-server",
                versionSkewAdvisory: String? = nil,
                updateAdvisoryProvider: (@Sendable () async -> String?)? = nil,
                monitoringControl: (any MonitoringControl)? = nil,
                environment: [String: String] = ProcessInfo.processInfo.environment,
                modeSessionState: ModeSessionState = ModeSessionState(),
                posture: EstatePosture? = nil,
                referenceExpansionLimits: ReferenceExpansionLimits? = nil) {
        self.kit = kit
        self.handle = handle
        self.estates = [handle.estateUUID: handle]
        self.jobRegistry = VaultJobRegistry()
        self.recallLedger = SurfacedRecallLedger()
        self.sensitivityUnlockLedger = SensitivityGrantLedger()
        self.buildSerial = buildSerial
        self.serverIdentity = serverIdentity
        self.versionSkewAdvisory = versionSkewAdvisory
        self.updateAdvisoryProvider = updateAdvisoryProvider
        self.monitoringControl = monitoringControl
        self.environment = environment
        let registry = AriaV2SelectedCatalog.registry(environment: environment)
        self.effectiveRegistry = registry
        // A static catalog always digests; the failure arm is unreachable.
        self.capabilityDigest = try! AriaV2CapabilityDigest.digest(registry: registry)
        // Bench clock reads MOOT_BENCH_EPOCH_NOW from the injected environment dict.
        // In production this is ProcessInfo.processInfo.environment; tests inject
        // a custom dict with or without the pin key as needed.
        self.benchClock = BenchClock(environment: environment)
        self.modeSessionState = modeSessionState
        self.v2MemoryListCursorSession = AriaV2MemoryListCursorSession()
        self.contradictionReferences = AriaV2ContradictionReferences()
        // Hosts that parse `--frozen` pass the posture explicitly; everyone
        // else (the aria-mcp dev server, tests) gets the environment twin.
        self.posture = posture ?? EstatePosture.resolve(frozenFlag: false, environment: environment)
        self.referenceExpansionLimits = referenceExpansionLimits ?? RecallDistillation.referenceExpansionLimits(
            configurationDirectory: MootProductIdentity.Storage.configurationDirectory)
        // Wire the mode concern's pre-decode transform hook: strips the `mode`
        // global modifier before AriaSurfaceDecoder sees the arguments, and injects
        // the sticky recall `answer` for moot_memory_search when absent.
        self.preDecodeRegistrations = ariaV2PreDecodeRegistrations(
            environment: environment,
            modeSessionState: modeSessionState
        )
    }

    /// Internal designated initializer carrying the resolved limits, estate map,
    /// shared ledgers and remaining session state unchanged. Used by
    /// `registering(_:)` and `withMonitoringControl(_:)`; external callers use
    /// the public initializer.
    init(
        kit: GeniusLocusKit, handle: EstateHandle,
        estates: [UUID: EstateHandle], jobRegistry: VaultJobRegistry,
        recallLedger: SurfacedRecallLedger,
        sensitivityUnlockLedger: SensitivityGrantLedger,
        monitoringControl: (any MonitoringControl)?,
        buildSerial: String, serverIdentity: String, versionSkewAdvisory: String?,
        updateAdvisoryProvider: (@Sendable () async -> String?)?,
        environment: [String: String],
        benchClock: BenchClock,
        modeSessionState: ModeSessionState,
        v2MemoryListCursorSession: AriaV2MemoryListCursorSession,
        contradictionReferences: AriaV2ContradictionReferences,
        posture: EstatePosture,
        referenceExpansionLimits: ReferenceExpansionLimits
    ) {
        self.kit = kit
        self.handle = handle
        self.estates = estates
        self.jobRegistry = jobRegistry
        self.recallLedger = recallLedger
        self.sensitivityUnlockLedger = sensitivityUnlockLedger
        self.monitoringControl = monitoringControl
        self.buildSerial = buildSerial
        self.serverIdentity = serverIdentity
        self.versionSkewAdvisory = versionSkewAdvisory
        self.updateAdvisoryProvider = updateAdvisoryProvider
        self.environment = environment
        let registry = AriaV2SelectedCatalog.registry(environment: environment)
        self.effectiveRegistry = registry
        self.capabilityDigest = try! AriaV2CapabilityDigest.digest(registry: registry)
        self.benchClock = benchClock
        self.modeSessionState = modeSessionState
        self.v2MemoryListCursorSession = v2MemoryListCursorSession
        self.contradictionReferences = contradictionReferences
        self.posture = posture
        self.referenceExpansionLimits = referenceExpansionLimits
        // Re-wire the mode concern's pre-decode transform hook using the forwarded
        // environment and modeSessionState. This preserves the production hook on
        // dispatchers produced by registering(_:) and withMonitoringControl(_:).
        self.preDecodeRegistrations = ariaV2PreDecodeRegistrations(
            environment: environment,
            modeSessionState: modeSessionState
        )
    }
}
