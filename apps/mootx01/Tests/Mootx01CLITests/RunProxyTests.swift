#if os(macOS)
import ArgumentParser
import Foundation
import ServingLib
import Testing
@testable import mootx01

@Suite struct RunProxyTests {
    struct FlagRow: Sendable, CustomTestStringConvertible {
        let http: String
        let refusal: String?
        var testDescription: String { http }
    }

    @Test(arguments: [
        FlagRow(http: "http://example.com:4242",
                refusal: "mootx01 proxy: '--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'http://example.com:4242'"),
        FlagRow(http: "http://127.0.0.1:4242", refusal: nil),
        FlagRow(http: "http://localhost:4242", refusal: nil),
        FlagRow(http: "http://[::1]:4242", refusal: nil),
    ])
    func runProxyChecksTheHTTPFlag(row: FlagRow) async throws {
        let frame = Data(#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.utf8)
        let reply = Data(#"{"jsonrpc":"2.0","id":1,"result":{}}"#.utf8)
        let probe = RecordingFrameTransport(reply: ServingHTTPReply(status: 200, body: Data()))
        let forward = RecordingFrameTransport(reply: ServingHTTPReply(status: 200, body: reply))
        let output = RecordingFrameSink()
        let log = RecordingLineSink()
        var thrown: ExitCode?
        do {
            try await runProxy(http: row.http, probe: probe, forward: forward,
                               input: ScriptedFrameSource([frame + Data("\n".utf8)]), output: output,
                               log: log, sleeper: ImmediateSleeper())
        } catch let code as ExitCode {
            thrown = code
        }
        if let refusal = row.refusal {
            #expect(thrown == ExitCode.failure)
            #expect(log.lines == [refusal])
            #expect(probe.posts.isEmpty)
            #expect(forward.posts.isEmpty)
            #expect(await output.written.isEmpty)
        } else {
            let endpoint = try #require(URL(string: row.http))
            #expect(thrown == nil)
            #expect(log.lines.isEmpty)
            #expect(probe.posts == [ProxyPost(frame: Data("{}".utf8), endpoint: endpoint)])
            #expect(forward.posts == [ProxyPost(frame: frame, endpoint: endpoint)])
            #expect(await output.written == [reply + Data("\n".utf8)])
        }
    }

    @Test func runProxyReportsADaemonThatNeverAnswers() async throws {
        let probe = RecordingFrameTransport(reply: nil)
        let forward = RecordingFrameTransport(reply: nil)
        let log = RecordingLineSink()
        await #expect(throws: ExitCode.failure) {
            try await runProxy(http: "http://127.0.0.1:4242", probe: probe, forward: forward,
                               input: ScriptedFrameSource([]), output: RecordingFrameSink(),
                               log: log, sleeper: ImmediateSleeper())
        }
        #expect(log.lines == [
            "mootx01 proxy: daemon not up yet at http://127.0.0.1:4242 — waiting (large estates take ~30 s to start)",
            "mootx01 proxy: daemon not responding at http://127.0.0.1:4242 after 2 min — is mootx01 running? (start with: mootx01 serve --http 4242)",
        ])
        #expect(forward.posts.isEmpty)
    }

    @Test func runProxyEndsInCancellationWhenCancelledDuringTheWait() async throws {
        let probe = RecordingFrameTransport(reply: nil)
        let log = RecordingLineSink()
        let run = Task {
            try await runProxy(http: "http://127.0.0.1:4242", probe: probe,
                               forward: RecordingFrameTransport(reply: nil),
                               input: ScriptedFrameSource([]), output: RecordingFrameSink(),
                               log: log, sleeper: CancellingSleeper())
        }
        let result = await run.result
        #expect(throws: CancellationError.self) { try result.get() }
        #expect(probe.posts.count == 1)
        #expect(log.lines.isEmpty)
    }
}

#endif
