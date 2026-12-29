import Foundation
import GeniusLocusKit
import LocusKit

/// Read-under-grant admission for the knowledge journal's tunnel and fact
/// rows: under a live grant a restricted/secret drawer a row names is served
/// only after its audit row is written. A drawer whose write fails hides a
/// tunnel exactly as an above-ceiling drawer does, and is dropped from a
/// fact page's scope so the page refills.
extension AriaV2GeniusLocusKnowledgeJournalBackend {
    /// Whether every endpoint `tunnel` names may be served: each resolves, by
    /// `LocusID.key`, to a drawer in `visible` (the endpoint drawers within
    /// the ceiling), and each passes `gate`, in source-then-target order. An
    /// endpoint that does not resolve hides the tunnel with nothing audited,
    /// and a failed source audit leaves the target unaudited. A tunnel with
    /// no endpoint drawer passes.
    func endpointsServed(
        _ tunnel: Tunnel, visible: [String: Drawer], gate: inout ReadUnderGrantReadGate, writer: ReadUnderGrantWriter
    ) async -> Bool {
        let named = [tunnel.sourceDrawerId, tunnel.targetDrawerId].compactMap { $0 }
        let resolved = named.compactMap { visible[LocusID.key($0)] }
        guard resolved.count == named.count else { return false }
        for drawer in resolved {
            if await gate.admit([drawer], write: writer.write).isEmpty { return false }
        }
        return true
    }

    /// The page `query` returns for `sources` (the drawers the query is
    /// scoped to), as served under the context's live grant: a fact whose
    /// source drawer is restricted or secret is served only after the
    /// drawer's read-under-grant row is written. A drawer whose row cannot be
    /// written is dropped from the scope and `query` reruns without it, so the
    /// page refills (`ReadUnderGrantRankedRecall`); the result is the last
    /// page `query` returned, with its own cursor, completeness, coverage and
    /// revision, less any fact whose source did not pass. A fact whose source
    /// is not among `sources` (a sourceless fact) is served unaudited. With no
    /// live grant the first page is returned unchanged.
    func admittedCanonicalPage(
        sources: [Drawer], context: AriaV2MemoryOperationContext,
        query: ([String]) async throws -> FactQueryPage
    ) async throws -> FactQueryPage {
        let sourceIDs = sources.map(\.id)
        var page = try await query(sourceIDs)
        guard context.grantCeiling != nil else { return page }
        let byKey = Dictionary(sources.map { (LocusID.key($0.id), $0) }, uniquingKeysWith: { first, _ in first })
        let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: context.now())
        let facts = await ReadUnderGrantRankedRecall.admit(
            page.facts, estateID: handle.estateUUID, grantID: context.grantID,
            candidate: { record in
                byKey[LocusID.key(record.fact.sourceDrawerID)]
                    .map { ReadUnderGrantCandidate(id: $0.id, sensitivity: $0.adjectiveSensitivity) }
            },
            audit: writer.write,
            rerun: { excluded in
                let excludedKeys = Set(excluded.map(LocusID.key))
                page = try await query(sourceIDs.filter { !excludedKeys.contains(LocusID.key($0)) })
                return page.facts
            })
        return FactQueryPage(facts: facts, nextCursor: page.nextCursor, enumerationComplete: page.enumerationComplete,
                             coverage: page.coverage, snapshotRevision: page.snapshotRevision)
    }
}
