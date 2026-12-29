import Foundation
import GeniusLocusKit
import LocusKit

/// One read's audit outcomes across the several lookups the read makes, so
/// no drawer is audited twice in one read and a drawer whose audit failed in
/// one lookup stays out of every later one. Ids are compared by `LocusID.key`,
/// so either port's spelling of a drawer id is the same drawer.
struct ReadUnderGrantReadGate {
    let estateID: UUID
    let grantID: UUID?
    /// Whether a grant lifts this read's ceiling; without one nothing is
    /// audited and every drawer passes.
    let live: Bool
    /// Each id decided so far, by `LocusID.key`: `true` when it may be served.
    private var decided: [String: Bool] = [:]

    init(estateID: UUID, grantID: UUID?, live: Bool) {
        self.estateID = estateID
        self.grantID = grantID
        self.live = live
    }

    /// The gate for one read of `handle`'s estate under `context`: live
    /// exactly when the context carries a grant ceiling.
    init(handle: EstateHandle, context: AriaV2MemoryOperationContext) {
        self.init(estateID: handle.estateUUID, grantID: context.grantID, live: context.grantCeiling != nil)
    }

    /// `drawers` in input order without the ones that may not be served.
    /// Under a live grant each restricted or secret drawer not yet decided is
    /// audited through `write`, once per id, in input order; a drawer whose
    /// audit fails now or failed in an earlier call is dropped, and each new
    /// failure's line goes to stderr. Normal and elevated drawers are never
    /// audited.
    mutating func admit(
        _ drawers: [Drawer], write: (ReadUnderGrantCandidate) async throws -> Void
    ) async -> [Drawer] {
        guard live else { return drawers }
        var seen = Set<String>()
        var undecided: [ReadUnderGrantCandidate] = []
        for drawer in drawers {
            let key = LocusID.key(drawer.id)
            guard decided[key] == nil, seen.insert(key).inserted else { continue }
            undecided.append(ReadUnderGrantCandidate(id: drawer.id, sensitivity: drawer.adjectiveSensitivity))
        }
        let admission = await ReadUnderGrantAudit.admit(
            undecided, estateID: estateID, grantID: grantID, audit: write)
        admission.lines.forEach { Logging.stderr.log($0) }
        let failedIDs = Set(admission.failedIDs)
        for candidate in undecided {
            decided[LocusID.key(candidate.id)] = !failedIDs.contains(candidate.id)
        }
        return drawers.filter { !failed($0.id) }
    }

    /// `admit` one drawer at a time, in order, stopping once `limit` drawers
    /// are served, so a limit counts served drawers and no drawer after the
    /// limit is audited.
    mutating func admit(
        _ drawers: [Drawer], upTo limit: Int, write: (ReadUnderGrantCandidate) async throws -> Void
    ) async -> [Drawer] {
        var served: [Drawer] = []
        for drawer in drawers {
            guard served.count < limit else { break }
            served += await admit([drawer], write: write)
        }
        return served
    }

    /// Whether `id`'s audit failed in this read.
    func failed(_ id: String) -> Bool {
        decided[LocusID.key(id)] == false
    }
}
