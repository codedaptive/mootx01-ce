import Foundation
import Synchronization
import Testing
import ServingLib
import ServingLibTestSupport

private struct DaemonDown: Error {}

private final class FailingProbes: Sendable {
    private let remaining: Mutex<Int>

    init(_ count: Int) {
        remaining = Mutex(count)
    }

    func next() throws -> ServingHTTPReply {
        let fail = remaining.withLock { left in
            defer { left -= 1 }
            return left > 0
        }
        if fail { throw DaemonDown() }
        return ServingHTTPReply(status: 200, body: Data())
    }
}

@Suite struct ProxyWaitForDaemonTests {
    static let note = "probe proxy: daemon not up yet at http://127.0.0.1:4242 — waiting (large estates take ~30 s to start)"
    static let giveUp = "probe proxy: daemon not responding at http://127.0.0.1:4242 after 2 min — is probe running? (start with: probe serve --http 4242)"

    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let failures: Int
        let posts: Int
        let sleeps: Int
        let log: [String]
        let result: Bool
        var testDescription: String { name }
    }

    @Test(arguments: [
        Row(name: "up on attempt 1", failures: 0, posts: 1, sleeps: 0, log: [], result: true),
        Row(name: "up on attempt 11", failures: 10, posts: 11, sleeps: 10, log: [note], result: true),
        Row(name: "never up", failures: 240, posts: 240, sleeps: 239, log: [note, giveUp], result: false),
    ])
    func proxyWaitForDaemon(row: Row) async throws {
        let probes = FailingProbes(row.failures)
        let transport = StandInFrameTransport { _, _ in try probes.next() }
        let sleeper = StandInSleeper()
        let log = StandInStderrLineSink()
        let up = await ServingLib.proxyWaitForDaemon(
            endpoint: try #require(URL(string: "http://127.0.0.1:4242")),
            transport: transport, sleeper: sleeper, log: log, profile: .probe
        )
        #expect(up == row.result)
        #expect(await transport.postedFrames() == Array(repeating: Data("{}".utf8), count: row.posts))
        #expect(await sleeper.snapshot() == Array(repeating: Duration.milliseconds(500), count: row.sleeps))
        #expect(log.snapshot() == row.log)
    }
}
