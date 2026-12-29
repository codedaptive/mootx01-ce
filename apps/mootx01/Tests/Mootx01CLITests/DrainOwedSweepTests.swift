import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

@Suite("Drain owed sweep")
struct DrainOwedSweepTests {
    static let closed = GeniusLocusKitError.estateNotOpen(
        estateUUID: UUID(uuidString: "00000000-0000-0000-0000-00000000002A")!)
    static let closedLine =
        "mootx01 drain: ✗ queueing unindexed drawers failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit — run `mootx01 drain` to retry"

    @Test(arguments: [
        ("nothing owed", .success(0), .success(0), [], false),
        ("owed queued", .success(3), .success(3), [
            .log("mootx01 drain: 3 drawer(s) have no index and no encode job — queueing them"),
            .reindex(handle: 7, retrainTail: false, among: nil, budget: .seconds(3600)),
            .log("mootx01 drain: queued 3 drawer(s) for encode"),
        ], false),
        ("queue throws", .success(2), .failure(SweepFailure.sweepFailed), [
            .log("mootx01 drain: 2 drawer(s) have no index and no encode job — queueing them"),
            .reindex(handle: 7, retrainTail: false, among: nil, budget: .seconds(3600)),
            .log("mootx01 drain warning: queueing unindexed drawers failed: sweepFailed — continuing"),
        ], false),
        ("owed throws", .failure(SweepFailure.sweepFailed), .success(0), [
            .log("mootx01 drain warning: queueing unindexed drawers failed: sweepFailed — continuing"),
        ], false),
        ("owed closed", .failure(closed), .success(0), [.log(closedLine)], true),
        ("queue closed", .success(2), .failure(closed), [
            .log("mootx01 drain: 2 drawer(s) have no index and no encode job — queueing them"),
            .reindex(handle: 7, retrainTail: false, among: nil, budget: .seconds(3600)),
            .log(closedLine),
        ], true),
    ] as [(String, Result<Int, any Error>, Result<Int, any Error>, [SweepEvent], Bool)])
    func sweepQueuesOwedDrawersUnderTheCap(
        name: String, owed: Result<Int, any Error>, queued: Result<Int, any Error>,
        expected: [SweepEvent], expectedClosed: Bool
    ) async {
        let recorder = SweepRecorder()
        let closed = await DrainOwedSweep.run(
            kit: FakeOwedReindexing(owed: owed, queued: queued, recorder: recorder),
            handle: 7, now: Date(timeIntervalSince1970: 0),
            log: { recorder.record(.log($0)) })
        #expect(recorder.events == expected, "\(name)")
        #expect(closed == expectedClosed, "\(name)")
    }
}
