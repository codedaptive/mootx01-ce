// This file stays over the 150-line limit: every writer of the actor's
// private(set) state (`recordCall`) must stay in the file that declares it,
// beside the stored properties and the init.

/// Per-session mode sticky state and call counters for the modes coaching system.
///
/// ## Lifecycle
///
/// One `ModeSessionState` instance is created per `ToolDispatcher`. For the
/// stdio transport (one process per session), this gives per-session stickiness
/// for the session's lifetime. For the HTTP transport (resident process, multiple
/// clients), the dispatcher is shared; the session state is therefore shared too.
///
/// ## Extension point: per-client-id sticky state (HTTP)
///
/// The spec calls for per-client-id mode state with a TTL on the HTTP path. That
/// requires a per-client-id map keyed by the client's session ID, which the HTTP
/// server negotiates during `initialize`. The current implementation uses a single
/// shared instance — correct for stdio (one client per process) and advisory-
/// accurate for HTTP (shared state still applies the last-declared wins rule;
/// two clients may temporarily see each other's mode, which is harmless because
/// modes are advisory). A future HTTP session manager would inject a per-client
/// `ModeSessionState` by wrapping `ToolDispatcher` per request, following the
/// same pattern as `SensitivityGrantLedger`.
///
/// ## Preference keys
///
/// The spec defines two preferences, the fields of the estate's `modes_config`
/// setting (a GeniusLocusKit preferences-table row):
///   `modes.sticky_enabled` (default true)  — when false, mode declarations
///       are accepted and a hint is returned but the sticky state is never set.
///       Advisory-only mode is the result, same as absent sticky state. One code
///       path, two reasons (off by preference vs off by absence).
///   `modes.coaching_calls` (default 25, 0=off) — how often the coaching block
///       fires. The per-estate equivalent of an explicit per-call counter
///       override.
///
/// Both preferences are read at session start via
/// `GeniusLocusKit.provisionedModesConfig(for:)` and applied by
/// `ToolDispatcher.dispatch` on the first tool call. `applyPreferences` is the
/// seam; `setCoachingCallsX` remains for tests that override the cadence
/// per-call without going through the estate setting.
///
/// ## Bool and bitmap discipline
///
/// No Bool stored properties on session state. The `stickyEnabled` preference
/// is a computed accessor over bit 0 of `sessionPreferenceBitmap` (Int64) per
/// the fleet-wide bitmap rule. Bit 1 (`configuredFromEstate`) guards the
/// apply-once contract. This applies to non-persisted actors the same as
/// database entities.
///
/// ## Sendable conformance
///
/// `ModeSessionState` is an `actor`, making it `Sendable`. It is held as `let`
/// in the `Sendable` struct `ToolDispatcher`, satisfying the concurrency checker.

import Foundation

// MARK: - ModeSessionState

/// Actor carrying sticky mode declaration and per-session call counters.
///
/// All mutations are async and actor-isolated — no external synchronization needed.
public actor ModeSessionState: Sendable {

    // MARK: - Preference bitmap
    // Bit assignments for sessionPreferenceBitmap (Int64):
    //   bit 0 — stickyEnabled         (default 1 = true): sticky state is recorded
    //   bit 1 — configuredFromEstate  (default 0 = false): applyPreferences has run
    //   bits 2-63 — reserved

    /// Preference flags for this session (bitmap per fleet-wide house-style rule).
    /// Default value 0b01 = stickyEnabled is on; configuredFromEstate starts false.
    private var sessionPreferenceBitmap: Int64 = 0b01

    /// When false, mode declarations are accepted and may produce hints, but the
    /// sticky state is never updated — same advisory-only code path as absent state.
    /// Default per spec: true. The estate setting field is `modes_config.sticky_enabled`.
    public var stickyEnabled: Bool {
        get { sessionPreferenceBitmap & (1 << 0) != 0 }
        set {
            if newValue { sessionPreferenceBitmap |= (1 << 0) }
            else { sessionPreferenceBitmap &= ~(1 << 0) }
        }
    }

    /// Whether `applyPreferences` has been called at least once this session.
    ///
    /// Guards the apply-once contract in `ToolDispatcher.dispatch`: the first
    /// tool call reads the estate's `modes_config` setting and calls
    /// `applyPreferences`; all subsequent calls skip the read (one small table
    /// read, but idempotency is cleaner and avoids unnecessary async work on
    /// every call).
    ///
    /// Backed by bitmap bit 1 per fleet-wide house-style rule (no Bool stored
    /// properties, even on non-persisted session actors).
    var configuredFromEstate: Bool {
        get { sessionPreferenceBitmap & (1 << 1) != 0 }
        set {
            if newValue { sessionPreferenceBitmap |= (1 << 1) }
            else { sessionPreferenceBitmap &= ~(1 << 1) }
        }
    }

    /// How many moot tool calls between coaching blocks. 0 = off.
    /// Default per spec: 25. The estate setting field is `modes_config.coaching_calls`.
    public var coachingCallsX: Int = 25

    // MARK: - Sticky state

    /// The last-declared mode declaration, retained as the session default.
    ///
    /// A bare mode name (no variant) clears any prior variant for that mode but
    /// keeps the mode name for attribution. A declaration for a *different* mode
    /// replaces the previous declaration entirely.
    ///
    /// Never set when `stickyEnabled == false`.
    private(set) var stickyDeclaration: ModeDeclaration? = nil

    // MARK: - Sticky recall answer mode

    /// The answer mode raw value for the current sticky Recall variant, or `nil`
    /// when no sticky Recall=<variant> is set.
    ///
    /// Injected as the `answer` argument by the pre-decode transform hook when
    /// `answer` is absent from the call arguments and the session has a sticky
    /// Recall variant. Per-call explicit `answer` always wins — the transform hook
    /// only injects when the argument is absent.
    ///
    /// Returns `"auto"` for `Recall=Auto`, `"never"` for `Recall=Rows`,
    /// `"always"` for `Recall=Answer`.
    public var stickyRecallAnswerMode: String? {
        stickyDeclaration?.recognizedRecallVariant?.answerModeRawValue
    }

    // MARK: - Call counters

    /// Total calls recorded this session.
    private(set) var totalCallCount: Int = 0

    /// Calls per tool name.
    private(set) var toolCallCounts: [String: Int] = [:]

    /// The tool name dispatched in the immediately preceding call (for bigram tracking).
    private var lastToolName: String? = nil

    /// Next-call bigram frequency: "toolA→toolB" → count.
    private(set) var bigramCounts: [String: Int] = [:]

    /// Mode attribution: mode name → calls attributed to that mode.
    /// Attribution uses the declared mode when present, otherwise infers from the
    /// tool name via `MootMode.inferredBundle(for:)`.
    private(set) var modeAttributionCounts: [String: Int] = [:]

    // MARK: - Init

    public init() {}

    // MARK: - Recording a call

    /// Record a completed tool call and return the new total call count.
    ///
    /// - Parameters:
    ///   - toolName: The MCP tool name that was dispatched.
    ///   - mode: The parsed mode declaration from the `mode` arg, or nil when absent.
    /// - Returns: The updated `totalCallCount` after recording this call.
    @discardableResult
    public func recordCall(toolName: String, mode: ModeDeclaration?) -> Int {
        // Update sticky when a mode arg is present, sticky is enabled, AND the mode
        // name is recognized. An unrecognized mode declaration is IGNORED ENTIRELY for
        // sticky purposes: it must not clobber an existing valid sticky
        // declaration. The AI is still notified via a hint line (handled by the
        // dispatch layer), so the fail-open contract is preserved — only sticky state
        // is unaffected.
        if stickyEnabled, let m = mode, m.recognizedMode != nil {
            stickyDeclaration = m
        }

        totalCallCount += 1
        toolCallCounts[toolName, default: 0] += 1

        // Bigram: record toolA→toolB pair from the previous call.
        if let last = lastToolName {
            let bigram = "\(last)→\(toolName)"
            bigramCounts[bigram, default: 0] += 1
        }
        lastToolName = toolName

        // Mode attribution: declared mode name beats inferred bundle.
        let attributedMode: String?
        if let m = mode, m.recognizedMode != nil {
            attributedMode = m.modeName
        } else {
            attributedMode = MootMode.inferredBundle(for: toolName)?.rawValue
        }
        if let m = attributedMode {
            modeAttributionCounts[m, default: 0] += 1
        }

        return totalCallCount
    }
}
