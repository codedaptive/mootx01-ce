import Foundation
import LocusKit
import Testing
@testable import AriaMCP

@Suite("Read under grant read gate and ranked recall")
struct ReadUnderGrantReadGateTests {
    private let estateID = UUID(uuidString: "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA")!
    private let grantID = UUID(uuidString: "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB")!
    private static let first = "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC"
    private static let second = "DDDDDDDD-DDDD-4DDD-8DDD-DDDDDDDDDDDD"
    private static let third = "EEEEEEEE-EEEE-4EEE-8EEE-EEEEEEEEEEEE"
    private enum AuditFailure: Error { case refused }
    private enum RerunFailure: Error { case exhausted }

    private func drawer(_ id: String, _ sensitivity: AdjectiveSensitivity) -> Drawer {
        Drawer(id: id, content: "", parentNodeId: "", addedBy: "test", filedAt: Date(timeIntervalSince1970: 0),
               embeddingModelID: "", adjectiveBitmap: Int64(sensitivity.rawValue) << 6)
    }

    @Test func readGateAdmitDrawersAuditsEachIDOnceAndKeepsDroppingAFailedID() async {
        var live = ReadUnderGrantReadGate(estateID: estateID, grantID: grantID, live: true)
        var inert = ReadUnderGrantReadGate(estateID: estateID, grantID: grantID, live: false)
        let firstLowercase = Self.first.lowercased()
        // (gate is live, drawers given, ids served, ids audited by this call); one live gate across the rows
        let rows: [(Bool, [Drawer], [String], [String])] = [
            (true, [drawer("normal", .normal), drawer(Self.first, .restricted), drawer(Self.second, .secret)],
             ["normal", Self.second], [Self.first, Self.second]),
            (true, [drawer(Self.second, .secret), drawer(Self.first, .restricted), drawer(Self.third, .restricted)],
             [Self.second, Self.third], [Self.third]),
            (true, [drawer(firstLowercase, .restricted)], [], []),
            (false, [drawer(Self.first, .restricted)], [Self.first], []),
        ]
        for (index, (isLive, drawers, served, audited)) in rows.enumerated() {
            var written: [String] = []
            let write: (ReadUnderGrantCandidate) async throws -> Void = { candidate in
                written.append(candidate.id)
                if candidate.id == Self.first { throw AuditFailure.refused }
            }
            let out: [Drawer]
            if isLive { out = await live.admit(drawers, write: write) } else { out = await inert.admit(drawers, write: write) }
            #expect(out.map(\.id) == served, "row \(index)")
            #expect(written == audited, "row \(index)")
        }
        #expect([live.failed(Self.first), live.failed(firstLowercase), live.failed(Self.second)] == [true, true, false])
    }

    @Test func readGateAdmitUpToCountsServedDrawersAndAuditsNonePastTheLimit() async {
        // (limit, ids served, ids audited)
        let rows: [(Int, [String], [String])] = [
            (2, [Self.second, Self.third], [Self.first, Self.second, Self.third]),
            (0, [], []),
        ]
        for (limit, served, audited) in rows {
            var gate = ReadUnderGrantReadGate(estateID: estateID, grantID: grantID, live: true)
            var written: [String] = []
            let drawers = [drawer(Self.first, .restricted), drawer(Self.second, .secret),
                           drawer(Self.third, .restricted), drawer("late", .restricted)]
            let out = await gate.admit(drawers, upTo: limit) { candidate in
                written.append(candidate.id)
                if candidate.id == Self.first { throw AuditFailure.refused }
            }
            #expect(out.map(\.id) == served, "limit \(limit)")
            #expect(written == audited, "limit \(limit)")
        }
    }

    private typealias Match = (id: String, sensitivity: AdjectiveSensitivity?)

    @Test func admitRankedMatchesRerunsWithoutFailedIDsAndStopsAtTheCap() async {
        // (initial, failing ids, reruns, ids served, exclusions passed to each rerun)
        let cases: [([Match], Set<String>, [[Match]], [String], [Set<String>])] = [
            // The rerun without the failed match fills its place; a match with no drawer is served unaudited.
            ([("nodrawer", nil), (Self.first, .restricted), ("normal", .normal)], [Self.first],
             [[("nodrawer", nil), ("normal", .normal), (Self.second, .secret)]],
             ["nodrawer", "normal", Self.second], [[Self.first]]),
            // Every audit fails: three reruns, then the last result without its failed match.
            ([("fail0", .restricted)], ["fail0", "fail1", "fail2", "fail3"],
             [[("normal", .normal), ("fail1", .restricted)], [("normal", .normal), ("fail2", .restricted)],
              [("normal", .normal), ("fail3", .restricted)]],
             ["normal"], [["fail0"], ["fail0", "fail1"], ["fail0", "fail1", "fail2"]]),
        ]
        for (index, (initial, failing, reruns, served, excluded)) in cases.enumerated() {
            var remaining = reruns[...]
            var exclusions: [Set<String>] = []
            let out = await ReadUnderGrantRankedRecall.admit(
                initial, estateID: estateID, grantID: grantID,
                candidate: { match in match.sensitivity.map { ReadUnderGrantCandidate(id: match.id, sensitivity: $0) } },
                audit: { candidate in if failing.contains(candidate.id) { throw AuditFailure.refused } },
                rerun: { failed in
                    exclusions.append(failed)
                    guard let next = remaining.popFirst() else { throw RerunFailure.exhausted }
                    return next
                })
            #expect(out.map(\.id) == served, "case \(index)")
            #expect(exclusions == excluded, "case \(index)")
        }
    }
}
