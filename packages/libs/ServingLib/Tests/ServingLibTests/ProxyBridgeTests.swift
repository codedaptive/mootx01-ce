import Foundation
import Testing
import ServingLib
import ServingLibTestSupport

private struct DaemonGone: LocalizedError {
    let message: String
    var errorDescription: String? { message }
}

private func bridge(
    transport: StandInFrameTransport,
    input: StandInStdinFrameSource = StandInStdinFrameSource(chunks: []),
    output: StandInStdoutFrameSink,
    log: StandInStderrLineSink = StandInStderrLineSink(),
    profile: ServingProfile = .mootx01
) throws -> ProxyBridge {
    ProxyBridge(
        endpoint: try #require(URL(string: "http://127.0.0.1:4242")),
        transport: transport, input: input, output: output, log: log, profile: profile
    )
}

@Suite struct ProxyBridgeTests {
    struct ForwardRow: Sendable, CustomTestStringConvertible {
        let name: String
        let frame: String
        let reply: ServingHTTPReply?
        let expected: [String]
        var testDescription: String { name }
    }

    static let request = #"{"jsonrpc":"2.0","id":7,"method":"ping"}"#
    static let notification = #"{"jsonrpc":"2.0","method":"notifications/cancelled"}"#
    static let result = #"{"jsonrpc":"2.0","id":7,"result":{}}"#
    static let rpcError = #"{"jsonrpc":"2.0","id":7,"error":{"code":-32700,"message":"Parse error"}}"#

    static func failure(_ message: String) -> String {
        #"{"jsonrpc":"2.0","id":7,"error":{"code":-32603,"message":""# + message + "\"}}\n"
    }

    static func nullFailure(_ message: String) -> String {
        #"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":""# + message + "\"}}\n"
    }

    @Test(arguments: [
        ForwardRow(name: "200 relays", frame: request, reply: .init(status: 200, body: Data(result.utf8)), expected: [result + "\n"]),
        ForwardRow(name: "request 202 empty", frame: request, reply: .init(status: 202, body: Data()),
                   expected: [failure("proxy: empty response (HTTP 202)")]),
        ForwardRow(name: "request 202 body", frame: request, reply: .init(status: 202, body: Data(result.utf8)), expected: [result + "\n"]),
        ForwardRow(name: "notification 202 empty", frame: notification, reply: .init(status: 202, body: Data()), expected: []),
        ForwardRow(name: "notification 202 body", frame: notification, reply: .init(status: 202, body: Data(result.utf8)), expected: []),
        ForwardRow(name: "true id 500", frame: #"{"id":true}"#, reply: .init(status: 500, body: Data("boom".utf8)),
                   expected: [nullFailure("proxy: HTTP 500")]),
        ForwardRow(name: "not json 500 empty", frame: "not json", reply: .init(status: 500, body: Data()),
                   expected: [nullFailure("proxy: empty response (HTTP 500)")]),
        ForwardRow(name: "top-level number thrown", frame: "5", reply: nil, expected: [nullFailure("proxy: daemon gone")]),
        ForwardRow(name: "BOM 500 empty", frame: "\u{feff}" + request, reply: .init(status: 500, body: Data()),
                   expected: [#"{"jsonrpc":"2.0","id":null,"error":{"code":-32603,"message":"proxy: empty response (HTTP 500)"}}"# + "\n"]),
        ForwardRow(name: "non-HTTP", frame: request, reply: .init(status: nil, body: Data(result.utf8)),
                   expected: [failure("proxy: non-HTTP response")]),
        ForwardRow(name: "200 empty", frame: request, reply: .init(status: 200, body: Data()),
                   expected: [failure("proxy: empty response (HTTP 200)")]),
        ForwardRow(name: "500", frame: request, reply: .init(status: 500, body: Data("boom".utf8)),
                   expected: [failure("proxy: HTTP 500")]),
        ForwardRow(name: "500 JSON-RPC error relays", frame: request, reply: .init(status: 500, body: Data(rpcError.utf8)),
                   expected: [rpcError + "\n"]),
        ForwardRow(name: "notification 500 JSON-RPC error", frame: notification, reply: .init(status: 500, body: Data(rpcError.utf8)),
                   expected: []),
        ForwardRow(name: "thrown",frame: request, reply: nil, expected: [failure("proxy: daemon gone")]),
        ForwardRow(name: "thrown LF", frame: request, reply: nil, expected: [failure(#"proxy: daemon\ngone"#)]),
        ForwardRow(name: "notification non-HTTP", frame: notification, reply: .init(status: nil, body: Data()), expected: []),
        ForwardRow(name: "notification 200 empty", frame: notification, reply: .init(status: 200, body: Data()), expected: []),
        ForwardRow(name: "notification 500", frame: notification, reply: .init(status: 500, body: Data("boom".utf8)), expected: []),
        ForwardRow(name: "notification thrown", frame: notification, reply: nil, expected: []),
    ])
    func forward(row: ForwardRow) async throws {
        let output = StandInStdoutFrameSink()
        let transport = StandInFrameTransport { _, _ in
            guard let reply = row.reply else { throw DaemonGone(message: row.name == "thrown LF" ? "daemon\ngone" : "daemon gone") }
            return reply
        }
        try await bridge(transport: transport, output: output).forward(Data(row.frame.utf8))
        #expect(await output.snapshot() == row.expected.map { Data($0.utf8) })
        #expect(await transport.postedFrames() == [Data(row.frame.utf8)])
    }

    struct RunRow: Sendable, CustomTestStringConvertible {
        let name: String
        let chunks: [Data]
        let posted: [String]
        let log: [String]
        var testDescription: String { name }
    }

    static let oversized = Data(repeating: 0x61, count: 4_194_305)
    static let dropLine = "probe proxy: frame exceeds 4194304 byte limit, dropped"

    @Test(arguments: [
        RunRow(name: "split on newline", chunks: [Data("{\"id\":1}\n{\"id\"".utf8), Data(":2}\n".utf8)],
               posted: [#"{"id":1}"#, #"{"id":2}"#], log: []),
        RunRow(name: "empty lines skipped", chunks: [Data("\n\n{\"id\":1}\n\n".utf8)],
               posted: [#"{"id":1}"#], log: []),
        RunRow(name: "CR-only line skipped", chunks: [Data("\r\n\r\r\n{\"id\":1}\n".utf8)],
               posted: [#"{"id":1}"#], log: []),
        RunRow(name: "CRLF frame forwards without CR", chunks: [Data("{\"id\":1}\r\n{\"a\":\"x\ry\"}\r\r\n".utf8)],
               posted: [#"{"id":1}"#, "{\"a\":\"x\ry\"}"], log: []),
        RunRow(name: "oversized frame dropped", chunks: [oversized + Data("\n{\"id\":2}\n".utf8)],
               posted: [#"{"id":2}"#], log: [dropLine]),
        RunRow(name: "cap-sized frame plus CR dropped",
               chunks: [Data(repeating: 0x61, count: 4_194_304) + Data("\r\n{\"id\":2}\n".utf8)],
               posted: [#"{"id":2}"#], log: [dropLine]),
        RunRow(name: "newline ends discarded oversized line", chunks: [oversized, Data("{\"id\":3}\n".utf8)],
               posted: [], log: [dropLine]),
        RunRow(name: "oversized across reads", chunks: [Data(repeating: 0x61, count: 3_000_000),
               Data(repeating: 0x61, count: 2_000_000), Data("tail\n{\"id\":3}\n".utf8)],
               posted: [#"{"id":3}"#], log: [dropLine]),
        RunRow(name: "last line without newline forwarded", chunks: [Data("{\"id\":1}\n{\"id\":2}".utf8)],
               posted: [#"{"id":1}"#, #"{"id":2}"#], log: []),
        RunRow(name: "last CR-only line skipped", chunks: [Data("{\"id\":1}\n\r".utf8)],
               posted: [#"{"id":1}"#], log: []),
        RunRow(name: "last line trailing CRs stripped", chunks: [Data("{\"id\":1}\r\r".utf8)],
               posted: [#"{"id":1}"#], log: []),
        RunRow(name: "oversized last line dropped", chunks: [oversized], posted: [], log: [dropLine]),
        RunRow(name: "cap-sized last line plus CR dropped",
               chunks: [Data(repeating: 0x61, count: 4_194_304) + Data("\r".utf8)], posted: [], log: [dropLine]),
        RunRow(name: "exactly cap-sized last line forwarded", chunks: [Data(repeating: 0x61, count: 4_194_304)],
               posted: [String(repeating: "a", count: 4_194_304)], log: []),
        RunRow(name: "oversized then unterminated tail dropped", chunks: [oversized, Data("{\"id\":3}".utf8)],
               posted: [], log: [dropLine]),
        RunRow(name: "oversized across reads without newline", chunks: [Data(repeating: 0x61, count: 3_000_000),
               Data(repeating: 0x61, count: 2_000_000)], posted: [], log: [dropLine]),
        RunRow(name: "discarded oversized line CR tail at EOF", chunks: [oversized, Data("\r\r".utf8)],
               posted: [], log: [dropLine]),
        RunRow(name: "frame after discarded oversized line CR tail posted", chunks: [oversized, Data("\r\r\n{\"id\":4}".utf8)],
               posted: [#"{"id":4}"#], log: [dropLine]),
        RunRow(name: "CR-only tail skipped", chunks: [Data("\r".utf8)], posted: [], log: []),
        RunRow(name: "whitespace-only lines forwarded CR stripped", chunks: [Data("  \t\n \t \r\n".utf8)],
               posted: ["  \t", " \t "], log: []),
        RunRow(name: "whitespace-only tail forwarded CR stripped", chunks: [Data(" \t\r".utf8)], posted: [" \t"], log: []),
    ])
    func run(row: RunRow) async throws {
        let output = StandInStdoutFrameSink()
        let log = StandInStderrLineSink()
        let transport = StandInFrameTransport { frame, _ in ServingHTTPReply(status: 200, body: frame) }
        let input = StandInStdinFrameSource(chunks: row.chunks)
        try await bridge(transport: transport, input: input, output: output, log: log, profile: .probe).run()
        let posted = await transport.postedFrames()
        #expect(posted.count == row.posted.count)
        #expect(Set(posted) == Set(row.posted.map { Data($0.utf8) }))
        #expect(log.snapshot() == row.log)
        let outputFrames = await output.snapshot()
        #expect(outputFrames.count == row.posted.count)
        #expect(Set(outputFrames) == Set(row.posted.map { Data(($0 + "\n").utf8) }))
    }
}
