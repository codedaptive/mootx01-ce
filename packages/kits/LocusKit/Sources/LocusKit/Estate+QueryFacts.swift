import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

public extension Estate {
    /// Enumerates only stored, accepted, source-grounded canonical facts.
    /// Coverage is resolved separately because a missing row does not mean
    /// extraction completed empty.
    func queryFacts(_ query: FactQuery,
                    coverageResolver: FactCoverageResolver? = nil) async throws -> FactQueryPage {
        guard query.limit > 0, query.limit <= 1000, !query.predicateIDs.isEmpty,
              query.catalogID == "fact-shapes-development-v1",
              query.shapeID == nil || !query.shapeID!.isEmpty,
              query.predicateIDs.allSatisfy({ !$0.isEmpty }) else {
            throw FactQueryError.invalidQuery("query must name catalog predicates and a bounded positive limit")
        }
        if let mask = query.templateMask, mask <= 0 {
            throw FactQueryError.invalidQuery("template mask must be positive")
        }
        let allFacts = try await allKGFactsIncludingRetired()
        let referenced = try await store.getDrawers(ids: Array(Set(allFacts.map(\.sourceDrawerID)).filter { !$0.isEmpty }))
        let currentDrawers = try await allDrawers()
        var drawersByID = Dictionary(uniqueKeysWithValues: currentDrawers.map { ($0.id, $0) })
        for drawer in referenced { drawersByID[drawer.id] = drawer }
        let drawers = Array(drawersByID.values)
        let sources = Dictionary(uniqueKeysWithValues: drawers.map { ($0.id, $0) })
        let factIDs = allFacts.map(\.id)
        let canonical = try await FactCanonicalValueStore.values(factIDs: factIDs, rowStore: store.storage.rowStore)
        let allowed = query.scope.allowedIDs
        var candidates: [(KGFact, KGFactCanonicalValue, Drawer)] = []
        for fact in allFacts {
            guard !fact.sourceDrawerID.isEmpty, allowed == nil || allowed!.contains(fact.sourceDrawerID),
                  let source = sources[fact.sourceDrawerID], source.isFactExtractionSource,
                  query.sourceStates.contains(source.state == .superseded ? .superseded : .current),
                  fact.sourceDigest == Self.factDigest(source.content),
                  DeclaredStateRaws.isCurrentlyBelieved(fact.adjectiveBitmap & 63),
                  let value = canonical[fact.id], value.catalogID == query.catalogID,
                  // 1: plain value; 2: value with an attribution proof; 3: a
                  // template payload (ADR-037), which carries no proof, so a
                  // value holding both is refused at any version.
                  value.templatePayload == nil || value.sourceAttributionProof == nil,
                  value.payloadVersion == (value.templatePayload != nil ? 3 : (value.sourceAttributionProof == nil ? 1 : 2)),
                  value.sourceAttributionProof?.validatesFact(source.content, subject: fact.subject, object: fact.object,
                      evidence: fact.evidenceQuote, attribution: value.attribution) != false,
                  query.shapeID == nil || value.shapeID == query.shapeID,
                  query.predicateIDs.contains(value.predicateID), fact.subject == (query.subject ?? fact.subject),
                  query.assertionKinds.contains(fact.assertionKind), query.polarities.contains(value.polarity),
                  query.modalities.contains(value.modality) else { continue }
            if let proof = value.sourceAttributionProof {
                guard value.payloadVersion == 2, proof.evidenceSpan == KGSourceAttributionSpan(start: fact.evidenceStart,
                    end: fact.evidenceEnd, startUTF8Byte: fact.evidenceStartUTF8Byte, endUTF8Byte: fact.evidenceEndUTF8Byte) else { continue }
            }
            guard !query.exportableFactsOnly || fact.exportability == .public_,
                  query.maxFactSensitivity == nil || Int64(fact.adjectiveSensitivity.rawValue) <= query.maxFactSensitivity!,
                  query.object == nil || fact.object == query.object,
                  query.predicate == nil || fact.predicate == query.predicate,
                  query.templateMask.map({ fact.templateBitmap & $0 != 0 }) ?? true,
                  query.reviewState?.contains(fact) ?? true,
                  query.eventAfter.map({ fact.filedAt >= $0 }) ?? true,
                  query.eventBefore.map({ fact.filedAt <= $0 }) ?? true else { continue }
            if let text = query.textQuery?.lowercased(),
               !fact.subject.lowercased().contains(text),
               !fact.predicate.lowercased().contains(text),
               !fact.object.lowercased().contains(text) { continue }
            candidates.append((fact, value, source))
        }
        candidates.sort { ($0.0.sourceDrawerID, $0.0.id) < ($1.0.sourceDrawerID, $1.0.id) }
        // A review-state query's membership moves when a fact is accepted, so its revision also binds
        // each fact's operational bitmap. Other queries omit the operational bitmap from the revision.
        let revisionInput = (allFacts.map { "f:\($0.id):\($0.sourceDigest):\($0.adjectiveBitmap):\($0.filedAt.timeIntervalSince1970)"
                + (query.reviewState == nil ? "" : ":\($0.operationalBitmap)") } +
            drawers.map { "d:\($0.id):\($0.lineageID.uuidString):\($0.content.utf8.count):\(Self.factDigest($0.content)):\($0.adjectiveBitmap):\($0.tombstonedAt?.timeIntervalSince1970 ?? -1)" })
            .sorted().joined(separator: "\n")
        let revision = Self.factDigest(revisionInput)
        let filter = FactQueryCursorFilter(catalogID: query.catalogID, shapeID: query.shapeID,
            predicateIDs: query.predicateIDs.sorted(), subject: query.subject,
            textQuery: query.textQuery, maxFactSensitivity: query.maxFactSensitivity, exportableFactsOnly: query.exportableFactsOnly,
            object: query.object, predicate: query.predicate, templateMask: query.templateMask,
            reviewState: query.reviewState?.rawValue,
            // Window bounds as epoch milliseconds, the cursor filter's form.
            // `FactQuery` is public; EpochMillis.from clamps a bound far
            // outside Int64 milliseconds (or a non-finite one) instead of trapping.
            eventAfterMillis: query.eventAfter.map(EpochMillis.from),
            eventBeforeMillis: query.eventBefore.map(EpochMillis.from),
            sourceIDs: allowed.map { $0.sorted() }, sourceStates: query.sourceStates.map(\.rawValue).sorted(),
            assertionKinds: query.assertionKinds.map { String($0.rawValue) }.sorted(),
            polarities: query.polarities.map(\.rawValue).sorted(), modalities: query.modalities.map(\.rawValue).sorted(),
            limit: query.limit)
        let filterEncoder = JSONEncoder(); filterEncoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        let filterDigest = Self.factDigest(try filterEncoder.encode(filter))
        var start = 0
        if let cursor = query.cursor {
            guard let data = Data(base64URL: cursor),
                  let decoded = try? JSONDecoder().decode(FactPageCursor.self, from: data),
                  decoded.filterDigest == filterDigest else { throw FactQueryError.invalidCursor }
            guard decoded.snapshotRevision == revision else { throw FactQueryError.cursorExpired }
            guard let next = candidates.firstIndex(where: { ($0.0.sourceDrawerID, $0.0.id) > (decoded.lastSourceID, decoded.lastFactID) }) else {
                throw FactQueryError.invalidCursor
            }
            start = next
        }
        let pageItems = Array(candidates.dropFirst(start).prefix(query.limit))
        let nextCursor: String?
        if start + pageItems.count < candidates.count, let last = pageItems.last {
            let cursor = FactPageCursor(filterDigest: filterDigest, snapshotRevision: revision,
                                        lastSourceID: last.0.sourceDrawerID, lastFactID: last.0.id)
            let bytes = try JSONEncoder().encode(cursor)
            nextCursor = bytes.base64URLEncodedString()
        } else { nextCursor = nil }
        let records = pageItems.map { fact, value, source in
            let later = drawers.filter { $0.lineageID == source.lineageID && $0.filedAt > source.filedAt &&
                $0.isFactExtractionSource && (allowed == nil || allowed!.contains($0.id)) }.map(\.id).sorted()
            let sourceState: FactSourceState = source.state == .superseded ? .superseded : .current
            let scalarValues = Array(source.content.unicodeScalars)
            let evidenceAvailable: Bool
            if fact.evidenceStart >= 0, fact.evidenceEnd > fact.evidenceStart,
               fact.evidenceEnd <= scalarValues.count,
               fact.evidenceStartUTF8Byte >= 0, fact.evidenceEndUTF8Byte > fact.evidenceStartUTF8Byte {
                let left = String(String.UnicodeScalarView(scalarValues[..<fact.evidenceStart]))
                let excerpt = String(String.UnicodeScalarView(scalarValues[fact.evidenceStart..<fact.evidenceEnd]))
                let through = String(String.UnicodeScalarView(scalarValues[..<fact.evidenceEnd]))
                // The quote can be a peer's text, so it compares as UTF-8 bytes,
                // never under canonical equivalence.
                evidenceAvailable = excerpt.utf8.elementsEqual(fact.evidenceQuote.utf8) && left.utf8.count == fact.evidenceStartUTF8Byte &&
                    through.utf8.count == fact.evidenceEndUTF8Byte && fact.sourceDigest == Self.factDigest(source.content)
            } else { evidenceAvailable = false }
            return FactQueryRecord(fact: fact, canonicalValue: value,
                source: FactSourceContext(sourceID: source.id, sourceRevision: fact.sourceDigest,
                    currentState: sourceState, visibleSuccessorIDs: later, sourceTimestamp: source.filedAt,
                    evidenceAvailable: evidenceAvailable))
        }
        let coverage = try await coverageResolver?(query) ?? .unavailable
        return FactQueryPage(facts: records, nextCursor: nextCursor,
                             enumerationComplete: nextCursor == nil, coverage: coverage, snapshotRevision: revision)
    }
}
