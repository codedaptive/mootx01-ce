// StdioServer.swift
import AriaMCPWire
import Foundation
import OSLog
import ServingLib

/// The ARIA_MCP stdio server.
///
/// Transport framing follows the de-facto MCP stdio convention:
/// newline-delimited JSON. One JSON object per line, no Content-Length
/// header, no embedded newlines inside a frame (JSONSerialization
/// produces compact JSON by default). This matches what every MCP
/// host implementation (Claude Desktop, Claude Code, MemPalace's own
/// MCP server) expects on the wire.
///
/// Each outbound frame is written to stdout terminated by a single
/// newline.
public struct StdioServer {

    public let dispatcher: ARIA_MCPDispatcher

    public init(dispatcher: ARIA_MCPDispatcher) {
        self.dispatcher = dispatcher
    }

    /// Frame size cap: if the in-memory buffer grows
    /// beyond `maxFrameBytes` without a newline the peer is writing a
    /// frame that has no valid end; the loop breaks and stdin is abandoned.
    /// Default cap is 4 MiB — large enough for any legitimate MCP payload
    /// (the largest tool argument body accepted by HTTP is also 4 MiB).
    public func run(
        input: FileHandle = .standardInput,
        output: FileHandle = .standardOutput,
        maxFrameBytes: Int = 4 * 1024 * 1024
    ) async {
        var buffer = Data()
        while true {
            let chunk = drainingAutoreleasePool { input.availableData }
            if chunk.isEmpty {
                await handleLine(buffer, output: output)
                return
            }
            buffer.append(chunk)
            while let newlineIndex = buffer.firstIndex(of: 0x0A) {
                let frame = buffer.subdata(in: buffer.startIndex..<newlineIndex)
                buffer.removeSubrange(buffer.startIndex...newlineIndex)
                await handleLine(frame, output: output)
            }
            if buffer.count > maxFrameBytes {
                Logging.stderr.log("aria-mcp stdio: frame size cap exceeded (\(buffer.count) > \(maxFrameBytes)), closing input")
                break
            }
        }
    }

    private func handleLine(_ line: Data, output: FileHandle) async {
        var frame = line
        while frame.last == 0x0D { frame.removeLast() }
        if frame.isEmpty { return }
        await handleFrame(frame, output: output)
    }

    public func handleFrame(
        _ frame: Data,
        output: FileHandle
    ) async {
        guard let response = await dispatchJSONRPC(frame, handler: dispatcher) else {
            return
        }
        write(response, to: output)
    }

    /// Serialize a response and write it to `output` terminated by a
    /// single newline. Errors during serialization are logged to
    /// stderr; we cannot recover them onto the wire because we no
    /// longer have a valid response to send.
    public func write(_ response: JSONRPCResponse, to output: FileHandle) {
        drainingAutoreleasePool {
            do {
                var data = try response.encoded()
                data.append(0x0A)
                try output.write(contentsOf: data)
            } catch {
                Logging.stderr.log("stdout write failed: \(error)")
            }
        }
    }
}
