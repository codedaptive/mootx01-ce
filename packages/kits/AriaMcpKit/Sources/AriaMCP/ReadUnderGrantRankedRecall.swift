import Foundation

/// `ReadUnderGrantAudit.admitWithRerun` over the matches of a ranked read.
enum ReadUnderGrantRankedRecall {
    /// `candidate` names a match's drawer (its stored id and its own
    /// sensitivity), or `nil` when the match has no drawer, which is served
    /// unaudited. `rerun` runs the read again without every failed id so far.
    /// Returns the matches of the last result `rerun` returned (or `initial`),
    /// in the read's order, without any restricted or secret match that did
    /// not pass; each diagnostic line goes to stderr.
    static func admit<Match>(
        _ initial: [Match],
        estateID: UUID,
        grantID: UUID?,
        candidate: (Match) async -> ReadUnderGrantCandidate?,
        audit: (ReadUnderGrantCandidate) async throws -> Void,
        rerun: (Set<String>) async throws -> [Match]
    ) async -> [Match] {
        func named(_ matches: [Match]) async -> [(match: Match, candidate: ReadUnderGrantCandidate?)] {
            var out: [(match: Match, candidate: ReadUnderGrantCandidate?)] = []
            for match in matches { out.append((match, await candidate(match))) }
            return out
        }
        var current = await named(initial)
        let admission = await ReadUnderGrantAudit.admitWithRerun(
            initial: current.compactMap(\.candidate), estateID: estateID, grantID: grantID,
            audit: audit,
            rerun: { excluded in
                current = await named(try await rerun(excluded))
                return current.compactMap(\.candidate)
            })
        admission.lines.forEach { Logging.stderr.log($0) }
        let admittedIDs = Set(admission.admitted.map(\.id))
        return current.filter { $0.candidate.map { admittedIDs.contains($0.id) } ?? true }.map(\.match)
    }
}
