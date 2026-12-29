// EstateDreamingSink.swift
// Over 150 lines: every method calls the sink's private stored closures, so they stay in its file (S-551 item 4).
//
// Production adapter that binds `DreamingProposalSink` to a live
// GeniusLocusKit estate for dreamed-tunnel writes, proposals, diaries,
// recall-trace pruning, retirement, and cycle audit markers.
//
// ── Why this lives in NeuronKit, not GeniusLocusKit ──────────────────────
// `DreamingProposalSink` is declared here in NeuronKit. A conforming type
// must import NeuronKit. GeniusLocusKit is a dependency of NeuronKit (GLK
// sits below NK in the stack), so GLK cannot import NK without creating a
// circular package dependency. NeuronKit is the only package that can see
// both the protocol and the GLK estate surface, making it the natural home
// for this adapter — the same constraint that placed `EstateDreamingReader`
// here.
//
// ── Write path ────────────────────────────────────────────────────────────
// `writeDreamedTunnels(_:changedBy:now:)` delegates to the GLK dream sink,
// which creates dreamed tunnels or revives retired dreamed pairs without
// proposals. Candidate IDs are minted here at the I/O edge so the daemon
// remains deterministic. GLK leaves declared pairs untouched.
//
// `propose(_:now:)` delegates to `GeniusLocusKit.propose(_:_:now:)`; the
// caller's cycle instant stamps the proposal's `filedAt`. GLK maps the
// Brain-layer `ProposalKind` to the substrate's `LocusKit.ProposalKind` via
// `mapBrainKindToSubstrate` and dispatches to `Estate.propose`. The GLK verb
// surface is the only legal write path (B-1).
//
// `recordCycleDiary(_:now:)` delegates to `GeniusLocusKit.addDiaryEntry(in:_:now:)`,
// passing the caller's cycle instant. That GLK Brain-layer extension method
// caches a `DrawerStore` per handle (the same lazy-registry pattern GrantStore
// uses) and forwards to `DrawerStore.addDiaryEntry`. The estate's diary store sits inside the same
// LocusKit SQLite database as the estate's drawers; sharing the cached store
// keeps writes serialised through the LocusKit actor without a second file
// handle.

import Foundation
import OSLog
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// Production adapter that binds `DreamingProposalSink` to a live estate.
///
/// `EstateDreamingSink` bridges the dreaming daemon's writes to GLK estate verbs:
///
/// - `writeDreamedTunnels(_:changedBy:now:)` → `GeniusLocusKit.writeDreamedTunnels`
///   (passing ALPHA pairs; creates or revives dreamed tunnels, never proposals)
/// - `propose(_:now:)` → `GeniusLocusKit.propose` (THETA consolidation proposals)
/// - `recordCycleDiary(_:now:)` → `GeniusLocusKit.addDiaryEntry`
/// - `pruneRecallTraces(olderThan:)` → `GeniusLocusKit.pruneRecallTraces`
/// - `retireTunnel(id:changedBy:now:)` → `GeniusLocusKit.retireTunnel`
/// - Cycle start/end markers → `GeniusLocusKit.appendDreamCycleMarker`
///
/// Together with `EstateDreamingReader`, this adapter keeps the daemon's
/// substrate access on the B-1-compliant estate surface.
public struct EstateDreamingSink: DreamingProposalSink {

    private let estateUUID: UUID
    private let writeProposal: @Sendable (ProposeFrame, Date) async throws -> Proposal
    private let writeDiary: @Sendable (DiaryEntry, Date) async throws -> Void
    private let pruneTraces: @Sendable (Date) async throws -> Int
    private let retire: @Sendable (String, String, Date) async throws -> Void
    private let writeDreams: @Sendable ([DreamedTunnelCandidate], Int, String, Date) async throws -> DreamedTunnelReport
    private let appendStartMarker: @Sendable (String, Date) async throws -> Void
    private let appendEndMarker: @Sendable (String, Date) async throws -> Void

    /// Construct a sink over the addressed estate.
    ///
    /// - Parameters:
    ///   - handle: the estate to write to.
    ///   - kit: the GeniusLocusKit actor that owns the estate registry.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        self.init(
            estateUUID: handle.estateUUID,
            propose: { try await kit.propose(handle, $0, now: $1) },
            addDiaryEntry: { try await kit.addDiaryEntry(in: handle, $0, now: $1) },
            pruneRecallTraces: { try await kit.pruneRecallTraces(in: handle, olderThan: $0) },
            retireTunnel: { try await kit.retireTunnel(in: handle, id: $0, changedBy: $1, now: $2) },
            writeDreamedTunnels: {
                try await kit.writeDreamedTunnels(in: handle, $0, limit: $1, changedBy: $2, now: $3)
            },
            appendStartMarker: {
                try await kit.appendDreamCycleMarker(in: handle, phase: .start, sessionID: $0, now: $1)
            },
            appendEndMarker: {
                try await kit.appendDreamCycleMarker(in: handle, phase: .end, sessionID: $0, now: $1)
            }
        )
    }

    /// Inject only the estate writes; proposal telemetry stays in the adapter.
    internal init(
        estateUUID: UUID,
        propose: @escaping @Sendable (ProposeFrame, Date) async throws -> Proposal,
        addDiaryEntry: @escaping @Sendable (DiaryEntry, Date) async throws -> Void,
        pruneRecallTraces: @escaping @Sendable (Date) async throws -> Int,
        retireTunnel: @escaping @Sendable (String, String, Date) async throws -> Void,
        writeDreamedTunnels: @escaping @Sendable ([DreamedTunnelCandidate], Int, String, Date) async throws -> DreamedTunnelReport,
        appendStartMarker: @escaping @Sendable (String, Date) async throws -> Void,
        appendEndMarker: @escaping @Sendable (String, Date) async throws -> Void
    ) {
        self.estateUUID = estateUUID
        self.writeProposal = propose
        self.writeDiary = addDiaryEntry
        self.pruneTraces = pruneRecallTraces
        self.retire = retireTunnel
        self.writeDreams = writeDreamedTunnels
        self.appendStartMarker = appendStartMarker
        self.appendEndMarker = appendEndMarker
    }

    // MARK: - DreamingProposalSink

    /// Forward passing ALPHA pairs to the GLK dream sink in one bounded batch.
    /// Each candidate gets a fresh ID at this I/O edge; GLK ignores it on revival.
    /// The batch size bounds creates plus revivals, and errors propagate unchanged.
    public func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws {
        guard !pairs.isEmpty else { return }
        _ = try await writeDreams(
            pairs.map {
                DreamedTunnelCandidate(
                    sourceDrawerID: $0.sourceDrawerID,
                    targetDrawerID: $0.targetDrawerID,
                    gate: .passed,
                    newTunnelID: UUID()
                )
            },
            pairs.count,
            changedBy,
            now
        )
    }

    /// Emit a proposal for a novel candidate alignment (step 6).
    ///
    /// Delegates to `GeniusLocusKit.propose(_:_:now:)`, which maps the
    /// Brain-layer `ProposeFrame.kind` to the substrate ProposalKind
    /// via `mapBrainKindToSubstrate` and dispatches to `Estate.propose`.
    /// After a successful write, notifies the topology worker via
    /// `Intellectus.report(.event(kind: .think, ...))`. The caller's cycle
    /// `now` stamps both the stored proposal's `filedAt` and the think event.
    public func propose(_ frame: ProposeFrame, now: Date) async throws {
        let proposal = try await writeProposal(frame, now)
        Intellectus.report(.event(
            kind: .think,
            nounType: Int(NounType.proposal.rawValue),
            rowID: proposal.id,
            estate: estateUUID.uuidString,
            ts: now.timeIntervalSince1970
        ))
    }

    /// Record exactly one diary entry summarising the cycle (step 7).
    ///
    /// Delegates to `GeniusLocusKit.addDiaryEntry(in:_:now:)` with the
    /// caller's cycle `now`, which resolves the estate handle to its cached
    /// DrawerStore and calls `DrawerStore.addDiaryEntry`.
    public func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws {
        try await writeDiary(entry, now)
    }

    /// Delete recall-trace rows whose `recalledAt` is strictly before
    /// `cutoff`. Called after the reward sweep to keep the table bounded.
    /// Delegates to `GeniusLocusKit.pruneRecallTraces(in:olderThan:)`.
    ///
    /// - Parameter cutoff: rows with `recalledAt < cutoff` are deleted.
    /// - Returns: the number of rows deleted.
    @discardableResult
    public func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int {
        try await pruneTraces(cutoff)
    }

    /// Retire a tunnel by flipping bit 13 of its `operationalBitmap`.
    ///
    /// Called by OMEGA through the GLK seam (B-1 compliance). Delegates to
    /// `GeniusLocusKit.retireTunnel(in:id:changedBy:now:)`.
    public func retireTunnel(id tunnelId: String, changedBy: String, now: Date) async throws {
        try await retire(tunnelId, changedBy, now)
    }

    /// Dream-cycle bracket, start side: appends a `dreamStart` audit
    /// marker through the GLK seam. Best-effort — a marker failure must
    /// never fail the cycle (mirrors the drain worker's marker posture).
    public func dreamCycleWillStart(sessionID: String, now: Date) async {
        do {
            try await appendStartMarker(sessionID, now)
        } catch {
            // Best-effort, but LOGGED: a silently failing marker facility
            // defeats the audit purpose with no operator signal.
            Self.sinkLog.warning("dreamStart marker failed for session \(sessionID, privacy: .public): \(error, privacy: .public)")
        }
    }

    /// Dream-cycle bracket, end side — same session id as the start.
    public func dreamCycleDidEnd(sessionID: String, now: Date) async {
        do {
            try await appendEndMarker(sessionID, now)
        } catch {
            Self.sinkLog.warning("dreamEnd marker failed for session \(sessionID, privacy: .public): \(error, privacy: .public)")
        }
    }

    /// Marker-failure logger (subsystem/category per the fleet logging rule).
    private static let sinkLog = Logger(subsystem: NeuronKitLogging.subsystem, category: "NeuronKit")
}
