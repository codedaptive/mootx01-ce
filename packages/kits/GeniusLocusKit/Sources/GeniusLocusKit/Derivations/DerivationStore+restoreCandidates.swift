import Foundation
import PersistenceKit

extension DerivationStore {
    /// The candidates for restoring `workKeyDigest`'s acceptance, at most
    /// `limit`: first the results this device's acceptance ranked (accepted or
    /// retained here), best stored rank first, then the lower result ID; then,
    /// while the limit allows, the publications it never ranked (rows with a NULL
    /// `quality_rank`), lower result ID
    /// first. Only publications count toward the limit: the duty's attempt
    /// records (no artifact, coverage not complete) can never be accepted, so
    /// they are skipped however many there are. The ranked read runs its
    /// filter, order and limit in the storage query. The unranked read pages
    /// in result-ID order; the query drops the outcomes no acceptance takes
    /// (rejected, failed, unsupported), and only a partial row's envelope is
    /// decoded to tell an attempt record from a partial publication. Every
    /// candidate still goes through the full receiver acceptance.
    public func restoreCandidates(workKeyDigest: String, limit: Int) async throws -> [String] {
        let limit = max(0, limit)
        guard limit > 0 else { return [] }
        let work = Self.equals("derivation_results", "work_key_digest", workKeyDigest)
        let rank = Column(table: "derivation_results", name: "quality_rank")
        let id = Column(table: "derivation_results", name: "id")
        var candidates = try await storage.rowStore.query(table: "derivation_results", where: .and([work, .isNotNull(rank)]),
            orderBy: [OrderClause(column: rank, direction: .descending), OrderClause(column: id, direction: .ascending)],
            limit: limit, offset: nil, columns: ["id"]).compactMap { Self.text($0, "id") }
        let acceptable: [TypedValue] = [DerivationOutcome.completeWithResults, .completeEmpty, .filteredNegative, .partial]
            .map { .text($0.rawValue) }
        var after: String?
        while candidates.count < limit {
            var predicate: [StoragePredicate] = [work, .isNull(rank),
                .in(Column(table: "derivation_results", name: "outcome"), acceptable)]
            if let after { predicate.append(.gt(id, .text(after))) }
            let page = try await storage.rowStore.query(table: "derivation_results", where: .and(predicate),
                orderBy: [OrderClause(column: id, direction: .ascending)], limit: Self.candidatePageSize, offset: nil,
                columns: ["id", "outcome", "envelope"])
            for row in page where candidates.count < limit {
                guard let resultID = Self.text(row, "id") else { continue }
                if Self.text(row, "outcome") == DerivationOutcome.partial.rawValue {
                    guard case let .blob(bytes)? = row["envelope"],
                          let envelope = try? ReceivedJSON.decode(DerivationResult.self, from: bytes),
                          !envelope.artifactRefs.isEmpty || envelope.coverage.complete else { continue }
                }
                candidates.append(resultID)
            }
            guard page.count == Self.candidatePageSize, let last = page.last.flatMap({ Self.text($0, "id") }) else { break }
            after = last
        }
        return candidates
    }

    /// Unranked rows read per page while collecting restore candidates.
    private static let candidatePageSize = 256
}
