import Foundation
import Synchronization
import Testing
import ServingLib
import ServingLibTestSupport

private final class RecordingSink: ServingEventStreamSink {
    private let headAccepted: Bool
    private let rawAccepted: Int
    private let writes = Mutex<[String]>([])

    init(headAccepted: Bool = true, rawAccepted: Int = .max) {
        self.headAccepted = headAccepted
        self.rawAccepted = rawAccepted
    }

    func writeHead() -> Bool {
        writes.withLock { $0.append("head") }
        return headAccepted
    }

    func writeRaw(_ bytes: Data) -> Bool {
        writes.withLock { writes in
            writes.append(String(decoding: bytes, as: UTF8.self))
            return writes.count - 1 <= rawAccepted
        }
    }

    var recorded: [String] { writes.withLock { $0 } }
}

private struct Stopped: Error {}

private actor StoppingSleeper: ServingSleeper {
    private let sleepsBeforeThrow: Int
    private(set) var count = 0

    init(sleepsBeforeThrow: Int) { self.sleepsBeforeThrow = sleepsBeforeThrow }

    func sleep(for duration: Duration) async throws {
        count += 1
        if count > sleepsBeforeThrow { throw Stopped() }
    }
}

@Suite("SSE heartbeat")
struct SSEHeartbeatTests {

    @Test func driveSSEHeartbeatStopsWhenTheHeadFails() async {
        let sink = RecordingSink(headAccepted: false)
        let sleeper = StandInSleeper()
        await driveSSEHeartbeat(sink: sink, sleeper: sleeper)
        #expect(sink.recorded == ["head"])
        #expect(await sleeper.snapshot() == [])
    }

    @Test func driveSSEHeartbeatWritesOneHeartbeatPerTickUntilAWriteFails() async {
        let sink = RecordingSink(rawAccepted: 2)
        let sleeper = StandInSleeper()
        await driveSSEHeartbeat(sink: sink, sleeper: sleeper)
        #expect(sink.recorded == ["head", ": heartbeat\n\n", ": heartbeat\n\n", ": heartbeat\n\n"])
        #expect(await sleeper.snapshot() == [.seconds(15), .seconds(15), .seconds(15)])
    }

    @Test func driveSSEHeartbeatSleepsForTheGivenInterval() async {
        let sink = RecordingSink(rawAccepted: 0)
        let sleeper = StandInSleeper()
        await driveSSEHeartbeat(sink: sink, sleeper: sleeper, interval: .milliseconds(50))
        #expect(await sleeper.snapshot() == [.milliseconds(50)])
    }

    @Test func driveSSEHeartbeatStopsWhenTheSleeperThrows() async {
        let sink = RecordingSink()
        let sleeper = StoppingSleeper(sleepsBeforeThrow: 2)
        await driveSSEHeartbeat(sink: sink, sleeper: sleeper)
        #expect(sink.recorded == ["head", ": heartbeat\n\n", ": heartbeat\n\n"])
        #expect(await sleeper.count == 3)
    }
}
