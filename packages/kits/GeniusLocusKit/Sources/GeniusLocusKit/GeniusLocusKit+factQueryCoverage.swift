import FactExtractionKit
import Foundation
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Source-work coverage from this receiver's accepted projection. This does
    /// not load a model, infer empty work from absent facts, or change scoring.
    func factQueryCoverage(_ query: FactQuery, in handle: EstateHandle) async throws -> FactCoverage {
        let estate = try estate(for: handle)
        guard let storage = storages[handle] else { return .unavailable }
        let catalog = FactExtractionKit.FactShapeCatalog.self
        guard query.catalogID == catalog.catalogID, !query.predicateIDs.isEmpty,
              query.predicateIDs.allSatisfy({ catalog.shape(forPredicate: $0) != nil }),
              query.shapeID == nil || catalog.shape(id: query.shapeID!) != nil else { return .unavailable }
        let shapes = Set(query.shapeID.map { [$0] } ?? query.predicateIDs.compactMap {
            catalog.shape(forPredicate: $0)?.id
        })
        let allowed: [String]?
        switch query.scope {
        case .estate: allowed = nil
        // One id per `LocusID.key`: a source named in both spellings counts once.
        case .sourceIDs(let ids): allowed = Dictionary(ids.map { (LocusID.key($0), $0) }, uniquingKeysWith: min)
            .sorted { $0.key < $1.key }.map(\.value)
        }
        if allowed?.isEmpty == true { return FactCoverageCounts().value }
        let protocolAvailable = try await FactDerivationBindingStore.hasProtocolSchema(storage: storage,
            acceptanceSource: GLKFactDerivationAcceptanceSource(storage: storage))
        let derivations = DerivationStore(storage: storage)
        let estateID = handle.estateUUID.uuidString.lowercased()
        let recipeID = factExtractorRecipeIDs[handle]
        let qualifier = factQualifiers[handle]
        let policy = factQualificationPolicies[handle]
        let languageHint = factQualificationLanguages[handle]
        let language = languageHint?.lowercased()
        var counts = FactCoverageCounts()
        var after: String?
        // Source scopes restrict the indexed roster query before any drawer
        // content is materialized. Scoped paging advances an offset over the
        // scope list, deduplicated and sorted by id key, in chunks of 256 ids
        // (`idIn` binds each in up to three spellings, at most 768 binds), so a
        // missing or tombstoned id cannot end the scan.
        // The unscoped path pages by keyset on `id`.
        var scopedOffset = 0
        while true {
            try Task.checkCancellation()
            var predicates: [StoragePredicate] = [.isNull(Column(table: "drawers", name: "tombstonedAt"))]
            if let allowed {
                guard scopedOffset < allowed.count else { break }
                let end = min(scopedOffset + 256, allowed.count)
                predicates.append(.idIn(Column(table: "drawers", name: "id"), Array(allowed[scopedOffset..<end])))
                scopedOffset = end
            } else if let after { predicates.append(.gt(Column(table: "drawers", name: "id"), .text(after))) }
            let roster = try await storage.rowStore.query(table: "drawers", where: .and(predicates),
                orderBy: [OrderClause(column: Column(table: "drawers", name: "id"), direction: .ascending)],
                limit: 256, offset: nil)
            if roster.isEmpty {
                if allowed != nil { continue }
                break
            }
            let ids = try roster.map { row -> String in
                guard case .text(let id)? = row["id"] else { throw DerivationStoreError.invalid("fact source roster identity") }
                return id
            }
            after = ids.last
            let sources = try await estate.getDrawers(ids: ids)
            for source in sources where source.isFactExtractionSource {
                let state: FactSourceState = source.state == .superseded ? .superseded : .current
                guard query.sourceStates.contains(state) else { continue }
                counts.eligible += 1
                guard protocolAvailable else {
                    if source.areFactsExtracted { counts.legacy += 1 } else { counts.deferred += 1 }
                    continue
                }
                let currentQualification: WorkKey?
                if let qualifier, let policy, policy.mode == .filter, policy.qualifiedForFiltering,
                   let language, policy.languages.map({ $0.lowercased() }).contains(language) {
                    currentQualification = FactQualificationDerivation.workKey(estateID: estateID, source: source,
                        qualifier: qualifier, policy: policy, languageHint: languageHint)
                } else { currentQualification = nil }
                let work = FactDerivationAdapter.typedWorkKey(estateID: estateID, source: source)
                let accepted = try await derivations.accepted(workKey: work)
                if let accepted, work.catalogID == query.catalogID,
                   FactCoverageCounts.covers(accepted, source: source, shapes: shapes),
                   FactCoverageCounts.exclusionsCurrent(accepted, shapes: shapes, currentBase: currentQualification) {
                    if accepted.outcome == .completeWithResults { counts.facts += 1; continue }
                    if accepted.outcome == .completeEmpty { counts.empty += 1; continue }
                }
                if let qualifier, let policy, policy.mode == .filter, policy.qualifiedForFiltering,
                   let language, policy.languages.map({ $0.lowercased() }).contains(language) {
                    let qualification = FactQualificationDerivation.workKey(estateID: estateID, source: source,
                        qualifier: qualifier, policy: policy, languageHint: languageHint)
                    if qualification.catalogID == query.catalogID,
                       let result = try await derivations.accepted(workKey: qualification),
                       result.outcome == .filteredNegative, result.artifactRefs.isEmpty,
                       FactCoverageCounts.covers(result, source: source, shapes: shapes) {
                        counts.negative += 1; continue
                    }
                }
                // An accepted partial publication is the source's coverage:
                // the accepted result is read first, and no discard removes it.
                if let accepted, work.catalogID == query.catalogID, accepted.outcome == .partial {
                    counts.partial += 1; continue
                }
                // Work-key lookup is indexed. The bounded history scan may leave
                // work deferred but never claims it done. Only attempt records
                // count (no artifact, coverage not complete). Every chunk except a
                // filtered-negative one writes an attempt record that no discard
                // removes; a publication's staged result is discarded unless it is
                // accepted or filed.
                let attempts = try await storage.rowStore.query(table: "derivation_results",
                    where: .eq(Column(table: "derivation_results", name: "work_key_digest"), .text(try work.digest())),
                    orderBy: [OrderClause(column: Column(table: "derivation_results", name: "created_at"), direction: .descending),
                              OrderClause(column: Column(table: "derivation_results", name: "id"), direction: .descending)],
                    limit: 64, offset: nil)
                var current: DerivationResult?
                if work.catalogID == query.catalogID {
                    for row in attempts {
                        guard case .blob(let bytes)? = row["envelope"] else { throw DerivationStoreError.invalid("fact attempt envelope") }
                        let result = try ReceivedJSON.decode(DerivationResult.self, from: bytes)
                        guard try result.validatesIdentity(), result.workKey == work else {
                            throw DerivationStoreError.invalid("fact attempt identity")
                        }
                        guard result.artifactRefs.isEmpty, !result.coverage.complete else { continue }
                        if let recipeID, result.providerRecipeID != recipeID { continue }
                        current = result; break
                    }
                }
                if let current {
                    switch current.outcome {
                    case .rejected: counts.rejected += 1
                    case .failed: counts.failed += 1
                    case .unsupported: counts.unsupported += 1
                    // An attempt record is never an accepted completion.
                    case .partial, .completeWithResults, .completeEmpty, .filteredNegative: counts.partial += 1
                    }
                } else if source.areFactsExtracted || (accepted != nil && work.catalogID != query.catalogID) {
                    counts.legacy += 1
                } else { counts.deferred += 1 }
            }
            if allowed == nil && roster.count < 256 { break }
        }
        return counts.value
    }
}
