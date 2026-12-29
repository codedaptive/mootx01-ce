import Darwin
import Foundation
import Testing
@testable import moot_bridge

// BridgeUnitTests.swift — pure-logic tests for the bridge's classify, translate, and
// config layers. They are deterministic and fast. Tests that start a backend run
// a /bin/sh stub that the test writes itself, with no installed MCP server dependency.

// MARK: - Config

@Suite("BridgeConfig decode")
struct BridgeConfigTests {

    /// A minimal two-backend config decodes, and `primary` resolves to a real
    /// backend name.
    @Test func minimalConfigDecodes() throws {
        let json = """
        {
          "backendA": {
            "name": "mempalace",
            "command": "mempalace-mcp --palace /tmp/x",
            "verbMap": {
              "write": "mempalace_add_drawer",
              "query": "mempalace_search",
              "constantArgs": { "wing": "scratch", "room": "notes" },
              "resultFormat": { "kind": "jsonObjects", "contentKey": "text" }
            }
          },
          "backendB": {
            "name": "mootx01",
            "command": "mootx01 serve",
            "verbMap": {
              "write": "moot_file_memory",
              "query": "moot_memory_search",
              "constantArgs": { "wing": "scratch", "location": "notes" },
              "resultFormat": { "kind": "mootText" }
            }
          },
          "primary": "mempalace"
        }
        """
        let config = try JSONDecoder().decode(BridgeConfig.self, from: Data(json.utf8))
        #expect(config.backendA.name == "mempalace")
        #expect(config.backendB.name == "mootx01")
        #expect(config.primary == "mempalace")
        #expect(config.backendA.verbMap.write == "mempalace_add_drawer")
        #expect(config.backendA.verbMap.constantArgs["wing"] == "scratch")
        #expect(config.backendB.verbMap.write == "moot_file_memory")
        #expect(config.backendB.verbMap.constantArgs["wing"] == "scratch")
        #expect(config.backendB.verbMap.constantArgs["location"] == "notes")
    }

    /// A `primary` that names no configured backend fails fast at load.
    @Test func unknownPrimaryRejected() throws {
        let json = """
        {
          "backendA": { "name": "a", "command": "x", "verbMap": { "write": "w", "query": "q" } },
          "backendB": { "name": "b", "command": "y", "verbMap": { "write": "w", "query": "q" } },
          "primary": "c"
        }
        """
        #expect(throws: ConfigError.self) {
            _ = try JSONDecoder().decode(BridgeConfig.self, from: Data(json.utf8))
        }
    }

    /// A missing required verb surfaces as ConfigError.missingField, not a raw
    /// DecodingError.
    @Test func missingWriteVerbRejected() throws {
        let json = """
        {
          "backendA": { "name": "a", "command": "x", "verbMap": { "query": "q" } },
          "backendB": { "name": "b", "command": "y", "verbMap": { "write": "w", "query": "q" } },
          "primary": "a"
        }
        """
        #expect(throws: ConfigError.self) {
            _ = try JSONDecoder().decode(BridgeConfig.self, from: Data(json.utf8))
        }
    }
}

// MARK: - Classify

@Suite("BridgeServer.classifyCall")
struct ClassifyTests {
    private let verbMap = VerbMap(write: "moot_file_memory", query: "moot_memory_search")

    @Test func writeToolClassifiesWrite() {
        #expect(BridgeServer.classifyCall(toolName: "moot_file_memory", verbMap: verbMap) == .write)
    }

    @Test func queryToolClassifiesQuery() {
        #expect(BridgeServer.classifyCall(toolName: "moot_memory_search", verbMap: verbMap) == .query)
    }

    /// An unrelated tool name is unclassifiable (nil) — it is served from the
    /// primary alone and never fanned out to the secondary.
    @Test func unknownToolIsUnclassifiable() {
        #expect(BridgeServer.classifyCall(toolName: "moot_lens_drift", verbMap: verbMap) == nil)
    }
}

// MARK: - Translate

@Suite("BridgeServer.translateCall")
struct TranslateTests {
    // Primary = MemPalace, secondary = mootx01.
    private let mempalace = VerbMap(
        write: "mempalace_add_drawer", query: "mempalace_search",
        contentArg: "content", queryArg: "query",
        constantArgs: ["wing": "scratch", "room": "notes"],
        resultFormat: .jsonObjects(idKey: nil, contentKey: "text"))
    private let mootx01 = VerbMap(
        write: "moot_file_memory", query: "moot_memory_search",
        contentArg: "content", queryArg: "query",
        constantArgs: ["wing": "scratch", "location": "notes"],
        resultFormat: .mootText,
        subjectArg: "subject")

    private func parse(_ s: String) -> JSONValue {
        try! JSONDecoder().decode(JSONValue.self, from: Data(s.utf8))
    }

    /// A MemPalace write translates into a mootx01 write: secondary tool name,
    /// secondary constantArgs (wing + location), content carried over, fresh disjoint id.
    @Test func writeTranslatesToSecondaryTool() throws {
        let clientCall = parse("""
        {"jsonrpc":"2.0","id":42,"method":"tools/call",
         "params":{"name":"mempalace_add_drawer",
                   "arguments":{"wing":"scratch","room":"notes","content":"hello bridge"}}}
        """)
        let data = try #require(BridgeServer.translateCall(
            clientParsed: clientCall, callType: .write,
            primaryVerbMap: mempalace, secondaryVerbMap: mootx01, freshID: 7))
        let out = try JSONDecoder().decode(JSONValue.self, from: data)

        // Fresh, disjoint id — never the client's 42.
        #expect(out["id"] == .number(7))
        #expect(out["params"]?["name"]?.stringValue == "moot_file_memory")
        let argObj = try #require(out["params"]?["arguments"]?.objectValue)
        // Content carried over under the secondary's contentArg.
        #expect(argObj["content"] == .string("hello bridge"))
        // Secondary's constant write-context present: both wing and location.
        #expect(argObj["wing"] == .string("scratch"))
        #expect(argObj["location"] == .string("notes"))
        // mootx01 requires a subject; the bridge derives it from the content.
        #expect(argObj["subject"] == .string("hello bridge"))
        // The primary-only constantArg room is NOT leaked to mootx01.
        #expect(argObj["room"] == nil)
    }

    /// The derived subject is the first non-empty line, trimmed, cut to 120 Unicode
    /// scalars, which never exceeds mootx01's 120-cluster limit; empty content still yields a
    /// subject.
    @Test func derivedSubjectShape() {
        #expect(BridgeServer.derivedSubject(from: "\n  first line  \nsecond") == "first line")
        let long = String(repeating: "x", count: 300)
        #expect(BridgeServer.derivedSubject(from: long).unicodeScalars.count
                == BridgeServer.derivedSubjectLimit)
        #expect(BridgeServer.derivedSubject(from: "   \n") == "memory")
    }

    /// The cut counts Unicode scalars. The receiver counts grapheme clusters, and a cluster
    /// is one or more scalars, so 120 scalars hold at most 120 clusters. "é" as e + U+0301
    /// is one Character and two scalars: an ASCII-only test cannot tell the two rules apart.
    @Test func derivedSubjectCutsOnScalarsNotGraphemes() {
        let combining = String(repeating: "e\u{0301}", count: 300)
        let derived = BridgeServer.derivedSubject(from: combining)
        #expect(derived.unicodeScalars.count == BridgeServer.derivedSubjectLimit)
        // 120 scalars of a two-scalar cluster is 60 clusters — fewer Characters
        // than the limit, which is exactly why the two rules disagree.
        #expect(derived.count == BridgeServer.derivedSubjectLimit / 2)
        // Whatever the bridge emits must satisfy the receiver's 120-cluster check. The scalar
        // bound guarantees it: each cluster is one or more scalars.
        #expect(derived.unicodeScalars.count <= 120)
    }

    /// A subject the client already gave under the secondary's key is carried
    /// through unchanged rather than re-derived.
    @Test func writeCarriesAGivenSubjectThrough() throws {
        let clientCall = parse("""
        {"jsonrpc":"2.0","id":1,"method":"tools/call",
         "params":{"name":"mempalace_add_drawer",
                   "arguments":{"wing":"scratch","room":"notes","content":"body text","subject":"given"}}}
        """)
        let data = try #require(BridgeServer.translateCall(
            clientParsed: clientCall, callType: .write,
            primaryVerbMap: mempalace, secondaryVerbMap: mootx01, freshID: 2))
        let out = try JSONDecoder().decode(JSONValue.self, from: data)
        #expect(out["params"]?["arguments"]?["subject"] == .string("given"))
    }

    /// A mirrored write the secondary refused is a failure, never a completed
    /// mirror: JSON-RPC errors and `isError` tool results both count.
    @Test func failedToolResponsesAreRecognised() {
        #expect(BridgeServer.isFailedToolResponse(Data(#"{"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"x"}}"#.utf8)))
        #expect(BridgeServer.isFailedToolResponse(Data(#"{"jsonrpc":"2.0","id":1,"result":{"isError":true,"content":[]}}"#.utf8)))
        #expect(!BridgeServer.isFailedToolResponse(Data(#"{"jsonrpc":"2.0","id":1,"result":{"isError":false,"content":[]}}"#.utf8)))
        #expect(BridgeServer.isFailedToolResponse(Data("not json".utf8)))
    }

    /// The reverse direction: a mootx01 write translates into a MemPalace write,
    /// injecting MemPalace's two-key constant context (wing + room).
    @Test func writeTranslatesReverseDirection() throws {
        let clientCall = parse("""
        {"jsonrpc":"2.0","id":1,"method":"tools/call",
         "params":{"name":"moot_file_memory",
                   "arguments":{"content":"reverse content","wing":"scratch","location":"notes"}}}
        """)
        let data = try #require(BridgeServer.translateCall(
            clientParsed: clientCall, callType: .write,
            primaryVerbMap: mootx01, secondaryVerbMap: mempalace, freshID: 3))
        let out = try JSONDecoder().decode(JSONValue.self, from: data)
        #expect(out["params"]?["name"]?.stringValue == "mempalace_add_drawer")
        let argObj = try #require(out["params"]?["arguments"]?.objectValue)
        #expect(argObj["content"] == .string("reverse content"))
        #expect(argObj["wing"] == .string("scratch"))
        #expect(argObj["room"] == .string("notes"))
    }

    /// A write with no content cannot be mirrored → nil (caller counts a failure).
    @Test func writeWithoutContentReturnsNil() throws {
        let clientCall = parse("""
        {"jsonrpc":"2.0","id":1,"method":"tools/call",
         "params":{"name":"mempalace_add_drawer","arguments":{"wing":"scratch","room":"notes"}}}
        """)
        #expect(BridgeServer.translateCall(
            clientParsed: clientCall, callType: .write,
            primaryVerbMap: mempalace, secondaryVerbMap: mootx01, freshID: 1) == nil)
    }
}

// MARK: - Bridge tool schemas

@Suite("Bridge tool schemas")
struct ToolSchemaTests {
    @Test func setPrimarySchemaShape() {
        let schema = BridgeServer.bridgeSetPrimaryToolSchema()
        #expect(schema["name"]?.stringValue == "bridge_set_primary")
        let required = schema["inputSchema"]?["required"]?.arrayValue
        #expect(required == [.string("backend")])
    }

    @Test func statusSchemaShape() {
        let schema = BridgeServer.bridgeStatusToolSchema()
        #expect(schema["name"]?.stringValue == "bridge_status")
        #expect(schema["inputSchema"]?["type"]?.stringValue == "object")
    }
}

// MARK: - Stats

@Suite("BridgeStats")
struct BridgeStatsTests {
    @Test func latencyAndFailureAccumulate() async {
        let stats = BridgeStats()
        await stats.recordLatency(0.010, label: "mempalace.tools/call")
        await stats.recordLatency(0.020, label: "mempalace.tools/call")
        await stats.recordLatency(0.005, label: "mootx01.tools/call.mirror")
        await stats.recordSecondaryFailure()
        let snap = await stats.snapshot()
        // Series sorted by label: mempalace.* then mootx01.*
        #expect(snap.series.count == 2)
        #expect(snap.series[0].label == "mempalace.tools/call")
        #expect(snap.series[0].totalCount == 2)
        #expect(abs(snap.series[0].mean - 0.015) < 1e-9)
        #expect(snap.secondaryFailureCount == 1)
    }
}

/// A message written to a backend that closed its stdin is a
/// typed `MCPError`, never a SIGPIPE that would end the bridge (and this test
/// process). The backend closes its stdin at once and lives on.
@Test("a message written to a backend that closed its stdin is a typed error, never SIGPIPE")
func writeToABackendWithNoReaderIsTyped() async throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("bridge closed-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: directory) }
    let script = directory.appendingPathComponent("closed-backend.sh")
    let marker = directory.appendingPathComponent("stdin-closed.marker")
    // The marker establishes that the stub has closed its own stdin, not every read end.
    // The sleeper outlasts the probe window; transport cleanup terminates it.
    try "#!/bin/sh\nexec 0<&-\n: > '\(marker.path)'\nexec sleep 120\n".write(to: script, atomically: true, encoding: .utf8)
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
    let backend = RawMCPBackend(name: "closed", command: "'\(script.path)'")
    try await backend.start()
    defer { Task { await backend.stop() } }
    try await waitForFile(marker)
    // A write to a pipe is refused only once no read end remains open. Right after the stub
    // closes its stdin, a write can still be accepted into the pipe buffer, so the test waits
    // for the refusal itself rather than expecting it from the first write.
    try await awaitWriteRefused(backend)
    await #expect(throws: MCPError.self) {
        _ = try await backend.sendAndReceive(Data(#"{"jsonrpc":"2.0","id":1,"method":"x"}"#.utf8))
    }
}

@Test func stopKillsAndReapsABackendThatIgnoresSIGTERM() async throws {
    let stub = try writeShellStub(named: "ignores-term.sh", body: "trap '' TERM\necho $$\nexec sleep 120")
    defer { try? FileManager.default.removeItem(at: stub.directory) }
    let backend = RawMCPBackend(name: "ignores-term", command: "'\(stub.script.path)'")
    try await backend.start()
    defer { Task { await backend.stop() } }
    let reply = try await backend.sendAndReceive(Data(#"{"jsonrpc":"2.0","id":1,"method":"x"}"#.utf8))
    let pid = try #require(pid_t(String(decoding: reply, as: UTF8.self)))
    defer {
        if kill(pid, 0) == 0 { _ = kill(pid, SIGKILL) }
    }
    await backend.stop()
    #expect(kill(pid, 0) == -1 && errno == ESRCH)
    await backend.stop()
}

/// Writes an executable `/bin/sh` stub into a fresh temporary directory and
/// returns the directory (to remove) and the script path. Callers must quote
/// the path when using it as a backend command.
private func writeShellStub(named name: String, body: String) throws -> (directory: URL, script: URL) {
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent("bridge stub-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    let script = directory.appendingPathComponent(name)
    try "#!/bin/sh\n\(body)\n".write(to: script, atomically: true, encoding: .utf8)
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
    return (directory, script)
}

/// Writes a probe until one is refused with `MCPError`. Fails the test when no write
/// is refused within `timeout` or the byte budget is exhausted.
private func awaitWriteRefused(_ backend: RawMCPBackend, timeout: Duration = childHangBound) async throws {
    let deadline = ContinuousClock.now.advanced(by: timeout)
    // An empty message: sendNotification appends one LF, so each probe writes one byte.
    let message = Data()
    let probeBytes = message.count + 1
    // The accepted bytes stay under 512, PIPE_BUF on macOS, so the pipe can always hold
    // them and no probe write can block, even if another process holds the read end open
    // without reading. At one byte every 100 ms the `timeout` (45 s) ends a wait that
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
            throw MCPError(description: "no write to the closed backend was refused within \(timeout)")
        }
        try await Task.sleep(nanoseconds: 100_000_000)
    }
}

/// Waits until `file` exists. Fails the test when it does not appear within `timeout`.
private func waitForFile(_ file: URL, timeout: Duration = childHangBound) async throws {
    let deadline = ContinuousClock.now.advanced(by: timeout)
    while !FileManager.default.fileExists(atPath: file.path) {
        guard ContinuousClock.now < deadline else {
            throw MCPError(description: "timed out waiting for \(file.path)")
        }
        try await Task.sleep(nanoseconds: 10_000_000)
    }
}

// MARK: - Backend command parsing

/// Vectors V1-V24. Inputs are
/// shell-style commands: separators, quotes, backslash escapes, and NAME=VALUE
/// prefixes. Each test calls `BackendCommand.parse` directly.
@Suite("BackendCommand.parse (vectors V1-V24)")
struct BackendCommandParseTests {

    /// Asserts that `parse(input)` returns exactly `expected`.
    private func expectParse(_ input: String, _ expected: BackendCommand,
                             sourceLocation: SourceLocation = #_sourceLocation) throws {
        let parsed = try BackendCommand.parse(input)
        #expect(parsed == expected, "input: \(input)", sourceLocation: sourceLocation)
    }

    /// Asserts that `parse(input)` throws, and that the error text contains `phrase`.
    private func expectParseError(_ input: String, containing phrase: String,
                                  sourceLocation: SourceLocation = #_sourceLocation) {
        do {
            let parsed = try BackendCommand.parse(input)
            Issue.record("input \(input) should be rejected, parsed as \(parsed)",
                         sourceLocation: sourceLocation)
        } catch {
            #expect(String(describing: error).contains(phrase),
                    "input \(input): error text was \(error)", sourceLocation: sourceLocation)
        }
    }

    @Test("V1: a bare program") func v01BareProgram() throws {
        try expectParse("prog", BackendCommand(environment: [], program: "prog", arguments: []))
    }

    @Test("V2: absolute program with arguments") func v02AbsoluteProgramWithArguments() throws {
        try expectParse("/usr/bin/mootx01 serve --db /tmp/x",
                        BackendCommand(environment: [], program: "/usr/bin/mootx01",
                                       arguments: ["serve", "--db", "/tmp/x"]))
    }

    /// Leading and trailing spaces are ignored, and a run of spaces and a tab
    /// both separate. The tab is written as an escape so the input is visible.
    @Test("V3: leading, trailing and repeated separators are ignored")
    func v03SeparatorsCollapse() throws {
        try expectParse("  prog   a\tb  ",
                        BackendCommand(environment: [], program: "prog", arguments: ["a", "b"]))
    }

    /// The program path contains a space, which the parser keeps inside one word.
    @Test("V4: a double-quoted program path keeps its space")
    func v04QuotedProgramPath() throws {
        try expectParse(#""/Applications/My App/mootx01" serve"#,
                        BackendCommand(environment: [], program: "/Applications/My App/mootx01",
                                       arguments: ["serve"]))
    }

    @Test("V5: single and double quotes group arguments") func v05QuotedArguments() throws {
        try expectParse(#"prog 'a b' "c d""#,
                        BackendCommand(environment: [], program: "prog", arguments: ["a b", "c d"]))
    }

    @Test("V6: outside quotes, backslash escapes a space") func v06BackslashEscapesSpace() throws {
        try expectParse(#"prog a\ b"#,
                        BackendCommand(environment: [], program: "prog", arguments: ["a b"]))
    }

    @Test("V7: inside double quotes, backslash escapes a double quote")
    func v07EscapedDoubleQuote() throws {
        try expectParse(#"prog "say \"hi\"""#,
                        BackendCommand(environment: [], program: "prog", arguments: ["say \"hi\""]))
    }

    @Test("V8: inside single quotes, backslash is literal") func v08SingleQuoteBackslash() throws {
        try expectParse(#"prog 'a\b'"#,
                        BackendCommand(environment: [], program: "prog", arguments: [#"a\b"#]))
    }

    /// Inside double quotes, backslash escapes only `"` `\` `$` and backtick; any
    /// other `\X` keeps both characters, so `\b` survives.
    @Test("V9: inside double quotes, backslash before b is kept") func v09DoubleQuoteBackslash() throws {
        try expectParse(#"prog "a\b""#,
                        BackendCommand(environment: [], program: "prog", arguments: [#"a\b"#]))
    }

    /// `''` and `""` each produce an empty token, so two arguments come back.
    @Test("V10: empty quoted tokens are kept") func v10EmptyQuotedTokens() throws {
        try expectParse(#"prog '' """#,
                        BackendCommand(environment: [], program: "prog", arguments: ["", ""]))
    }

    /// Adjacent quoted and unquoted pieces join into one token.
    @Test("V11: adjacent pieces concatenate") func v11AdjacentPiecesConcatenate() throws {
        try expectParse(#"prog a"b c"d"#,
                        BackendCommand(environment: [], program: "prog", arguments: ["ab cd"]))
    }

    /// Leading NAME=VALUE tokens are environment assignments. A quoted value
    /// with a space is one assignment.
    @Test("V12: leading assignments, one with a quoted value")
    func v12EnvironmentPrefix() throws {
        try expectParse(#"FOO=1 BAR="x y" prog --flag"#,
                        BackendCommand(environment: [EnvironmentAssignment(name: "FOO", value: "1"),
                                                     EnvironmentAssignment(name: "BAR", value: "x y")],
                                       program: "prog", arguments: ["--flag"]))
    }

    /// The first non-assignment token is the program. Every later NAME=VALUE
    /// token is an argument.
    @Test("V13: an assignment after the program is an argument")
    func v13AssignmentAfterProgramIsArgument() throws {
        try expectParse("FOO=1 prog A=2",
                        BackendCommand(environment: [EnvironmentAssignment(name: "FOO", value: "1")],
                                       program: "prog", arguments: ["A=2"]))
    }

    @Test("V14: an empty assignment value is allowed") func v14EmptyAssignmentValue() throws {
        try expectParse("EMPTY= prog",
                        BackendCommand(environment: [EnvironmentAssignment(name: "EMPTY", value: "")],
                                       program: "prog", arguments: []))
    }

    /// Split at the FIRST `=`, so the value keeps its own `=`.
    @Test("V15: the value keeps later equals signs") func v15ValueKeepsEquals() throws {
        try expectParse("K=a=b prog",
                        BackendCommand(environment: [EnvironmentAssignment(name: "K", value: "a=b")],
                                       program: "prog", arguments: []))
    }

    /// A program token that begins with `-` would be read as an option by `env`.
    @Test("V16: a program beginning with - is refused") func v16DashProgramRefused() {
        expectParseError("-i prog", containing: "invalid program name")
    }

    /// `1X` is not an identifier, so `1X=y` is not an assignment. It becomes a
    /// program token that contains `=`, which is refused.
    @Test("V17: a non-identifier name before = makes an invalid program")
    func v17NonIdentifierAssignmentRefused() {
        expectParseError("1X=y prog", containing: "invalid program name")
    }

    @Test("V18: an empty quoted program is refused") func v18EmptyProgramRefused() {
        expectParseError("'' prog", containing: "invalid program name")
    }

    @Test("V19a: an empty command is refused") func v19EmptyCommandRefused() {
        expectParseError("", containing: "empty command")
    }

    @Test("V19b: a whitespace-only command is refused") func v19WhitespaceOnlyCommandRefused() {
        expectParseError("   ", containing: "empty command")
    }

    /// Assignments with no program token leave nothing to run.
    @Test("V20: assignments alone are an empty command") func v20AssignmentsOnlyRefused() {
        expectParseError("FOO=1", containing: "empty command")
    }

    @Test("V21: an unclosed single quote is refused") func v21UnclosedSingleQuote() {
        expectParseError(#"prog 'unterminated"#, containing: "unterminated quote")
    }

    @Test("V22: an unclosed double quote is refused") func v22UnclosedDoubleQuote() {
        expectParseError(#"prog "unterminated"#, containing: "unterminated quote")
    }

    @Test("V23: a trailing backslash is refused") func v23TrailingBackslashRefused() {
        expectParseError(#"prog x\"#, containing: "trailing backslash")
    }

    @Test("V24: a trailing backslash inside an unclosed quote is an unterminated quote")
    func v24TrailingBackslashInsideUnclosedQuote() {
        expectParseError(#"prog "abc\"#, containing: "unterminated quote")
    }
}

// MARK: - Startup handshake is checked

/// `startBackend` must fail when a backend does not complete its `initialize`
/// handshake. Each test runs the real entry point against a stub backend.
@Suite("startBackend initialize handshake")
struct StartupHandshakeTests {
    private let verbMap = VerbMap(write: "stub_write", query: "stub_query",
                                  constantArgs: [:], resultFormat: .mootText)

    /// Runs `startBackend` and returns the thrown error's text, or nil when it
    /// returned a live backend (which is then stopped).
    private func startFailure(_ config: BackendConfig) async -> String? {
        do {
            let backend = try await startBackend(config)
            await backend.transport.stop()
            return nil
        } catch {
            return String(describing: error)
        }
    }

    /// Every shared error vector preserves its original JSON value lexemes through startup.
    @Test("An error reply to initialize fails the start")
    func errorReplyFailsTheStart() async throws {
        let vectors: [(label: String, reply: String, errorJSON: String)] = [
            ("ordinary_unsorted_error", #"{"jsonrpc":"2.0","id":1,"error":{"message":"refused","code":-32600}}"#, #"{"message":"refused","code":-32600}"#),
            ("null", #"{"error":null}"#, #"null"#),
            ("true", #"{"error":true}"#, #"true"#),
            ("false", #"{"error":false}"#, #"false"#),
            ("numeric_lexemes", #"{"error":[-0,1.2300,1E+02,9007199254740993,1e-400]}"#, #"[-0,1.2300,1E+02,9007199254740993,1e-400]"#),
            ("nested_whitespace_duplicates", #"{ "error" : { "z" : [ 1, { "b" : 2, "a" : 3 } ], "a" : 1, "a" : 2 } }"#, #"{"z":[1,{"b":2,"a":3}],"a":1,"a":2}"#),
            ("string_whitespace_and_escapes", #"{"error":" a  b \t \n \r \b \f \/ \" \\ "}"#, #"" a  b \t \n \r \b \f \/ \" \\ ""#),
            ("unicode_lexemes", #"{"error":["é😀","\u00e9\uD83D\uDE00"]}"#, #"["é😀","\u00e9\uD83D\uDE00"]"#),
            ("escaped_error_key", #"{"err\u006fr" : { "z" : 1, "a" : 2 }}"#, #"{"z":1,"a":2}"#),
            ("last_error_key", #"{"error":{"ignored":1},"err\u006fr":null,"result":{}}"#, #"null"#),
            ("error_precedes_result", #"{"error":"kept","result":null}"#, #""kept""#),
            ("result_precedes_error", #"{"result":{},"error":[]}"#, #"[]"#),
            ("nested_error_is_not_selected", #"{"other":{"error":"decoy"},"error":{"error":"inside"}}"#, #"{"error":"inside"}"#),
            ("delimiters_inside_string", #"{"error":"} , ] : \"error\": [ {"}"#, #""} , ] : \"error\": [ {""#),
            ("tabs_outside_strings", #"{\#t"error"\#t:\#t[\#t1,\#t2\#t]\#t}"#, #"[1,2]"#),
        ]
        for vector in vectors {
            // Read initialize first so a closed pipe cannot masquerade as reply rejection.
            let stub = try writeShellStub(named: "refuses-initialize.sh", body: """
            read -r line
            printf '%s\\n' '\(vector.reply)'
            """)
            defer { try? FileManager.default.removeItem(at: stub.directory) }
            let failure = await startFailure(
                BackendConfig(name: "stubB", command: "'\(stub.script.path)'", verbMap: verbMap))
            let text = try #require(failure, "startBackend accepted error vector \(vector.label)")
            #expect(text == "backend stubB initialize failed: error reply: \(vector.errorJSON)",
                    "error vector: \(vector.label)")
        }
    }

    /// The response line is valid JSON but not a JSON object.
    @Test("A non-object reply to initialize fails the start")
    func nonObjectReplyFailsTheStart() async throws {
        let stub = try writeShellStub(named: "non-object-initialize.sh", body: """
        read -r line
        printf '%s\\n' '[1,2,3]'
        """)
        defer { try? FileManager.default.removeItem(at: stub.directory) }
        let failure = await startFailure(
            BackendConfig(name: "stubB", command: "'\(stub.script.path)'", verbMap: verbMap))
        let text = try #require(failure, "startBackend returned a live backend for a non-object reply")
        #expect(text == "backend stubB initialize failed: reply is not a JSON object")
    }

    /// A trailing comma is invalid JSON even when the reply has a `result` member.
    @Test("A trailing-comma initialize reply fails the start")
    func trailingCommaReplyFailsTheStart() async throws {
        let stub = try writeShellStub(named: "trailing-comma-initialize.sh", body: """
        read -r line
        printf '%s\\n' '{"jsonrpc":"2.0","id":1,"result":{},}'
        """)
        defer { try? FileManager.default.removeItem(at: stub.directory) }
        let failure = await startFailure(
            BackendConfig(name: "stubB", command: "'\(stub.script.path)'", verbMap: verbMap))
        let text = try #require(failure, "startBackend returned a live backend for a trailing-comma reply")
        #expect(text == "backend stubB initialize failed: reply is not a JSON object")
    }

    /// The reply is an object with neither a `result` nor an `error` member.
    @Test("A reply with no result member fails the start")
    func replyWithoutResultFailsTheStart() async throws {
        let stub = try writeShellStub(named: "no-result-initialize.sh", body: """
        read -r line
        printf '%s\\n' '{"jsonrpc":"2.0","id":1}'
        """)
        defer { try? FileManager.default.removeItem(at: stub.directory) }
        let failure = await startFailure(
            BackendConfig(name: "stubB", command: "'\(stub.script.path)'", verbMap: verbMap))
        let text = try #require(failure, "startBackend returned a live backend for a reply with no result")
        #expect(text == "backend stubB initialize failed: reply has no result member")
    }

    /// `/usr/bin/true` exits at once without answering. The write fails with
    /// EPIPE or the read reports a closed stream, and both are start failures.
    @Test("A backend that exits without answering fails the start")
    func backendThatExitsWithoutAnsweringFailsTheStart() async throws {
        let failure = await startFailure(
            BackendConfig(name: "silent", command: "/usr/bin/true", verbMap: verbMap))
        let text = try #require(failure, "startBackend returned a live backend that never answered")
        #expect(text.contains("backend silent initialize failed"))
    }

    /// The configured primary occupies backend A and must complete its handshake
    /// before the bridge attempts to start backend B.
    @Test("A primary that exits without answering fails the start")
    func primaryThatExitsWithoutAnsweringFailsTheStart() async throws {
        let stub = try writeShellStub(named: "healthy-secondary.sh", body: """
        read -r line
        printf '%s\\n' '{"jsonrpc":"2.0","id":0,"result":{}}'
        """)
        defer { try? FileManager.default.removeItem(at: stub.directory) }
        let config = BridgeConfig(
            backendA: BackendConfig(name: "stubA", command: "/usr/bin/true", verbMap: verbMap),
            backendB: BackendConfig(name: "stubB", command: "'\(stub.script.path)'", verbMap: verbMap),
            primary: "stubA")
        let configURL = stub.directory.appendingPathComponent("config.json")
        try JSONEncoder().encode(config).write(to: configURL)
        do {
            try await runBridge(["--config", configURL.path])
            Issue.record("runBridge accepted a primary that never answered initialize")
        } catch {
            #expect(String(describing: error).contains("backend stubA initialize failed"))
        }
    }

    /// Control: a well-formed result reply completes the start, proving the
    /// failure tests are not satisfied by a startBackend that always throws.
    @Test("Control: a result reply completes the start")
    func resultReplyCompletesTheStart() async throws {
        let stub = try writeShellStub(named: "good-initialize.sh", body: """
        read -r line
        printf '%s\\n' '{"jsonrpc":"2.0","id":0,"result":{}}'
        """)
        defer { try? FileManager.default.removeItem(at: stub.directory) }
        let failure = await startFailure(
            BackendConfig(name: "good", command: "'\(stub.script.path)'", verbMap: verbMap))
        #expect(failure == nil, "a result reply should complete the start, got \(failure ?? "")")
    }
}

// MARK: - --report-interval parsing

/// `reportIntervalNanoseconds` (reportIntervalNanoseconds.swift) converts the option text. A Double to UInt64
/// conversion traps when the value is out of range, so the range is checked first.
@Suite("--report-interval parsing")
struct ReportIntervalTests {

    @Test("An absent option defaults to 30 seconds")
    func absentOptionDefaultsToThirtySeconds() throws {
        let interval = try reportIntervalNanoseconds(nil)
        #expect(interval == 30_000_000_000)
    }

    @Test("\"1\" is one second") func oneSecond() throws {
        let interval = try reportIntervalNanoseconds("1")
        #expect(interval == 1_000_000_000)
    }

    @Test("\"0.5\" is half a second") func halfSecond() throws {
        let interval = try reportIntervalNanoseconds("0.5")
        #expect(interval == 500_000_000)
    }

    @Test("\"1e-9\" is one nanosecond") func oneNanosecond() throws {
        let interval = try reportIntervalNanoseconds("1e-9")
        #expect(interval == 1)
    }

    /// 1e10 seconds is 1e19 nanoseconds. That fits in a UInt64, whose limit is about
    /// 1.8447e19, so the value is accepted and kept exact.
    @Test("\"1e10\" is accepted and kept exact")
    func largeIntervalIsKeptExact() throws {
        let interval = try reportIntervalNanoseconds("1e10")
        #expect(interval == 10_000_000_000_000_000_000)
    }

    /// Zero, negative, non-finite, unparseable, empty, overflowing, and sub-nanosecond
    /// values are each rejected with an error that names the option. "1e-10" is 0.1
    /// nanoseconds, which truncates to zero.
    @Test("A rejected interval throws an error naming --report-interval",
          arguments: ["0", "-1", "nan", "inf", "-inf", "abc", "", "2e10", "1e-10"])
    func rejectedIntervalNamesTheOption(_ raw: String) {
        do {
            let interval = try reportIntervalNanoseconds(raw)
            Issue.record("--report-interval \"\(raw)\" should be rejected, got \(interval)")
        } catch {
            #expect(String(describing: error).contains("--report-interval"),
                    "error for \"\(raw)\" was \(error)")
        }
    }
}
