import Foundation
import Testing
@testable import moot_bridge

// BridgeMirrorConfirmationTests.swift — the write-confirmation step (SPEC § 5 B-6), wired
// through the server.
//
// The write-confirmation tests run a client `tools/call` through a live `BridgeServer` against two stub
// backends. The primary, which the client drives, answers the write with a fixed reply. The
// secondary answers the mirrored write with a scripted reply. The test then reads the
// bridge's own stats:
//
//   - `secondaryFailureCount` counts each mirror the bridge refuses.
//   - the `<secondary>.tools/call.mirror` latency series gets one sample for each mirror the
//     bridge accepts.
//
// The stubs log every line they receive, so these tests also check that the mirrored write
// reached the secondary under the secondary's own tool name, carrying the client's content.
// Without that check, a refusal test could pass because no mirror was sent at all.
//
// The gates the per-test comments name:
//   - G1, G2: the secondary's reply is read in the `mootText` form.
//   - G3, G4: the secondary's reply is read in the `jsonObjects` form, with and without `idKey`.
//   - G5: the client receives the primary's reply byte for byte (SPEC § 4 I-4 and I-6).
//
// G5 is asserted in every test: the bytes the bridge writes to the client are the primary's
// reply line, byte for byte. The primary reply has spaces after its colons and commas, so a
// bridge that re-serialized the reply would change its bytes and fail here.
//
// The `g2_..._fails` and `g3_..._fails` tests assert that the bridge refuses the mirror, so
// they fail while the bridge still accepts it. The `..._confirms` tests pass either way.
//
// The stubs are `/usr/bin/awk` scripts in a scratch directory whose name has a space, and
// every launch path is double-quoted.

@Suite("BridgeServer write confirmation, wired through the server", .timeLimit(.minutes(1)))
struct BridgeMirrorConfirmationTests {

    // MARK: - Stub program and fixtures

    /// The env var carrying the path of the file that holds the one reply line a stub sends.
    private static let replyEnvVar = "MOOT_BRIDGE_STUB_REPLY"

    /// The content the client writes in every test.
    private static let clientContent = "remember this"

    /// The primary's reply to the client's write. The spaces after colons and commas are
    /// deliberate: the bridge must relay this line byte for byte (G5).
    private static let primaryReply = #"{"jsonrpc": "2.0", "id": 7, "result": {"content": [{"type": "text", "text": "stored in the primary"}], "isError": false}}"#

    /// The stub backend. It logs every line it receives to `$MOOT_BRIDGE_STUB_LOG`, then
    /// answers `initialize` and `tools/list` with fixed results, answers other lines with a
    /// numeric id using the reply from `$MOOT_BRIDGE_STUB_REPLY`, and ignores notifications.
    ///
    /// The reply file is read once, in BEGIN, so every reply is exactly that file's line.
    /// `fflush()` after every write is load-bearing: without it awk block-buffers into the
    /// pipe and the bridge waits forever for a reply that was written but not flushed.
    private static let scriptedStub = #"""
        BEGIN {
            reply_path = ENVIRON["MOOT_BRIDGE_STUB_REPLY"]
            getline scripted < reply_path
            close(reply_path)
        }
        {
            log_path = ENVIRON["MOOT_BRIDGE_STUB_LOG"]
            print $0 >> log_path
            close(log_path)
            if (index($0, "\"method\":\"initialize\"") > 0) {
                printf "{\"jsonrpc\":\"2.0\",\"id\":0,\"result\":{\"tools\":[],\"echo\":0}}\n"
            } else if (index($0, "\"method\":\"tools/list\"") > 0) {
                print "{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"tools\":[{\"name\":\"moot_file_memory\"},{\"name\":\"moot_recall\"}]}}"
            } else if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
                print scripted
            }
            fflush()
        }
        """#

    /// One backend of a scenario.
    private struct Side {
        /// The backend's name in the config. It also prefixes its latency labels.
        let name: String
        /// The tool the client calls to write through this backend when it is primary.
        let write: String
        /// The backend's verbMap, `resultFormat` included.
        let verbMap: VerbMap
    }

    /// mootx01: writes through `moot_file_memory`, and its write replies are mootText. Its
    /// `subject` argument is required, so the bridge derives one from the content.
    private static func mootx01() -> Side {
        Side(name: "mootx01",
             write: "moot_file_memory",
             verbMap: VerbMap(write: "moot_file_memory",
                              query: "moot_recall",
                              constantArgs: ["location": "mirror"],
                              resultFormat: .mootText,
                              subjectArg: "subject"))
    }

    /// MemPalace: writes through `mempalace_add_drawer`, and its write replies are one JSON
    /// object inside a text item. `idKey` is nil when the config has none.
    private static func mempalace(idKey: String?) -> Side {
        Side(name: "mempalace",
             write: "mempalace_add_drawer",
             verbMap: VerbMap(write: "mempalace_add_drawer",
                              query: "mempalace_search",
                              constantArgs: ["wing": "bridge", "room": "mirror"],
                              resultFormat: .jsonObjects(idKey: idKey, contentKey: "text")))
    }

    /// A JSON-RPC reply whose `result.content` is `content`, as the line a backend writes.
    private static func replyLine(content: [[String: Any]]) throws -> String {
        let envelope: [String: Any] = [
            "jsonrpc": "2.0",
            "id": 1,
            "result": ["content": content],
        ]
        let data = try JSONSerialization.data(withJSONObject: envelope, options: [.sortedKeys])
        return String(decoding: data, as: UTF8.self)
    }

    /// A JSON-RPC reply carrying one text item. The encoder escapes the quotes inside `text`.
    private static func textReply(_ text: String) throws -> String {
        try replyLine(content: [["type": "text", "text": text]])
    }

    /// What one client write produced, as the bridge and its stubs saw it.
    private struct Outcome {
        /// The bytes the bridge wrote to the client, newline framing included.
        let clientOutput: String
        /// The client line the bridge was given, as sent.
        let clientLine: String
        /// Lines the primary received after its handshake.
        let primaryReceived: [String]
        /// Lines the secondary received after its handshake. This is the mirrored write,
        /// when one was sent.
        let secondaryReceived: [String]
        /// The bridge's stats snapshot, taken once the client write was handled.
        let stats: BridgeStatsSnapshot
        /// The secondary's name, which names its mirror latency series.
        let secondaryName: String
    }

    // MARK: - Rig

    private static func stubCommand(log: URL, reply: URL, script: URL) -> String {
        "\(StubRig.logEnvVar)=\"\(log.path)\" \(replyEnvVar)=\"\(reply.path)\" /usr/bin/awk -f \"\(script.path)\""
    }

    /// The lines a stub logged after its handshake line, in order.
    private static func receivedAfterHandshake(_ log: URL) throws -> [String] {
        let lines = try String(contentsOf: log, encoding: .utf8)
            .split(separator: "\n")
            .map(String.init)
        guard let first = lines.first else {
            Issue.record("stub log must hold the handshake: \(log.lastPathComponent)")
            return []
        }
        #expect(first.contains(#""method":"initialize""#),
                "first logged line must be the handshake: \(first)")
        return Array(lines.dropFirst())
    }

    /// Drives one client write through a bridge whose primary is `primary` and whose secondary
    /// is `secondary`. The secondary answers the mirrored write with `secondaryReply`, and the
    /// primary answers the client with `primaryReply`.
    private static func mirroredWrite(label: String,
                                      primary: Side,
                                      secondary: Side,
                                      secondaryReply: String) async throws -> Outcome {
        // The directory name has a space on purpose. The launch commands quote their paths
        // (see `stubCommand`), so a launch that splits on whitespace fails here.
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(
            "moot bridge mirror-confirmation \(ProcessInfo.processInfo.processIdentifier) \(label) \(UUID().uuidString)",
            isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }

        func file(_ name: String, _ body: String) throws -> URL {
            let url = root.appendingPathComponent(name)
            try body.write(to: url, atomically: true, encoding: .utf8)
            return url
        }
        let script = try file("stub.awk", scriptedStub)
        let primaryLog = try file("primary.log", "")
        let secondaryLog = try file("secondary.log", "")
        let primaryReplyFile = try file("primary-reply.json", primaryReply + "\n")
        let secondaryReplyFile = try file("secondary-reply.json", secondaryReply + "\n")

        let primaryTransport = RawMCPBackend(
            name: primary.name,
            command: stubCommand(log: primaryLog, reply: primaryReplyFile, script: script))
        let secondaryTransport = RawMCPBackend(
            name: secondary.name,
            command: stubCommand(log: secondaryLog, reply: secondaryReplyFile, script: script))

        // Both stubs are stopped on every exit path, so a failed run leaves no awk behind.
        let outcome: Outcome
        do {
            try await primaryTransport.start()
            try await secondaryTransport.start()
            try await StubRig.handshake(primaryTransport, name: primary.name)
            try await StubRig.handshake(secondaryTransport, name: secondary.name)

            let stats = BridgeStats()
            let server = BridgeServer(
                backends: [
                    BridgeBackend(transport: primaryTransport, name: primary.name,
                                  verbMap: primary.verbMap),
                    BridgeBackend(transport: secondaryTransport, name: secondary.name,
                                  verbMap: secondary.verbMap),
                ],
                primaryIndex: 0,
                stats: stats)

            // The client's write as one raw line, with a numeric id so the stubs answer it.
            // Raw-string interpolation (`\#(...)`) keeps the key order and spacing fixed, and
            // the primary's log is compared against this exact text.
            let clientLine = #"{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"\#(primary.write)","arguments":{"content":"\#(clientContent)"}}}"#
            let clientIn = Pipe()
            let clientOut = Pipe()
            try clientIn.fileHandleForWriting.write(contentsOf: Data((clientLine + "\n").utf8))
            try clientIn.fileHandleForWriting.close()  // EOF ends the run loop
            try await server.run(clientIn: clientIn.fileHandleForReading,
                                 clientOut: clientOut.fileHandleForWriting)
            try clientOut.fileHandleForWriting.close()
            let clientBytes = clientOut.fileHandleForReading.readDataToEndOfFile()

            // `run` returns only after the mirror's `sendAndReceive` has completed inline, so
            // the stats and the stub logs are final here.
            let snapshot = await stats.snapshot()
            outcome = Outcome(
                clientOutput: String(decoding: clientBytes, as: UTF8.self),
                clientLine: clientLine,
                primaryReceived: try receivedAfterHandshake(primaryLog),
                secondaryReceived: try receivedAfterHandshake(secondaryLog),
                stats: snapshot,
                secondaryName: secondary.name)
        } catch {
            await primaryTransport.stop()
            await secondaryTransport.stop()
            throw error
        }
        await primaryTransport.stop()
        await secondaryTransport.stop()
        return outcome
    }

    // MARK: - Assertions

    /// Asserts the mirror was sent: the client's write reached the primary verbatim, and
    /// exactly one mirrored write reached the secondary, under `expectedTool`, carrying the
    /// client's content. This holds whatever the secondary replied. It proves a mirror went
    /// out, so a refusal test cannot pass because nothing was sent.
    private static func assertMirrorSent(_ o: Outcome,
                                         expectedTool: String,
                                         sourceLocation: SourceLocation = #_sourceLocation) {
        #expect(o.primaryReceived == [o.clientLine],
                "the client's write must reach the primary verbatim",
                sourceLocation: sourceLocation)
        #expect(o.secondaryReceived.count == 1,
                "exactly one mirrored write must reach the secondary: \(o.secondaryReceived)",
                sourceLocation: sourceLocation)
        guard let mirrored = o.secondaryReceived.first else { return }
        let parsed = try? JSONDecoder().decode(JSONValue.self, from: Data(mirrored.utf8))
        #expect(parsed?["method"]?.stringValue == "tools/call",
                "the mirror must be a tools/call",
                sourceLocation: sourceLocation)
        #expect(parsed?["params"]?["name"]?.stringValue == expectedTool,
                "the mirror must use the secondary's write tool",
                sourceLocation: sourceLocation)
        #expect(parsed?["params"]?["arguments"]?["content"]?.stringValue == clientContent,
                "the mirror must carry the client's content",
                sourceLocation: sourceLocation)
    }

    /// G5: the bytes the bridge wrote to the client are the primary's reply line, byte for
    /// byte, and nothing else was written to the client.
    private static func assertClientReplyIsPrimaryReply(_ o: Outcome,
                                                        sourceLocation: SourceLocation = #_sourceLocation) {
        #expect(o.clientOutput == primaryReply + "\n",
                "G5: the client line must be the primary's reply, byte for byte",
                sourceLocation: sourceLocation)
    }

    /// Mirror latency samples recorded for the secondary. Zero when the series does not exist.
    private static func mirrorSamples(_ o: Outcome) -> Int {
        let label = "\(o.secondaryName).tools/call.mirror"
        return o.stats.series.first { $0.label == label }?.totalCount ?? 0
    }

    /// A confirmed mirror: no secondary failure, and one mirror latency sample.
    private static func assertConfirmed(_ o: Outcome,
                                        sourceLocation: SourceLocation = #_sourceLocation) {
        #expect(o.stats.secondaryFailureCount == 0,
                "a confirmed mirror is not a secondary failure",
                sourceLocation: sourceLocation)
        #expect(mirrorSamples(o) == 1,
                "a confirmed mirror records one `\(o.secondaryName).tools/call.mirror` sample",
                sourceLocation: sourceLocation)
    }

    /// A refused mirror: one secondary failure, and no mirror latency sample.
    private static func assertRefused(_ o: Outcome,
                                      sourceLocation: SourceLocation = #_sourceLocation) {
        #expect(o.stats.secondaryFailureCount == 1,
                "a refused mirror counts one secondary failure",
                sourceLocation: sourceLocation)
        #expect(mirrorSamples(o) == 0,
                "a refused mirror records no `\(o.secondaryName).tools/call.mirror` sample",
                sourceLocation: sourceLocation)
    }

    @Test func swappedSessionSplicesToolsReportsStatusAndMirrorsBack() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(
            "moot bridge swapped \(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        func file(_ name: String, _ body: String) throws -> URL {
            let url = root.appendingPathComponent(name)
            try body.write(to: url, atomically: true, encoding: .utf8)
            return url
        }
        let script = try file("stub.awk", Self.scriptedStub)
        let mootLog = try file("moot.log", "")
        let memLog = try file("mem.log", "")
        let mootReply = try file("moot-reply.json", Self.textReply("filed memory 0f8fad5b-d9cb-469f-a165-70867728950e") + "\n")
        let memReply = try file("mem-reply.json", Self.primaryReply + "\n")
        let moot = Self.mootx01()
        let mem = Self.mempalace(idKey: "drawer_id")
        let mootTransport = RawMCPBackend(name: moot.name, command: Self.stubCommand(log: mootLog, reply: mootReply, script: script))
        let memTransport = RawMCPBackend(name: mem.name, command: Self.stubCommand(log: memLog, reply: memReply, script: script))
        do {
            try await mootTransport.start()
            try await memTransport.start()
            try await StubRig.handshake(mootTransport, name: moot.name)
            try await StubRig.handshake(memTransport, name: mem.name)
            let stats = BridgeStats()
            let server = BridgeServer(backends: [
                BridgeBackend(transport: mootTransport, name: moot.name, verbMap: moot.verbMap),
                BridgeBackend(transport: memTransport, name: mem.name, verbMap: mem.verbMap),
            ], primaryIndex: 0, stats: stats)
            let write = #"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"mempalace_add_drawer","arguments":{"content":"remember this"}}}"#
            let requests = [
                #"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#,
                #"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"bridge_set_primary","arguments":{"backend":"mempalace"}}}"#,
                #"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"bridge_set_primary","arguments":{"backend":"unknown"}}}"#,
                #"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"bridge_set_primary","arguments":{}}}"#,
                write,
                #"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"bridge_status","arguments":{}}}"#,
            ]
            let clientIn = Pipe()
            let clientOut = Pipe()
            try clientIn.fileHandleForWriting.write(contentsOf: Data((requests.joined(separator: "\n") + "\n").utf8))
            try clientIn.fileHandleForWriting.close()
            try await server.run(clientIn: clientIn.fileHandleForReading, clientOut: clientOut.fileHandleForWriting)
            try clientOut.fileHandleForWriting.close()
            let output = String(decoding: clientOut.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
            let replies = try output.split(separator: "\n").map { try JSONDecoder().decode(JSONValue.self, from: Data($0.utf8)) }
            try #require(replies.count == 6)
            let tools = try #require(replies[0]["result"]?["tools"]?.arrayValue)
            #expect(tools.compactMap { $0["name"]?.stringValue } == ["moot_file_memory", "moot_recall", "bridge_set_primary", "bridge_status"])
            func text(_ reply: JSONValue) -> String? {
                reply["result"]?["content"]?.arrayValue?.first?["text"]?.stringValue
            }
            #expect(text(replies[1]) == "primary is now \"mempalace\" (was \"mootx01\"); reads and returned responses now come from \"mempalace\", writes still fan out to both")
            #expect(replies[2]["result"]?["isError"] == .bool(true))
            #expect(text(replies[2]) == "bridge_set_primary: unknown backend \"unknown\" — configured backends are: mootx01, mempalace")
            #expect(replies[3]["result"]?["isError"] == .bool(true))
            #expect(text(replies[3]) == "bridge_set_primary requires a `backend` string argument")
            #expect(try Self.receivedAfterHandshake(memLog) == [write])
            let mootLines = try Self.receivedAfterHandshake(mootLog)
            #expect(mootLines.count == 2)
            #expect(mootLines.first == requests[0])
            let mirror = try #require(mootLines.last)
            let parsedMirror = try JSONDecoder().decode(JSONValue.self, from: Data(mirror.utf8))
            #expect(parsedMirror["method"]?.stringValue == "tools/call")
            #expect(parsedMirror["params"]?["name"]?.stringValue == "moot_file_memory")
            #expect(parsedMirror["params"]?["arguments"]?["content"]?.stringValue == Self.clientContent)
            let status = try #require(text(replies[5]))
            #expect(status.contains("primary:   mempalace\nsecondary: mootx01\nbackends:  mootx01, mempalace\n"))
            #expect(status.split(separator: "\n").contains { $0.contains("mootx01.tools/call.mirror:") && $0.hasSuffix("n=1") })
            #expect(status.contains("secondary write failures (non-fatal): 0"))
            #expect(await stats.snapshot().secondaryFailureCount == 0)
        } catch {
            await mootTransport.stop()
            await memTransport.stop()
            throw error
        }
        await mootTransport.stop()
        await memTransport.stop()
    }

    // MARK: - mootText secondary (mootx01): G1, G2
    //
    // The primary is MemPalace, so the client writes with `mempalace_add_drawer`. The bridge
    // mirrors to mootx01 as `moot_file_memory`.

    /// G1: a mootText secondary replies `filed memory <UUID>`. The mirror is confirmed.
    @Test("g1_moot_text_filed_memory_confirms")
    func g1MootTextFiledMemoryConfirms() async throws {
        let reply = try Self.textReply("filed memory 0f8fad5b-d9cb-469f-a165-70867728950e")
        let o = try await Self.mirroredWrite(label: "g1_moot_text_filed_memory_confirms",
                                             primary: Self.mempalace(idKey: "drawer_id"),
                                             secondary: Self.mootx01(),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "moot_file_memory")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertConfirmed(o)
    }

    /// G2: a mootText secondary replies with text that is not `filed memory <UUID>`. The
    /// mirror is refused.
    @Test("g2_moot_text_other_text_fails")
    func g2MootTextOtherTextFails() async throws {
        let reply = try Self.textReply("subject is required")
        let o = try await Self.mirroredWrite(label: "g2_moot_text_other_text_fails",
                                             primary: Self.mempalace(idKey: "drawer_id"),
                                             secondary: Self.mootx01(),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "moot_file_memory")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertRefused(o)
    }

    /// G2: a mootText secondary replies with no text item, here an image alone. The mirror is
    /// refused.
    @Test("g2_moot_text_no_text_item_fails")
    func g2MootTextNoTextItemFails() async throws {
        let reply = try Self.replyLine(content: [["type": "image", "data": "x"]])
        let o = try await Self.mirroredWrite(label: "g2_moot_text_no_text_item_fails",
                                             primary: Self.mempalace(idKey: "drawer_id"),
                                             secondary: Self.mootx01(),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "moot_file_memory")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertRefused(o)
    }

    // MARK: - jsonObjects secondary (MemPalace): G3, G4
    //
    // The primary is mootx01, so the client writes with `moot_file_memory`. The bridge
    // mirrors to MemPalace as `mempalace_add_drawer`.

    /// G3: a jsonObjects secondary with `idKey` replies with a `drawer_id`. The mirror is
    /// confirmed.
    @Test("g3_json_objects_id_key_success_confirms")
    func g3JSONObjectsIdKeySuccessConfirms() async throws {
        let reply = try Self.textReply(#"{"success":true,"drawer_id":"x"}"#)
        let o = try await Self.mirroredWrite(label: "g3_json_objects_id_key_success_confirms",
                                             primary: Self.mootx01(),
                                             secondary: Self.mempalace(idKey: "drawer_id"),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "mempalace_add_drawer")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertConfirmed(o)
    }

    /// G3: a failure object with no `drawer_id` is a JSON object, but it is refused.
    @Test("g3_json_objects_success_false_fails")
    func g3JSONObjectsSuccessFalseFails() async throws {
        let reply = try Self.textReply(#"{"success":false,"error":"e"}"#)
        let o = try await Self.mirroredWrite(label: "g3_json_objects_success_false_fails",
                                             primary: Self.mootx01(),
                                             secondary: Self.mempalace(idKey: "drawer_id"),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "mempalace_add_drawer")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertRefused(o)
    }

    /// G3: MemPalace's "no palace" failure carries no `drawer_id`. The mirror is refused.
    @Test("g3_json_objects_no_palace_fails")
    func g3JSONObjectsNoPalaceFails() async throws {
        let reply = try Self.textReply(#"{"error":"No palace found"}"#)
        let o = try await Self.mirroredWrite(label: "g3_json_objects_no_palace_fails",
                                             primary: Self.mootx01(),
                                             secondary: Self.mempalace(idKey: "drawer_id"),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "mempalace_add_drawer")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertRefused(o)
    }

    /// G3: text that does not parse as JSON is refused.
    @Test("g3_json_objects_non_json_fails")
    func g3JSONObjectsNonJSONFails() async throws {
        let reply = try Self.textReply("not json")
        let o = try await Self.mirroredWrite(label: "g3_json_objects_non_json_fails",
                                             primary: Self.mootx01(),
                                             secondary: Self.mempalace(idKey: "drawer_id"),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "mempalace_add_drawer")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertRefused(o)
    }

    /// G4: a jsonObjects secondary with no `idKey` confirms any JSON object by parsing alone.
    @Test("g4_json_objects_without_id_key_confirms")
    func g4JSONObjectsWithoutIdKeyConfirms() async throws {
        let reply = try Self.textReply(#"{"anything":1}"#)
        let o = try await Self.mirroredWrite(label: "g4_json_objects_without_id_key_confirms",
                                             primary: Self.mootx01(),
                                             secondary: Self.mempalace(idKey: nil),
                                             secondaryReply: reply)
        Self.assertMirrorSent(o, expectedTool: "mempalace_add_drawer")
        Self.assertClientReplyIsPrimaryReply(o)
        Self.assertConfirmed(o)
    }
}
