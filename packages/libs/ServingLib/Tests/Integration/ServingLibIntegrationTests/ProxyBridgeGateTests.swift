import Foundation
import Testing
import ServingLib
import ServingLibTestSupport

@Suite struct ProxyBridgeGateTests {
    @Test func runLimitsInFlightFramesAndWaitsForReplies() async throws {
        let frames = (1...17).map { Data("{\"jsonrpc\":\"2.0\",\"id\":\($0),\"method\":\"ping\"}".utf8) }
        let input = StandInStdinFrameSource(chunks: [frames.reduce(into: Data()) {
            $0.append($1)
            $0.append(0x0A)
        }])
        let output = StandInStdoutFrameSink()
        let transport = StandInFrameTransport(hold: true) { frame, _ in
            ServingHTTPReply(status: 200, body: frame)
        }
        let bridge = ProxyBridge(
            endpoint: try #require(URL(string: "http://127.0.0.1:4242")),
            transport: transport, input: input, output: output,
            log: StandInStderrLineSink(), profile: .mootx01
        )
        let run = Task { await bridge.run() }

        await transport.waitForArrivals(16)
        await transport.releaseOne()
        await transport.waitForArrivals(17)
        let counts = await transport.completionCountsAtArrival()
        #expect(counts.count == 17)
        #expect(counts[16] >= 1)
        await transport.releaseAll()
        await run.value

        let replies = await output.snapshot()
        let expected = frames.map { $0 + Data([0x0A]) }
        #expect(replies.count == 17)
        #expect(Set(replies) == Set(expected))
    }
}
