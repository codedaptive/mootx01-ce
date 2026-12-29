// DreamingProposalSink.swift
//
// The write seam of `DreamingDaemon` (DreamingDaemon.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// The dreaming daemon's only write path. REM-ALPHA sends passing pairs
/// through `writeDreamedTunnels`, while REM-THETA emits proposals. The seam
/// also records cycle diaries, prunes stale recall traces, retires unreinforced
/// dreamed tunnels (OMEGA), and appends start/end cycle audit markers.
///
/// `EstateDreamingSink` binds every write to GeniusLocusKit estate verbs
/// (B-1): `writeDreamedTunnels`, `propose`, `addDiaryEntry`,
/// `pruneRecallTraces`, `retireTunnel`, and `appendDreamCycleMarker`.
public protocol DreamingProposalSink: Sendable {

    /// Emit a proposal for a novel candidate alignment (step 6). Maps to
    /// the estate `propose` verb in production. `now` is the caller's cycle
    /// timestamp: it stamps the stored proposal row and the sink's proposal
    /// telemetry.
    func propose(_ frame: ProposeFrame, now: Date) async throws

    /// Write passing REM-ALPHA pairs without filing proposals. Production
    /// creates dreamed tunnels or revives retired dreamed pairs through GLK,
    /// leaving declared tunnels untouched. Errors propagate to the cycle.
    func writeDreamedTunnels(_ pairs: [DreamTunnelPair], changedBy: String, now: Date) async throws

    /// Record exactly one diary entry summarising the cycle (step 7). `now` is
    /// the caller's cycle instant, passed to the estate's diary write.
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws

    /// Delete recall-trace rows whose `recalledAt` is strictly before
    /// `cutoff`. Called after the reward sweep to keep the table bounded.
    /// Returns the number of rows deleted. Implementations that do not
    /// persist trace rows may return 0 without error (e.g. in-memory
    /// test fakes).
    ///
    /// - Parameter cutoff: rows with recalledAt < cutoff are deleted.
    @discardableResult
    func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int

    /// Retire a tunnel by flipping bit 13 of its `operationalBitmap`.
    ///
    /// Called by OMEGA after determining that the dreamed tunnel is unreinforced
    /// within the OMEGA window. The tunnel is removed from active reads but
    /// preserved for audit — reversible if future co-recall reinforces it again.
    /// Implementations that do not persist tunnels (e.g. in-memory test fakes)
    /// may no-op or track the call for test inspection.
    ///
    /// - Parameters:
    ///   - id:        the tunnel row id to retire.
    ///   - changedBy: agent name performing the retirement.
    ///   - now:       deterministic clock value from the caller.
    func retireTunnel(id: String, changedBy: String, now: Date) async throws

    /// Dream-cycle lifecycle bracket, start side. The daemon passes the caller-owned session id unchanged and calls this
    /// before step 1. Production adapters append a `dreamStart` audit
    /// marker so CYCLE-dreamt time is attributable from the audit log.
    /// Non-throwing by design: a marker failure must never fail the cycle.
    func dreamCycleWillStart(sessionID: String, now: Date) async

    /// Dream-cycle lifecycle bracket, end side — same session id as the
    /// matching `dreamCycleWillStart`. Called after the cycle's last write;
    /// an aborted cycle (throw) emits no end marker, which honestly records
    /// the abort in the audit trail.
    func dreamCycleDidEnd(sessionID: String, now: Date) async
}
