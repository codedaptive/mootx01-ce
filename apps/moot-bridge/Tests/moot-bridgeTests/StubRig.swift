import Foundation
import Testing
@testable import moot_bridge

struct StubRig {

    private let root: URL
    private let backendALogURL: URL
    private let backendBLogURL: URL
    private let server: BridgeServer
    private let backends: [BridgeBackend]

    init() throws {
        root = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot bridge frame-rejection-\(ProcessInfo.processInfo.processIdentifier)-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)

        let scriptURL = root.appendingPathComponent("stub.awk")
        try Self.stubProgram.write(to: scriptURL, atomically: true, encoding: .utf8)
        backendALogURL = root.appendingPathComponent("backendA.log")
        backendBLogURL = root.appendingPathComponent("backendB.log")
        FileManager.default.createFile(atPath: backendALogURL.path, contents: nil)
        FileManager.default.createFile(atPath: backendBLogURL.path, contents: nil)

        let verbMap = VerbMap(write: "stub_write", query: "stub_query",
                              constantArgs: [:], resultFormat: .mootText)
        let backends = [
            BridgeBackend(
                transport: RawMCPBackend(
                    name: "stubA",
                    command: "\(Self.logEnvVar)=\"\(backendALogURL.path)\" /usr/bin/awk -f \"\(scriptURL.path)\""),
                name: "stubA", verbMap: verbMap),
            BridgeBackend(
                transport: RawMCPBackend(
                    name: "stubB",
                    command: "\(Self.logEnvVar)=\"\(backendBLogURL.path)\" /usr/bin/awk -f \"\(scriptURL.path)\""),
                name: "stubB", verbMap: verbMap),
        ]
        self.backends = backends
        server = BridgeServer(backends: backends, primaryIndex: 0, stats: BridgeStats())
    }

    private static let barrierA = #"{"jsonrpc":"2.0","id":99,"method":"initialize","params":{}}"#
    private static let switchToB = #"{"jsonrpc":"2.0","id":98,"method":"tools/call","params":{"name":"bridge_set_primary","arguments":{"backend":"stubB"}}}"#
    private static let barrierB = #"{"jsonrpc":"2.0","id":97,"method":"initialize","params":{}}"#

    func drive(_ lines: [String]) async throws -> [JSONValue] {
        for backend in backends { try await backend.transport.start() }

        let clientToBridge = Pipe()
        let bridgeToClient = Pipe()

        let all = lines + [Self.barrierA, Self.switchToB, Self.barrierB]
        clientToBridge.fileHandleForWriting.write(Data((all.joined(separator: "\n") + "\n").utf8))
        clientToBridge.fileHandleForWriting.closeFile()

        try await server.run(clientIn: clientToBridge.fileHandleForReading,
                             clientOut: bridgeToClient.fileHandleForWriting)

        bridgeToClient.fileHandleForWriting.closeFile()
        let out = bridgeToClient.fileHandleForReading.readDataToEndOfFile()
        for backend in backends { await backend.transport.stop() }

        let responses = String(decoding: out, as: UTF8.self)
            .split(separator: "\n")
            .compactMap { try? JSONDecoder().decode(JSONValue.self, from: Data($0.utf8)) }

        try #require(responses.count >= 3, "settle sequence produced no responses")
        let tail = responses.suffix(3)
        #expect(tail[tail.startIndex]["id"] == JSONValue.number(99), "barrier A unanswered")
        #expect(tail[tail.startIndex + 1]["id"] == JSONValue.number(98), "primary flip unanswered")
        #expect(tail[tail.startIndex + 2]["id"] == JSONValue.number(97), "barrier B unanswered")
        return Array(responses.dropLast(3))
    }

    func linesReceivedByA() -> [String] { Self.clientLines(of: backendALogURL, barrier: Self.barrierA) }
    func linesReceivedByB() -> [String] { Self.clientLines(of: backendBLogURL, barrier: Self.barrierB) }
    func rawBytesReceivedByA() -> Data { (try? Data(contentsOf: backendALogURL)) ?? Data() }

    private static func clientLines(of url: URL, barrier: String) -> [String] {
        let text = (try? String(contentsOf: url, encoding: .utf8)) ?? ""
        var lines = text.split(separator: "\n").map(String.init)
        guard lines.last == barrier else {
            Issue.record("the settle barrier must be the last line this backend saw; got \(lines)")
            return lines
        }
        lines.removeLast()
        return lines
    }

    func tearDown() { try? FileManager.default.removeItem(at: root) }

    static let logEnvVar = "MOOT_BRIDGE_STUB_LOG"

    static func handshake(_ transport: RawMCPBackend, name: String) async throws {
        let line = #"{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"moot-bridge","version":"0.1.0"}}}"#
        let reply = try await transport.sendAndReceive(Data(line.utf8))
        let parsed = try JSONDecoder().decode(JSONValue.self, from: reply)
        #expect(parsed.objectValue != nil, "\(name) initialize reply is not a JSON object")
        #expect(parsed["error"] == nil, "\(name) initialize reply carries an error")
        #expect(parsed["result"] != nil, "\(name) initialize reply has no result")
    }

    static let stubProgram = """
    # Stub MCP backend for the moot-bridge frame-rejection tests.
    #
    # Appends every line received to $\(logEnvVar) so a test can assert what did
    # and did not reach the backend, then replies the way a real JSON-RPC server
    # replies:
    #   line with a numeric "id"      -> a result echoing that id
    #   line with "method" and no id  -> a notification: no reply
    #   anything else                 -> parseError with a null id. This is the
    #     unread response that desynchronizes a session when the bridge forwards
    #     a frame it should have refused, so the stub must produce it.
    {
        log_path = ENVIRON["\(logEnvVar)"]
        print $0 >> log_path
        fflush(log_path)
        if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
            id_text = substr($0, RSTART, RLENGTH)
            sub(/^"id"[ ]*:[ ]*/, "", id_text)
            printf "{\\"jsonrpc\\":\\"2.0\\",\\"id\\":%s,\\"result\\":{\\"tools\\":[],\\"echo\\":%s}}\\n", id_text, id_text
        } else if (index($0, "\\"method\\"") > 0) {
            # a notification — a real backend sends nothing back
        } else {
            printf "{\\"jsonrpc\\":\\"2.0\\",\\"id\\":null,\\"error\\":{\\"code\\":-32700,\\"message\\":\\"stub backend: parse error\\"}}\\n"
        }
        fflush()
    }
    """
}
