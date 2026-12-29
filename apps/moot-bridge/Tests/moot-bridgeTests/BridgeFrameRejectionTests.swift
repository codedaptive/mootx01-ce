import Foundation
import Synchronization
import Testing
@testable import moot_bridge

// BridgeFrameRejectionTests.swift — regression proof for frame rejection at the boundary.
//
// The failure these tests guard against: if a malformed client line is
// indistinguishable from a valid id-less notification — both yielding a nil
// `id`, both taking the notification branch — the raw bytes go to BOTH backends.
// A JSON-RPC backend answers a malformed frame with a parseError, nothing reads
// that response, and the NEXT sendAndReceive consumes it instead of its own
// result. Every response after that is skewed by one for the life of the
// process. The bridge must therefore refuse such a frame at the boundary.
//
// Two layers of proof here:
//
//   1. `BridgeServer.classifyFrame` unit tests — the three-way split itself, and
//      the parseError/invalidRequest distinction, with no process and no I/O.
//
//   2. A live wired suite that runs a real `BridgeServer` over real
//      `RawMCPBackend` transports against two STUB backends. The stubs append
//      every line they receive to a log file, which is the only way to assert
//      the actual requirement — that a rejected frame reaches NO
//      backend. The stubs also answer a frame they cannot parse with a
//      parseError, exactly as a real backend does, so the desynchronization is
//      reproduced faithfully rather than assumed.
//
// The stub backends are `/usr/bin/awk` scripts, so this suite runs without
// any installed MCP server dependency.

// MARK: - Unit: the three-way split

@Suite("BridgeServer.classifyFrame")
struct BridgeFrameClassificationTests {

    /// A well-formed request carrying an id classifies as `.request`, and the
    /// method and id the classifier extracted are the ones downstream uses.
    @Test func requestWithIDIsARequest() {
        let line = Data(#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#.utf8)
        guard case .request(_, let method, let id) = BridgeServer.classifyFrame(line) else {
            Issue.record("expected .request")
            return
        }
        #expect(method == "tools/list")
        #expect(id == .number(1))
    }

    /// A well-formed envelope with no id is a genuine notification — the one
    /// case that legitimately reaches both backends.
    @Test func envelopeWithoutIDIsANotification() {
        let line = Data(#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.utf8)
        #expect(BridgeServer.classifyFrame(line) == .notification)
    }

    /// An explicit `"id": null` is a REQUEST, not a notification: JSON-RPC 2.0
    /// permits a null id, and the classifier tests for presence of the key
    /// rather than for a non-null value.
    @Test func explicitNullIDIsStillARequest() {
        let line = Data(#"{"jsonrpc":"2.0","id":null,"method":"tools/list"}"#.utf8)
        guard case .request(_, let method, let id) = BridgeServer.classifyFrame(line) else {
            Issue.record("expected .request for an explicit null id")
            return
        }
        #expect(method == "tools/list")
        #expect(id == .null)
    }

    /// Unparseable bytes are a parseError (-32700) — the frame never became JSON,
    /// so there is nothing to say about its envelope.
    @Test func unparseableLineIsParseError() {
        for bad in ["{", "not json at all", #"{"jsonrpc": "2.0""#, #"{"a":}"#] {
            guard case .reject(let code, _) = BridgeServer.classifyFrame(Data(bad.utf8)) else {
                Issue.record("expected .reject for \(bad)")
                return
            }
            #expect(code == BridgeServer.parseErrorCode, "wrong code for \(bad)")
        }
    }

    /// Valid JSON that is not a JSON-RPC envelope is invalidRequest (-32600), NOT
    /// parseError. Collapsing the two would tell a client "bad JSON" when the
    /// JSON was fine and only the envelope was wrong.
    @Test func validJSONThatIsNotAnEnvelopeIsInvalidRequest() {
        let notEnvelopes = [
            #"[1,2,3]"#,                                  // bare array
            #""just a string""#,                          // bare string
            #"42"#,                                       // bare number
            #"true"#,                                     // bare bool
            #"null"#,                                     // bare null
            #"{}"#,                                       // object, no fields
            #"{"id":1,"method":"tools/list"}"#,           // no jsonrpc
            #"{"jsonrpc":"1.0","id":1,"method":"x"}"#,    // wrong jsonrpc version
            #"{"jsonrpc":"2.0","id":1}"#,                 // no method
            #"{"jsonrpc":"2.0","id":1,"method":7}"#,      // method is not a string
        ]
        for line in notEnvelopes {
            guard case .reject(let code, _) = BridgeServer.classifyFrame(Data(line.utf8)) else {
                Issue.record("expected .reject for \(line)")
                return
            }
            #expect(code == BridgeServer.invalidRequestCode, "wrong code for \(line)")
        }
    }

    /// The two codes are the JSON-RPC 2.0 standard values. A client must not be able to
    /// tell whether its bad frame was refused by the bridge or by a backend.
    @Test func codesMatchTheJSONRPCStandard() {
        #expect(BridgeServer.parseErrorCode == -32700)
        #expect(BridgeServer.invalidRequestCode == -32600)
    }

    /// Refused side of the shared frame vectors. Every R-vector must be a parse error with
    /// code -32700, the same answer the Rust port gives for the same vector in
    /// rust/tests/frame_rejection.rs. A frame that serde_json refuses is refused
    /// here at the boundary, before any backend sees it.
    @Test("R1-R20: a frame serde_json refuses is a -32700 parse error",
          arguments: FrameAgreementVector.refused)
    func refusedFrameIsParseError(_ vector: FrameAgreementVector) {
        let disposition = BridgeServer.classifyFrame(Data(vector.frame.utf8))
        guard case .reject(let code, _) = disposition else {
            Issue.record("\(vector.id): expected .reject, got \(disposition)")
            return
        }
        #expect(code == BridgeServer.parseErrorCode, "\(vector.id): wrong code")
    }

    /// Accepted side of the shared frame vectors. These frames are valid to serde_json and
    /// must stay notifications here. A4 is a request, so it has its own test below.
    @Test("A1, A1b, A2-A3, A5, A6: a frame serde_json accepts is a notification",
          arguments: FrameAgreementVector.acceptedNotifications)
    func acceptedFrameIsNotification(_ vector: FrameAgreementVector) {
        let disposition = BridgeServer.classifyFrame(Data(vector.frame.utf8))
        #expect(disposition == .notification, "\(vector.id): got \(disposition)")
    }

    /// A4: a duplicate member keeps its last value, as serde_json does. The
    /// frame is therefore a request whose method is "b" and whose id is 1.
    @Test("A4: a duplicate member keeps the last value, as serde_json does")
    func duplicateMethodKeyKeepsTheLastValue() {
        let line = Data(#"{"jsonrpc":"2.0","id":1,"method":"a","method":"b"}"#.utf8)
        guard case .request(let parsed, let method, let id) = BridgeServer.classifyFrame(line) else {
            Issue.record("A4: expected .request")
            return
        }
        #expect(method == "b")
        #expect(id == .number(1))
        #expect(parsed["method"] == JSONValue.string("b"))
    }

    /// `StrictJSONScan.decode` builds the values of a frame with a string escape, a
    /// surrogate pair, an underflowing number and each literal. The string comes from
    /// Foundation's decoder and the number reads as zero (A2).
    @Test func decodedFrameCarriesItsValues() throws {
        let line = Data(#"{"jsonrpc":"2.0","method":"xé😀","params":[1e-400,-0.5,true,null]}"#.utf8)
        let parsed = try StrictJSONScan.decode(line)
        #expect(parsed["method"] == JSONValue.string("x\u{e9}\u{1F600}"))
        #expect(parsed["params"] == JSONValue.array([.number(0), .number(-0.5), .bool(true), .null]))
    }
}

/// The nesting depth at which serde_json refuses the R20 frame. The Rust port uses
/// the same value (`SERDE_JSON_REFUSED_NESTING` in rust/tests/frame_rejection.rs),
/// and its pin test checks that value against the installed serde_json.
///
/// serde_json 1.0.151 starts `remaining_depth` at 128 (src/de.rs:63) and spends one
/// level per `[` or `{`. The frame's outer object is one of those levels, so 127
/// brackets make 128 open containers, and the 128th is refused. A6 sits one level
/// shallower and is still accepted.
private let serdeJSONRefusedNesting = 127

/// The R20 frame: `{H},"params":` followed by `depth` `[`, `depth` `]`, and the
/// closing `}` of the outer object. `H` is `"jsonrpc":"2.0","method":"x"`.
private func nestedFrame(depth: Int) -> String {
    #"{"jsonrpc":"2.0","method":"x","params":"#
        + String(repeating: "[", count: depth)
        + String(repeating: "]", count: depth)
        + "}"
}

/// One frame from the shared agreement vectors. `id` is the vector name, so a failing
/// case names the vector it came from.
struct FrameAgreementVector: Sendable, CustomTestStringConvertible {
    let id: String
    let frame: String

    var testDescription: String { id }

    /// R1-R20: the frames serde_json refuses. Each entry must be refused with
    /// -32700. R19 is six separate frames, one per malformed number form.
    static let refused: [FrameAgreementVector] = [
        FrameAgreementVector(id: "R1", frame: #"{"jsonrpc":"2.0","method":"notifications/x",}"#),
        FrameAgreementVector(id: "R2", frame: #"{"jsonrpc":"2.0","method":"x","params":[1,]}"#),
        FrameAgreementVector(id: "R3", frame: "\u{FEFF}" + #"{"jsonrpc":"2.0","method":"x"}"#),
        FrameAgreementVector(id: "R4", frame: #"{"jsonrpc":"2.0","method":"x","params":[01]}"#),
        FrameAgreementVector(id: "R5", frame: #"{"jsonrpc":"2.0","method":"x","params":[NaN]}"#),
        FrameAgreementVector(id: "R6", frame: #"{"jsonrpc":"2.0","method":"x","params":[Infinity]}"#),
        FrameAgreementVector(id: "R7", frame: #"{"jsonrpc":"2.0","method":"x","params":[-Infinity]}"#),
        // R8 needs a real TAB inside the string, so it is built by concatenation.
        FrameAgreementVector(id: "R8", frame: #"{"jsonrpc":"2.0","method":"x","params":["a"#
                                           + "\t" + #"b"]}"#),
        FrameAgreementVector(id: "R9", frame: #"{"jsonrpc":"2.0","method":"x","params":["\x"]}"#),
        FrameAgreementVector(id: "R10", frame: #"{"jsonrpc":"2.0","method":"x","params":["\ud800"]}"#),
        FrameAgreementVector(id: "R11", frame: #"{"jsonrpc":"2.0","method":"x","params":["\udc00"]}"#),
        FrameAgreementVector(id: "R12", frame: #"{"jsonrpc":"2.0","method":"x","params":[1e400]}"#),
        FrameAgreementVector(id: "R13", frame: #"{"jsonrpc":"2.0","method":"x","params":[1"#
                                           + String(repeating: "0", count: 400) + #"]}"#),
        FrameAgreementVector(id: "R14", frame: #"{"jsonrpc":"2.0","method":"x"} x"#),
        FrameAgreementVector(id: "R15", frame: #"{"jsonrpc":"2.0","method":"x"}{}"#),
        FrameAgreementVector(id: "R16", frame: #"{'jsonrpc':'2.0','method':'x'}"#),
        FrameAgreementVector(id: "R17", frame: #"{jsonrpc:"2.0",method:"x"}"#),
        FrameAgreementVector(id: "R18", frame: #"{"jsonrpc":"2.0","method":"x"/*c*/}"#),
        FrameAgreementVector(id: "R19a", frame: #"{"jsonrpc":"2.0","method":"x","params":[+1]}"#),
        FrameAgreementVector(id: "R19b", frame: #"{"jsonrpc":"2.0","method":"x","params":[.5]}"#),
        FrameAgreementVector(id: "R19c", frame: #"{"jsonrpc":"2.0","method":"x","params":[1.]}"#),
        FrameAgreementVector(id: "R19d", frame: #"{"jsonrpc":"2.0","method":"x","params":[0x1]}"#),
        FrameAgreementVector(id: "R19e", frame: #"{"jsonrpc":"2.0","method":"x","params":[1e]}"#),
        FrameAgreementVector(id: "R19f", frame: #"{"jsonrpc":"2.0","method":"x","params":[-]}"#),
        FrameAgreementVector(id: "R20", frame: nestedFrame(depth: serdeJSONRefusedNesting)),
    ]

    /// A1, A1b, A2-A3, A5, A6: the frames serde_json accepts. Each entry must be accepted as
    /// a notification. A4 is a request and is tested on its own.
    static let acceptedNotifications: [FrameAgreementVector] = [
        FrameAgreementVector(id: "A1", frame: #"{"jsonrpc":"2.0","method":"x","params":["😀"]}"#),
        // The raw literal keeps both six-byte JSON escapes in the frame sent to the parser.
        FrameAgreementVector(id: "A1b", frame: #"{"jsonrpc":"2.0","method":"x","params":["\ud83d\ude00"]}"#),
        FrameAgreementVector(id: "A2", frame: #"{"jsonrpc":"2.0","method":"x","params":[1e308,-0,0.5e-3,12345678901234567890123,1e-400]}"#),
        // Leading space and TAB, then the frame, then a trailing space: JSON whitespace.
        FrameAgreementVector(id: "A3", frame: " " + "\t" + #"{"jsonrpc":"2.0","method":"x"}"# + " "),
        FrameAgreementVector(id: "A5", frame: #"{"jsonrpc":"2.0","method":"x","params":["é","é"]}"#),
        FrameAgreementVector(id: "A6", frame: nestedFrame(depth: serdeJSONRefusedNesting - 1)),
    ]
}

// MARK: - Wired: rejected frames reach no backend

@Suite("moot-bridge frame rejection (stub backends)", .timeLimit(.minutes(1)))
struct BridgeFrameRejectionWiredTests {

    /// A malformed line is answered by the BRIDGE with a parseError carrying a
    /// null id, and reaches NEITHER backend.
    ///
    /// This is the regression test. A regression shows up as the malformed line
    /// taking the notification path: both backend logs contain it and the client
    /// receives no error at all.
    @Test func malformedLineIsRejectedAndNotForwarded() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let responses = try await rig.drive(["{"])

        try #require(responses.count == 1, "the bridge owes the client exactly one error")
        let error = try #require(responses[0]["error"])
        #expect(error["code"] == JSONValue.number(Double(BridgeServer.parseErrorCode)))
        #expect(responses[0]["id"] == JSONValue.null, "a refused frame has no id to echo")

        #expect(rig.linesReceivedByA().isEmpty, "backend A must receive nothing at all")
        #expect(rig.linesReceivedByB().isEmpty, "backend B must receive nothing at all")
    }

    /// THE DESYNCHRONIZATION TEST. A malformed line followed by two valid
    /// requests: each request must receive ITS OWN response.
    ///
    /// A regression shows up as the malformed line being forwarded: each backend
    /// answers it with an unread parseError, the id-1 request then reads that
    /// stale error, and id 2 reads id 1's result.
    @Test func malformedLineDoesNotDesynchronizeTheSession() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let responses = try await rig.drive([
            "{",
            #"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
            #"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{}}"#,
        ])

        // #require, not #expect: a regression here yields FEWER responses, and
        // indexing on past the end would crash the runner instead of reporting
        // the failure. Fail cleanly and stop.
        try #require(responses.count == 3, "one error plus one response per request")

        // The first response is the bridge's refusal; it is not correlated to any
        // request, so it carries a null id and must not be mistaken for one.
        #expect(responses[0]["id"] == JSONValue.null)
        #expect(responses[0]["error"] != nil)

        // Every subsequent response carries its OWN request's id. The stub echoes
        // the id it was asked with into `result.echo`, so a skew would show up as
        // an echo that disagrees with the envelope id.
        #expect(responses[1]["id"] == JSONValue.number(1))
        #expect(responses[1]["result"]?["echo"] == JSONValue.number(1))
        #expect(responses[2]["id"] == JSONValue.number(2))
        #expect(responses[2]["result"]?["echo"] == JSONValue.number(2))

        // And the malformed line reached neither backend, so neither had a stale
        // parseError sitting on its stdout to hand to the next reader.
        #expect(!rig.linesReceivedByA().contains("{"))
        #expect(!rig.linesReceivedByB().contains("{"))
    }

    /// Valid JSON that is not a JSON-RPC envelope is refused as invalidRequest
    /// and, like a malformed frame, reaches no backend.
    @Test func nonEnvelopeJSONIsRejectedAndNotForwarded() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let marker = #"{"hello":"world"}"#
        let responses = try await rig.drive([marker])

        try #require(responses.count == 1)
        #expect(responses[0]["error"]?["code"]
                == JSONValue.number(Double(BridgeServer.invalidRequestCode)))
        #expect(responses[0]["id"] == JSONValue.null)

        #expect(rig.linesReceivedByA().isEmpty)
        #expect(rig.linesReceivedByB().isEmpty)
    }

    /// A non-envelope that DOES carry an id is refused too, end to end.
    ///
    /// The envelope guard in `BridgeServer.classifyFrame` runs before the id is read,
    /// so this frame and the id-less one above are refused by the same guard. This test
    /// checks the id-bearing case through `handleClientMessage`: the client gets the
    /// -32600 answer with a null id, and no backend receives the line.
    @Test func nonEnvelopeWithAnIDIsRejectedAndNotForwarded() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let marker = #"{"id":7,"method":"tools/list"}"#  // no `jsonrpc` member
        let responses = try await rig.drive([marker])

        try #require(responses.count == 1)
        #expect(responses[0]["error"]?["code"]
                == JSONValue.number(Double(BridgeServer.invalidRequestCode)))
        // Null even though the frame carried id 7: the frame is not a JSON-RPC
        // message, so the bytes at `id` are not a JSON-RPC id to echo.
        #expect(responses[0]["id"] == JSONValue.null)

        #expect(rig.linesReceivedByA().isEmpty)
        #expect(rig.linesReceivedByB().isEmpty)
    }

    /// A GENUINE notification is unaffected: valid envelope, no id, still
    /// forwarded to both backends, still no response to the client. The
    /// rejection rule narrows the notification path; it must not close it.
    @Test func genuineNotificationStillReachesBothBackends() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let notification = #"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        let responses = try await rig.drive([notification])

        #expect(responses.isEmpty, "a notification is owed no response")
        #expect(rig.linesReceivedByA() == [notification])
        #expect(rig.linesReceivedByB() == [notification])
    }

    /// The ordinary path is untouched: a request gets its own response back with
    /// its own id.
    @Test func normalRequestStillCorrelates() async throws {
        let rig = try StubRig()
        defer { rig.tearDown() }

        let responses = try await rig.drive([
            #"{"jsonrpc":"2.0","id":41,"method":"initialize","params":{}}"#,
            #"{"jsonrpc":"2.0","id":42,"method":"initialize","params":{}}"#,
        ])

        try #require(responses.count == 2)
        #expect(responses[0]["id"] == JSONValue.number(41))
        #expect(responses[0]["result"]?["echo"] == JSONValue.number(41))
        #expect(responses[1]["id"] == JSONValue.number(42))
        #expect(responses[1]["result"]?["echo"] == JSONValue.number(42))
    }
}

// MARK: - A failed notification forward is reported, and the session continues

/// Collects the lines `BridgeServer` reports through its `diagnostics` closure. The
/// closure is `@Sendable` and the bridge may call it from any task, so the buffer is
/// a `Mutex` rather than a plain array.
private final class DiagnosticsBox: Sendable {
    private let lines = Mutex<[String]>([])

    func append(_ line: String) { lines.withLock { $0.append(line) } }
    var all: [String] { lines.withLock { $0 } }
}

/// The dead secondary's script. It reads the handshake line, closes its own stdin,
/// and only then writes the handshake reply. That reply does not prove every copy
/// of the pipe's read end is closed; the test probes until a write is refused.
/// The sleeper outlasts the probe window without reading more input;
/// stopping the transport terminates it.
private let deadSecondaryScript = #"""
read -r line
exec 0<&-
printf '%s\n' '{"jsonrpc":"2.0","id":0,"result":{}}'
exec sleep 120
"""#

@Suite("notification diagnostics (stub backends)", .timeLimit(.minutes(1)))
struct NotificationDiagnosticsWiredTests {

    /// A notification whose forward to the secondary fails is reported as exactly one
    /// `[bridge] notification to <name> failed:` line, and the session carries on. A
    /// request sent after it is still answered by the live primary.
    ///
    /// This test drives `BridgeServer.run` itself. It does not use `StubRig.drive`,
    /// because that settle sequence flips the primary to the dead secondary. The
    /// handshake to the secondary is performed here, before the run, because
    /// `BridgeServer.run` does not start or handshake its backends. Harmless probe
    /// notifications then wait for a typed write failure before the bridge runs;
    /// the handshake reply alone does not prove the pipe has no remaining reader.
    @Test func deadSecondaryIsReportedOnceAndTheSessionContinues() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-bridge-diagnostics-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }

        let awkScript = root.appendingPathComponent("stub.awk")
        try StubRig.stubProgram.write(to: awkScript, atomically: true, encoding: .utf8)
        let deadScript = root.appendingPathComponent("dead.sh")
        try deadSecondaryScript.write(to: deadScript, atomically: true, encoding: .utf8)
        let primaryLog = root.appendingPathComponent("primary.log")
        FileManager.default.createFile(atPath: primaryLog.path, contents: nil)

        let verbMap = VerbMap(write: "stub_write", query: "stub_query",
                              constantArgs: [:], resultFormat: .mootText)
        // Paths are double-quoted, as StubRig's commands are, so the command parse
        // reads each one as a single word.
        let primary = BridgeBackend(
            transport: RawMCPBackend(
                name: "stubA",
                command: "\(StubRig.logEnvVar)=\"\(primaryLog.path)\" /usr/bin/awk -f \"\(awkScript.path)\""),
            name: "stubA", verbMap: verbMap)
        let secondary = BridgeBackend(
            transport: RawMCPBackend(name: "stubB", command: "/bin/sh \"\(deadScript.path)\""),
            name: "stubB", verbMap: verbMap)

        try await primary.transport.start()
        try await secondary.transport.start()
        try await StubRig.handshake(secondary.transport, name: "stubB")
        try await awaitWriteRefused(secondary.transport)

        let diagnostics = DiagnosticsBox()
        let server = BridgeServer(backends: [primary, secondary], primaryIndex: 0,
                                  stats: BridgeStats(),
                                  diagnostics: { diagnostics.append($0) })

        let notification = #"{"jsonrpc":"2.0","method":"notifications/initialized"}"#
        let request = #"{"jsonrpc":"2.0","id":5,"method":"tools/list","params":{}}"#
        let clientToBridge = Pipe()
        let bridgeToClient = Pipe()
        try clientToBridge.fileHandleForWriting.write(
            contentsOf: Data((notification + "\n" + request + "\n").utf8))
        try clientToBridge.fileHandleForWriting.close()  // EOF ends the run loop

        try await server.run(clientIn: clientToBridge.fileHandleForReading,
                             clientOut: bridgeToClient.fileHandleForWriting)

        try bridgeToClient.fileHandleForWriting.close()
        let out = bridgeToClient.fileHandleForReading.readDataToEndOfFile()
        await primary.transport.stop()
        await secondary.transport.stop()

        let responses = String(decoding: out, as: UTF8.self)
            .split(separator: "\n")
            .compactMap { try? JSONDecoder().decode(JSONValue.self, from: Data($0.utf8)) }
        // The notification is owed no reply, so the only response is the request's.
        try #require(responses.count == 1, "one response expected: the request's; got \(responses)")
        #expect(responses[0]["id"] == JSONValue.number(5))
        #expect(responses[0]["result"]?["echo"] == JSONValue.number(5),
                "the request must be answered by the live primary")

        let lines = diagnostics.all
        #expect(lines.count == 1, "exactly one diagnostics line; got \(lines)")
        let prefix = "[bridge] notification to stubB failed: "
        let line = try #require(lines.first, "a failed notification must produce diagnostics")
        #expect(line.hasPrefix(prefix), "the line must name the dead backend; got \(lines)")
        #expect(!line.dropFirst(prefix.count).trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
                "the diagnostics line must include a failure detail; got \(line)")
    }

    /// Waits for the closed-input secondary to refuse a probe without stopping its transport.
    private func awaitWriteRefused(_ backend: RawMCPBackend) async throws {
        let deadline = ContinuousClock.now.advanced(by: childHangBound)
        // An empty message: sendNotification appends one LF, so each probe writes one byte.
        let message = Data()
        let probeBytes = message.count + 1
        // The accepted bytes stay under 512, PIPE_BUF on macOS, so the pipe can always hold
        // them and no probe write can block, even if another process holds the read end open
        // without reading. At one byte every 100 ms the `childHangBound` (45 s) ends a wait that
        // never sees a refusal before the budget (480 bytes) is spent.
        var acceptedBytes = 0
        while true {
            guard acceptedBytes + probeBytes <= 480 else {
                throw MCPError(description: "no write was refused before the probe budget, kept below PIPE_BUF so no write can block, was spent")
            }
            do {
                try await backend.sendNotification(message)
            } catch is MCPError {
                return
            }
            acceptedBytes += probeBytes
            guard ContinuousClock.now < deadline else {
                throw MCPError(description: "no probe write to the closed-input secondary was refused within \(childHangBound)")
            }
            try await Task.sleep(for: .milliseconds(100))
        }
    }
}
