import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Write the gated REM-ALPHA candidates as dreamed tunnels (R-284;
    /// NEURONKIT_SPEC § 12.5, § 12.8, B-2).
    ///
    /// Per candidate, in input order: a `.notPassed` candidate is skipped; a
    /// pair with a declared tunnel, or with a dreamed tunnel that is not
    /// retired, is left alone; a pair whose dreamed tunnel is retired has it
    /// revived through `Estate.unretireTunnelAudited`; an unlinked pair gets
    /// one new tunnel (kind `.references`, label `co-recall`, origin class
    /// `.derived`, lifecycle `.active`, dreamed provenance bit 0) between the
    /// two drawers' wings and rooms, through `Estate.addTunnelAudited`. Each
    /// create or revival runs in one LocusKit transaction with LocusKit's own
    /// audit event (verb `capture` or `mutate`, actor `changedBy`) using the
    /// caller's `now`, and counts toward `limit`; once `limit` writes are made,
    /// later writable candidates report `.boundReached`. A negative `limit`
    /// allows no write.
    /// Tunnels written earlier in the call are seen by later candidates, so a
    /// pair repeated in one call is written once. This is the method NeuronKit's
    /// `EstateDreamingSink.writeDreamedTunnels(_:changedBy:now:)` calls for the
    /// dreaming daemon (B-1), with `DreamingDaemon.runCycle(now:sessionID:)`'s
    /// REM-ALPHA pairs.
    ///
    /// The call reads the estate's tunnels once, before the first candidate,
    /// and classifies every pair against that view. It assumes one dream-sink
    /// caller per estate at a time (the dreaming daemon's cycle): a tunnel
    /// written by another caller during the call is not seen.
    ///
    /// The candidate's endpoints are two distinct drawers; the § 12.3 pairing
    /// never emits a drawer paired with itself.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` for a stale handle and
    ///   `estateQuiesced` for a quiesced or draining one, before any read;
    ///   errors from reads or audited writes propagate unchanged. An audit
    ///   failure leaves nothing written for that candidate and is thrown
    ///   unchanged. Writes for earlier candidates stay written.
    func writeDreamedTunnels(
        in handle: EstateHandle,
        _ candidates: [DreamedTunnelCandidate],
        limit: Int,
        changedBy: String,
        now: Date
    ) async throws -> DreamedTunnelReport {
        // Quiesced and draining estates refuse the write, as Rust's
        // `estate_for_verb` does, before any read.
        try requireMounted(handle, verb: "writeDreamedTunnels")
        let estate = try estate(for: handle)
        // One read of the estate's tunnels; writes below update this view.
        var tunnels = try await estate.allTunnels()
        var writes = 0
        var outcomes: [DreamedTunnelOutcome] = []
        outcomes.reserveCapacity(candidates.count)

        for candidate in candidates {
            guard candidate.gate == .passed else {
                outcomes.append(.gateNotPassed)
                continue
            }
            let a = candidate.sourceDrawerID, b = candidate.targetDrawerID
            let state = Self.dreamedPairState(tunnels, a, b)
            if state.isWritable && writes >= limit {
                outcomes.append(.boundReached)
                continue
            }
            switch state {
            case .declared(let id):
                outcomes.append(.declaredTunnelPresent(tunnelID: id))
            case .dreamedLive(let id):
                outcomes.append(.dreamedTunnelPresent(tunnelID: id))
            case .dreamedRetired(let id):
                let revived = try await estate.unretireTunnelAudited(id: id, changedBy: changedBy, now: now)
                if let slot = tunnels.firstIndex(where: { $0.id == id }) {
                    tunnels[slot] = revived
                }
                writes += 1
                outcomes.append(.revived(tunnelID: id))
            case .unlinked:
                switch try await Self.dreamedEndpoints(estate, a, b) {
                case .missing(let drawerID):
                    outcomes.append(.endpointMissing(drawerID: drawerID))
                case .placed(let source, let target):
                    let tunnel = Tunnel(
                        id: candidate.newTunnelID.uuidString,
                        sourceWing: source.wing, sourceRoom: source.room, sourceDrawerId: a,
                        targetWing: target.wing, targetRoom: target.room, targetDrawerId: b,
                        label: DreamedTunnelDefaults.label, kind: .references,
                        // Origin class sits in operational bits 6-8; lifecycle
                        // (bits 3-5) stays 0 = active, and the retired bit is clear.
                        operationalBitmap: Int64(TunnelOriginClass.derived.rawValue) << 6,
                        addedBy: changedBy, filedAt: now
                    ).withDreamedProvenance()
                    // The store stamps the adjective tier and returns the row as stored.
                    let stored = try await estate.addTunnelAudited(tunnel, changedBy: changedBy, now: now)
                    tunnels.append(stored)
                    writes += 1
                    outcomes.append(.created(tunnelID: stored.id))
                }
            }
        }
        return DreamedTunnelReport(outcomes: outcomes)
    }
}

/// The fixed label of a dream-sink tunnel.
private enum DreamedTunnelDefaults {
    /// Label of a dreamed tunnel: the co-recall evidence that formed it.
    static let label = "co-recall"
}
