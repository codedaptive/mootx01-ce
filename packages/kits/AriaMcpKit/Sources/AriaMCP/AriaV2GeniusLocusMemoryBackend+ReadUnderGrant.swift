import Foundation
import GeniusLocusKit
import LocusKit

/// Read-under-grant admission for the estate backend's search and get: under
/// a live sensitivity grant a restricted/secret drawer is served only after
/// its audit row is written.
extension AriaV2GeniusLocusMemoryBackend {
    /// The hits a search serves, with the recall result they came from. The
    /// near: anchor is excluded so gate signals (m1 top-margin, m3 span cosine
    /// spread) are computed on the ranked set the caller receives, and
    /// provenance-restricted rows are excluded before the packager and the
    /// count, so `totalCount` never reveals that a hidden row matched.
    ///
    /// Under a live grant a restricted/secret drawer is served only after its
    /// read-under-grant audit row is written: a drawer whose write throws is
    /// left out of the hits, the count and the synthesis, and `rerun`
    /// refills the reply without the failed ids. A rerun that throws ends the
    /// reruns, logs one rerun-failed line, and the last audited result is
    /// served gated; the rerun's error is not passed on. Normal and elevated drawers
    /// are admitted regardless of any grant and are never audited. Hits with
    /// no drawer are kept. `passedRestrictedIDs` is `nil` when no grant is live.
    func servedHits(
        firstPass: GLKRecallResult,
        anchorKey: String?,
        context: AriaV2MemoryOperationContext,
        rerun: (Set<String>) async throws -> GLKRecallResult
    ) async -> (result: GLKRecallResult, hits: [RecallHit], passedRestrictedIDs: Set<String>?) {
        // RecallHit.id is RowID (String) in whichever spelling the estate stored,
        // so the anchor is compared by LocusID.key, which one UUID has in every
        // spelling.
        func servable(_ result: GLKRecallResult) -> [RecallHit] {
            result.hits.filter { hit in
                if let anchorKey, LocusID.key(hit.id) == anchorKey { return false }
                guard let drawer = hit.drawer else { return true }
                return [.normal, .elevated].contains(Sensitivity.failClosed(provenance: drawer.provenance))
            }
        }
        func candidates(_ hits: [RecallHit]) -> [ReadUnderGrantCandidate] {
            hits.compactMap { $0.drawer.map { ReadUnderGrantCandidate(id: $0.id, sensitivity: $0.adjectiveSensitivity) } }
        }
        var result = firstPass
        var hits = servable(firstPass)
        guard context.grantCeiling != nil else { return (result, hits, nil) }
        let admission = await ReadUnderGrantAudit.admitWithRerun(
            initial: candidates(hits), estateID: handle.estateUUID, grantID: context.grantID,
            audit: ReadUnderGrantWriter(kit: kit, handle: handle, now: context.now()).write,
            rerun: { excluded in
                result = try await rerun(excluded)
                hits = servable(result)
                return candidates(hits)
            })
        admission.lines.forEach { Logging.stderr.log($0) }
        let admittedIDs = Set(admission.admitted.map(\.id))
        hits = hits.filter { hit in hit.drawer.map { admittedIDs.contains($0.id) } ?? true }
        return (result, hits, admission.passedRestrictedIDs)
    }

    /// The drawers a get serves, in request order: for each requested id's
    /// first occurrence, the loaded drawers with its `LocusID.key`; a
    /// requested id with no loaded drawer is dropped. Under a live grant each
    /// provenance-visible restricted/secret drawer is audited through `gate`
    /// in that order before it is served; a drawer whose audit fails is left
    /// out as if it were not found. Provenance-hidden drawers are not
    /// audited; the outer get drops them before serving. `gate` is the get's
    /// one read gate, which the far endpoints of its tunnels pass through
    /// after.
    func servedInRequestOrder(
        _ loaded: [Drawer], requested: [UUID], gate: inout ReadUnderGrantReadGate, writer: ReadUnderGrantWriter
    ) async -> [Drawer] {
        var seen = Set<String>()
        let ordered = requested.map { LocusID.key($0.uuidString) }.filter { seen.insert($0).inserted }
            .flatMap { key in loaded.filter { LocusID.key($0.id) == key } }
        _ = await gate.admit(ordered.filter { [.normal, .elevated].contains(Sensitivity.failClosed(provenance: $0.provenance)) }, write: writer.write)
        return ordered.filter { !gate.failed($0.id) }
    }
}
