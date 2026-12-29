#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@testable import mootx01

@Suite struct ProxyCommandFlagTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let http: String
        let stderr: String
        var testDescription: String { http }
    }

    @Test(arguments: [
        Row(http: "http://example.com:4242",
            stderr: "mootx01 proxy: '--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'http://example.com:4242'\n"),
        Row(http: "https://127.0.0.1:4242",
            stderr: "mootx01 proxy: '--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'https://127.0.0.1:4242'\n"),
        Row(http: "garbage",
            stderr: "mootx01 proxy: '--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'garbage'\n"),
    ])
    func proxyCommandRefusesNonLoopbackHTTP(row: Row) async throws {
        let recording = OutputRecording()
        let command = try ProxyCommand.parse(["--http", row.http])
        let thrown: ExitCode? = await Mootx01Output.$writer.withValue(recording.writer) {
            do {
                try await command.run()
                return nil
            } catch let code as ExitCode {
                return code
            } catch {
                return nil
            }
        }
        #expect(thrown == ExitCode.failure)
        #expect(recording.stderr == [row.stderr])
        #expect(recording.stdout.isEmpty)
    }

    @Test func proxyCommandDefaultsToTheLoopbackDaemon() throws {
        #expect(try ProxyCommand.parse([]).http == "http://127.0.0.1:4242")
    }

    @Test func proxyCommandPinsTheSessionTimeouts() {
        let forward = ProxyCommand.forwardConfiguration()
        #expect(forward.timeoutIntervalForRequest == 3600)
        #expect(forward.timeoutIntervalForResource == 3600)
        #expect(ProxyCommand.probeConfiguration().timeoutIntervalForRequest == 60)
    }
}

#endif
