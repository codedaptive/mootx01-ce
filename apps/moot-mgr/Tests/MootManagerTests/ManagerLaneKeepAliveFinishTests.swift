import Foundation
import Testing
@testable import MootManager

private actor FinishProbe {
    var events: [String] = []
    func check() -> ManagerLaneCheck {
        events.append("check")
        return ManagerLaneCheck(.failed(.throttled(retryAfterSeconds: 1)), failedStep: .finish)
    }
    func sleep(_ seconds: Int) throws {
        events.append("sleep:\(seconds)")
        throw CancellationError()
    }
}

@Suite struct ManagerLaneKeepAliveFinishTests {
    @Test func unverifiedFinishStopsWithoutAnotherProof() async {
        let probe = FinishProbe()
        let loop = ManagerLaneKeepAlive(check: { await probe.check() }, sleep: { try await probe.sleep($0) }, clock: { Date(timeIntervalSince1970: 0) })
        await loop.run(firstWait: nil)
        #expect(await probe.events == ["check"])
        #expect(await loop.latest().outcome == .failed(.throttled(retryAfterSeconds: 1)))
        #expect(await loop.latest().automatic == false)
    }
}
