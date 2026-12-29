import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Explicit actor-attributed reclassification. The Locus write's serial
    /// transaction rechecks source revision and accepted result before audit.
    func applyLatticeScores(_ handle: EstateHandle, requests: [LatticeApplyRequest],
                            catalog: LatticeLabelCatalog, policy: LatticeScorePolicy,
                            actorID: String, now: Date) async throws -> [LatticeApplyResult] {
        // A recall's cached fetch never outlives this write: bumped at entry and exit.
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        guard !actorID.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
            throw LatticeScoreError.invalidPolicy
        }
        let estate = try estate(for: handle)
        let estateID = handle.estateUUID.uuidString.lowercased()
        var output: [LatticeApplyResult] = []
        for request in requests {
            guard let suggestion = try await reviewLatticeScores(handle, sourceIDs: [request.sourceID],
                catalog: catalog, policy: policy).first,
                  suggestion.resultID == request.resultID,
                  suggestion.sourceRevisionDigest == request.expectedSourceRevisionDigest,
                  let source = try await estate.getDrawers(ids: [request.sourceID]).first else {
                output.append(.init(request: request, disposition: .stale)); continue
            }
            let expected = suggestion.sourceRevisionDigest
            let selected = suggestion.resultID
            let workDigest = suggestion.workKeyDigest
            do {
                try await estate.reanchorAnchor(rowID: request.sourceID,
                    toLattice: LatticeAnchor(udcCode: suggestion.suggestedCode,
                        udcFacets: source.udcFacets, wikidataQID: source.wikidataQID,
                        wikidataQidsSecondary: source.wikidataQidsSecondary),
                    changedBy: actorID, reason: "accepted FDC suggestion \(selected) applied",
                    now: now, validation: { row, rows in
                        guard let current = LatticeSuggestionAdapter.sourceSnapshot(
                            estateID: estateID, sourceID: request.sourceID, row: row),
                              current.eligible, (try current.revision.digest()) == expected else { return false }
                        let pointer = try await rows.query(table: "derivation_acceptance",
                            where: .eq(Column(table: "derivation_acceptance", name: "work_key_digest"), .text(workDigest)),
                            orderBy: [], limit: 1, offset: nil).first
                        guard case let .text(resultID)? = pointer?["result_id"] else { return false }
                        return resultID == selected
                    })
                output.append(.init(request: request, disposition: .applied))
            } catch {
                output.append(.init(request: request, disposition: .stale))
            }
        }
        return output
    }
}
