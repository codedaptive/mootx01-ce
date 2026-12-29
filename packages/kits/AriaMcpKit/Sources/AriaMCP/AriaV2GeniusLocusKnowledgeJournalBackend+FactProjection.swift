import Foundation
import GeniusLocusKit
import LocusKit

/// Fact visibility under the caller's ceiling and grant, and the projection of
/// visible facts to `AriaV2KnowledgeFact`.
extension AriaV2GeniusLocusKnowledgeJournalBackend {
    /// The facts visible to this caller, for retire and review: they serve no
    /// source drawer, so their gate audits nothing.
    func visibleFacts(_ facts: [KGFact], context: AriaV2MemoryOperationContext) async throws -> [KGFact] {
        var gate = ReadUnderGrantReadGate(estateID: handle.estateUUID, grantID: nil, live: false)
        return try await visibleFactSources(facts, context: context, limit: nil, gate: &gate).facts
    }

    private func sourceVisible(_ source: Drawer, context: AriaV2MemoryOperationContext) -> Bool {
        source.tombstonedAt == nil && source.state != .tombstoned &&
            source.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue &&
            (!context.exportableOnly || source.exportability == .public_)
    }

    /// The facts under the fact gate whose source, when they have one, is
    /// visible and passes `gate` (a source whose read-under-grant audit fails
    /// hides its facts as a hidden source does), with each served source by
    /// the fact's reference text. Stops after `limit` facts, so no source
    /// after the limit is audited.
    private func visibleFactSources(
        _ facts: [KGFact], context: AriaV2MemoryOperationContext, limit: Int?, gate: inout ReadUnderGrantReadGate
    ) async throws -> (facts: [KGFact], sources: [String: Drawer]) {
        let ceilingFacts = facts.filter {
            $0.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue &&
                (!context.exportableOnly || $0.exportability == .public_)
        }
        let sourceIDs = Set(ceilingFacts.map(\.sourceDrawerID).filter { !$0.isEmpty })
        let drawers = try await kit.getDrawers(in: handle, ids: LocusID.spellings(sourceIDs), hydrationLevel: .structured)
        let byStoredID = Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0) })
        var visibleSources: [String: Drawer] = [:]
        // Keep the fact's reference text as the map key while resolving its
        // drawer in the shared spelling order, including the text as given.
        for sourceID in sourceIDs {
            if let source = LocusID.spellings(sourceID).lazy.compactMap({ byStoredID[$0] }).first,
               sourceVisible(source, context: context) {
                visibleSources[sourceID] = source
            }
        }
        let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: context.now())
        var kept: [KGFact] = []
        var sources: [String: Drawer] = [:]
        for fact in ceilingFacts where limit.map({ kept.count < $0 }) ?? true {
            guard !fact.sourceDrawerID.isEmpty else {
                kept.append(fact)
                continue
            }
            guard let source = visibleSources[fact.sourceDrawerID],
                  await !gate.admit([source], write: writer.write).isEmpty else { continue }
            sources[fact.sourceDrawerID] = source
            kept.append(fact)
        }
        return (kept, sources)
    }

    /// Projects the first `limit` visible facts. The read's one `gate` serves
    /// the fact sources and the successor drawers alike.
    func factProjections(
        _ facts: [KGFact], context: AriaV2MemoryOperationContext, limit: Int, gate: inout ReadUnderGrantReadGate
    ) async throws -> [AriaV2KnowledgeFact] {
        let visible = try await visibleFactSources(facts, context: context, limit: limit, gate: &gate)
        let selected = visible.facts
        let writer = ReadUnderGrantWriter(kit: kit, handle: handle, now: context.now())
        let canonical = try await kit.canonicalFactValues(factIDs: selected.map(\.id), in: handle)
        // Resolve each source once, and gate successor edges AND endpoints.
        // A hidden successor must not leak through a visible predecessor.
        var successors: [String: [UUID]] = [:]
        for sourceID in Set(selected.map(\.sourceDrawerID)).sorted() {
            guard visible.sources[sourceID]?.state == .superseded else { continue }
            // Target queries compare exact text, so follow every spelling of
            // the reference before gating edges and their source drawers.
            var edges: [Tunnel] = []
            for spelling in LocusID.spellings(sourceID) {
                edges += try await kit.activeTunnels(in: handle, to: spelling).filter {
                    $0.kind == .supersedes && $0.lifecycle == .active &&
                        $0.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue &&
                        (!context.exportableOnly || $0.exportability == .public_)
                }
            }
            let ids = Set(edges.compactMap(\.sourceDrawerId))
            let endpoints = try await kit.getDrawers(in: handle, ids: LocusID.spellings(ids), hydrationLevel: .structured)
            let byStoredID = Dictionary(uniqueKeysWithValues: endpoints.map { ($0.id, $0) })
            // Resolve the referenced copy before gating, as for fact sources:
            // a visible alternate spelling cannot unhide a restricted copy.
            let resolved = ids.compactMap { endpointID in
                LocusID.spellings(endpointID).lazy.compactMap { byStoredID[$0] }.first
            }
            // A successor whose read-under-grant audit fails is hidden as an
            // above-ceiling one is; successors are audited in id order.
            let served = await gate.admit(
                resolved.filter { sourceVisible($0, context: context) }.sorted { $0.id < $1.id }, write: writer.write)
            successors[sourceID] = Set(served.compactMap { UUID(uuidString: $0.id) }).sorted { $0.uuidString < $1.uuidString }
        }
        return try selected.map {
            try factProjection($0, source: visible.sources[$0.sourceDrawerID],
                               successors: successors[$0.sourceDrawerID] ?? [], canonicalValue: canonical[$0.id])
        }
    }

    private func factProjection(_ fact: KGFact, source: Drawer?, successors: [UUID], canonicalValue: KGFactCanonicalValue?) throws -> AriaV2KnowledgeFact {
        guard let factID = UUID(uuidString: fact.id) else {
            throw AriaV2KnowledgeJournalRequest.invalid(path: "fact_id", message: "The estate returned a non-UUID fact identifier.")
        }
        return .init(
            factID: factID, subject: fact.subject, predicate: fact.predicate, object: fact.object,
            sourceMemoryID: UUID(uuidString: fact.sourceDrawerID), eventTime: fact.filedAt,
            state: String(describing: fact.state),
            sourceState: source.map { String(describing: $0.state) },
            sourceFiledAt: source?.filedAt, sourceEventTime: source?.eventTime,
            sourceSupersededBy: source == nil ? nil : successors,
            evidenceQuote: fact.evidenceQuote.isEmpty ? nil : fact.evidenceQuote, canonicalValue: canonicalValue,
            provisional: fact.isProvisional)
    }
}
