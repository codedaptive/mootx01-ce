import Foundation

// MCPStdioClient.swift — a minimal MCP client over a local stdio server. It
// launches the server, performs the MCP `initialize` handshake, and calls
// `tools/list` and `tools/call`.
//
// Wire protocol: JSON-RPC 2.0, newline-delimited (one JSON object per line), the
// MCP stdio framing. The server is launched via Process() with an explicit
// program, argv array, and env dict, never as a whitespace-split command string.
// Splitting on whitespace breaks palace paths that contain spaces, and env-var
// prefixes joined into one string ("KEY=val cmd --arg") depend on shell
// interpretation: fragile, and a shell-injection surface. The server's stdin
// and stdout use pipes; its stderr goes to the null device.
//
// Concurrency: actor isolation protects state between suspension points, but
// callers must avoid overlapping requests across awaits. The blocking stdout
// read runs on a detached thread and hops the
// result back via a continuation. FileHandle.readabilityHandler is unreliable for
// repeated rapid sequential reads (it can leak the continuation and deadlock). A
// one-shot blocking read per call has no such failure mode and matches this
// request/response cadence.

/// A client bound to one local stdio MCP server. Launch with ``connect()``,
/// then call ``listTools()`` / ``callTool(_:arguments:)``, then
/// ``disconnect()``.
///
/// The server is spawned directly (no shell) with the supplied `program`,
/// `args`, and extra `env` entries. Values are delivered byte-for-byte to the
/// child — no whitespace splitting, no shell interpretation. Its stdin and
/// stdout use pipes; stderr goes to the null device.
public actor MCPStdioClient {

    /// The MCP server binary path or name (resolved via PATH by /usr/bin/env).
    let program: String
    /// Positional arguments to pass to the server (e.g. ["--palace", "/tmp/p"]).
    let args: [String]
    /// Extra environment variables injected into the child process in addition
    /// to the inherited environment. Use this for keys such as
    /// `MEMPALACE_PALACE_PATH` instead of embedding them in a command string.
    let extraEnv: [String: String]

    #if os(macOS)
    var process: Process?
    var inputPipe: Pipe?
    var outputHandle: FileHandle?
    #endif
    var outputBuffer = Data()
    var nextRequestID = 1

    /// - Parameters:
    ///   - program: the MCP server binary (e.g. `"mempalace-mcp"`).
    ///   - args: positional arguments (e.g. `["--palace", "/tmp/p"]`).
    ///   - env: extra environment variables for the child process (e.g.
    ///     `["MEMPALACE_PALACE_PATH": "/tmp/p"]`). Merged over the inherited
    ///     environment; the caller is responsible for not overriding critical
    ///     keys such as `PATH`.
    public init(program: String, args: [String] = [], env: [String: String] = [:]) {
        self.program = program
        self.args = args
        self.extraEnv = env
    }

    /// Launch the server and perform the MCP `initialize` handshake
    /// (protocolVersion 2024-11-05). Must be called before any tool call.
    public func connect() async throws {
        try launch()
        _ = try await sendRequest(method: "initialize", params: [
            "protocolVersion": "2024-11-05",
            "capabilities": [:],
            "clientInfo": ["name": "mootx01-pump", "version": "1.0.0"],
        ])
    }

    /// Terminate the server process. Safe to call more than once.
    public func disconnect() {
        #if os(macOS)
        inputPipe?.fileHandleForWriting.closeFile()
        process?.terminate()
        process = nil
        inputPipe = nil
        outputHandle = nil
        #endif
        outputBuffer.removeAll()
    }

    /// Call `tools/list` and return the raw result JSON (drift detection
    /// parses the `tools` array from it).
    public func listTools() async throws -> Data {
        let result = try await sendRequest(method: "tools/list", params: [:])
        return try JSONSerialization.data(withJSONObject: result)
    }

    /// Call one tool by name with the given arguments. Returns the text
    /// blocks from the MCP `content` array plus the raw result JSON.
    ///
    /// - Parameters:
    ///   - name: the MCP tool name.
    ///   - arguments: the tool arguments as a JSON-object dictionary.
    public func callTool(_ name: String, arguments: [String: Any]) async throws -> MCPCallResult {
        let result = try await sendRequest(method: "tools/call", params: [
            "name": name,
            "arguments": arguments,
        ])
        var textBlocks: [String] = []
        if let object = result as? [String: Any],
           let content = object["content"] as? [[String: Any]] {
            for block in content where (block["type"] as? String) == "text" {
                if let text = block["text"] as? String { textBlocks.append(text) }
            }
        }
        let raw = try JSONSerialization.data(withJSONObject: result)
        return MCPCallResult(textBlocks: textBlocks, rawResultJSON: raw)
    }
}
