import CognitionKit
import Foundation
import GeniusLocusKit
import LocusKit

extension AriaV2GeniusLocusTranscriptRecallBackend {
    /// `output` as served under the context's live grant: a match whose
    /// drawer is restricted or secret is served only after its
    /// read-under-grant row is written. A match whose row cannot be written is
    /// left out, and the recipe reruns under `filter` without it
    /// (`ReadUnderGrantRankedRecall`). A match whose drawer cannot be read
    /// counts as a failed audit, so it is never served unaudited; a match with
    /// no drawer is served. A rerun that throws or whose strict rerank is not
    /// applied ends the reruns. The result carries the served matches and the
    /// strict outcome of the run that produced them. With no live grant
    /// `output` is returned unchanged.
    func admittedUnderGrant(
        _ output: TranscriptRecall.Output, query: String, filter: Filter, context: AriaV2MemoryOperationContext
    ) async -> TranscriptRecall.Output {
        guard context.grantCeiling != nil else { return output }
        // Read once: the audit rows and every rerun share one instant.
        let now = context.now()
        let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: now)
        var outcome = output.outcome
        var unreadable = Set<String>()
        let served = await ReadUnderGrantRankedRecall.admit(
            output.matches, estateID: handle.estateUUID, grantID: context.grantID,
            candidate: { match in
                let key = LocusID.key(match.id)
                do {
                    return try await kit.getDrawers(in: handle, ids: LocusID.spellings(match.id), hydrationLevel: .structured)
                        .first { LocusID.key($0.id) == key }
                        .map { ReadUnderGrantCandidate(id: $0.id, sensitivity: $0.adjectiveSensitivity) }
                } catch {
                    unreadable.insert(match.id)
                    return ReadUnderGrantCandidate(id: match.id, sensitivity: .secret)
                }
            },
            audit: { candidate in
                if unreadable.contains(candidate.id) { throw TranscriptAdmissionStop.unreadableDrawer }
                try await writer.write(candidate)
            },
            rerun: { excluded in
                let rerun = try await TranscriptRecall().run(
                    input: .init(
                        query: query, filter: .all([filter, .not(.idIn(Set(LocusID.spellings(excluded))))]), now: now),
                    estate: handle, kit: kit)
                guard rerun.outcome.status == .applied else { throw TranscriptAdmissionStop.strictRerankNotApplied }
                outcome = rerun.outcome
                return rerun.matches
            })
        return TranscriptRecall.Output(matches: served, outcome: outcome)
    }
}

/// Why a transcript match's audit fails without a write (its drawer could not
/// be read), or why the reruns end (the rerun's strict rerank was not applied).
private enum TranscriptAdmissionStop: Error {
    case unreadableDrawer
    case strictRerankNotApplied
}
