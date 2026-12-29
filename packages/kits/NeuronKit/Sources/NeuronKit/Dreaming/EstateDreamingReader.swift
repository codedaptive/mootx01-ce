import Foundation
import GeniusLocusKit

/// Production adapter that binds `DreamingSubstrateReader` to a live
/// GeniusLocusKit estate (NEURONKIT_SPEC § 5 B-1).
///
/// `DreamingSubstrateReader` is the read seam the daemon uses during a
/// cycle. This adapter satisfies it by delegating to the four substrate
/// reads GLK exposes through `recentRecallTraces(in:since:now:)`,
/// `drainDreamingItems(for:)`, `allTunnels(in:)`, and `allActiveTunnels(in:)` — all B-1-compliant
/// calls through the public GeniusLocusKit verb surface.
///
/// ── Why this lives in NeuronKit, not GeniusLocusKit ──────────────────
/// `DreamingSubstrateReader` is declared here in NeuronKit. A conforming
/// type must import NeuronKit. GeniusLocusKit is a dependency of NeuronKit
/// (GLK sits below NK in the stack), so GLK cannot import NK without
/// creating a circular package dependency. NeuronKit is the only package
/// that can see both the protocol and the GLK estate surface, making it
/// the natural home for this adapter.
///
/// ── Co-occurrence algorithm (drain-fed) ──────────────────────────
/// Co-recall pairs are derived from the estate's dreaming queue rather
/// than the drawer graph. Each drained window is the drawer-ID set from
/// one recall event that co-recalled ≥ 2 drawers (a `DreamingItem`
/// payload written by the recall verb when it enqueues the dreaming job).
/// The daemon enumerates unordered pairs within each window and bumps
/// `coRecallCounts` once per pair per window (not per cycle) so counts
/// accumulate across drain events. `drainDreamingWindow()` delegates to
/// `GeniusLocusKit.drainDreamingItems(for:)`, which drains the queue and
/// replies Done to consumed jobs before returning.
public struct EstateDreamingReader: DreamingSubstrateReader {

    private let readTraces: @Sendable (Date, Date) async throws -> [RecallTraceItem]
    private let drainWindows: @Sendable () async throws -> [[String]]
    private let readTunnels: @Sendable () async throws -> [Tunnel]
    private let readActiveTunnels: @Sendable () async throws -> [Tunnel]

    /// Construct an adapter over the addressed estate.
    ///
    /// - Parameters:
    ///   - handle: the estate to read from.
    ///   - kit: the GeniusLocusKit actor that owns the estate registry.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        self.init(
            recentRecallTraces: { try await kit.recentRecallTraces(in: handle, since: $0, now: $1) },
            drainDreamingItems: { try await kit.drainDreamingItems(for: handle) },
            allTunnels: { try await kit.allTunnels(in: handle) },
            allActiveTunnels: { try await kit.allActiveTunnels(in: handle) }
        )
    }

    /// Inject the GLK reads without moving dreamed-tunnel filtering out of the adapter.
    internal init(
        recentRecallTraces: @escaping @Sendable (Date, Date) async throws -> [RecallTraceItem],
        drainDreamingItems: @escaping @Sendable () async throws -> [[String]],
        allTunnels: @escaping @Sendable () async throws -> [Tunnel],
        allActiveTunnels: @escaping @Sendable () async throws -> [Tunnel]
    ) {
        self.readTraces = recentRecallTraces
        self.drainWindows = drainDreamingItems
        self.readTunnels = allTunnels
        self.readActiveTunnels = allActiveTunnels
    }

    // MARK: - DreamingSubstrateReader

    /// Recall-trace rows in the `[since, now]` reward window.
    /// Delegates to `GeniusLocusKit.recentRecallTraces(in:since:now:)`.
    public func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] {
        try await readTraces(since, now)
    }

    /// Drained dreaming-queue windows for the estate.
    ///
    /// Each inner array is the set of drawer IDs from one `DreamingItem`
    /// (one recall event that co-recalled ≥ 2 drawers). Returns an empty
    /// array when the dreaming queue has not been mounted for this estate
    /// yet (no recall has fired since open). Delegates to
    /// `GeniusLocusKit.drainDreamingItems(for:)`.
    public func drainDreamingWindow() async throws -> [[String]] {
        try await drainWindows()
    }

    /// Existing tunnels for duplicate suppression.
    /// Delegates to `GeniusLocusKit.allTunnels(in:)`.
    public func existingTunnels() async throws -> [Tunnel] {
        try await readTunnels()
    }

    /// All non-retired dreamed tunnels.
    ///
    /// Fetches the active-tunnel set from GLK and filters to those with
    /// `isDreamed == true`. Declared tunnels (`isDreamed == false`) are never
    /// returned so OMEGA can never retire them (§ 12.8 guard). Delegates to
    /// `GeniusLocusKit.allActiveTunnels(in:)`.
    public func dreamedActiveTunnels() async throws -> [Tunnel] {
        let active = try await readActiveTunnels()
        return active.filter { $0.isDreamed }
    }
}
