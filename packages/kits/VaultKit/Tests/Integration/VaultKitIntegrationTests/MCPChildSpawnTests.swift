#if os(macOS)
import Testing
import Foundation
@testable import VaultKit

// The macOS tests that spawn a child process through MCPStdioClient.
@Suite struct MCPChildSpawnTests {}

extension MCPChildSpawnTests {
/// A request written to a server that closed its stdin is a typed
/// `MCPClientError`, never a SIGPIPE that would end this test process: this
/// process surviving the write is the SIGPIPE half of the proof. The test
/// launches `/usr/bin/true` on pipes it creates itself, waits for the child to
/// exit, then closes its own copy of the stdin read end, so neither the child
/// nor this test holds a reader and the next request must fail on write.
@Test("a request written to a server that closed its stdin is a typed error, never SIGPIPE")
func writeToAServerWithNoReaderIsTyped() async throws {
    let client = MCPStdioClient(program: "true")
    let input = Pipe()
    let output = Pipe()
    let stdinReadEnd = input.fileHandleForReading
    let (exits, exitContinuation) = AsyncStream<Void>.makeStream()
    let proc = Process()
    proc.executableURL = URL(fileURLWithPath: "/usr/bin/true")
    proc.terminationHandler = { _ in
        exitContinuation.yield()
        exitContinuation.finish()
    }
    try await client.launch(process: proc, input: input, output: output)

    switch await firstOutcome(within: .seconds(10), { for await _ in exits {} }) {
    case .value:
        break
    case .failed(let error):
        Issue.record("unexpected error waiting for the server to exit: \(error)")
        await client.disconnect()
        return
    case .timedOut:
        Issue.record("the server did not exit before the 10-second deadline")
        await client.disconnect()
        return
    }
    // Foundation may already have closed this end through this handle after the
    // spawn. The throwing close() checks the handle's own closed state, where
    // closeFile() or a raw close(2) could hit a reused descriptor number.
    try? stdinReadEnd.close()

    // Bound the wait if the write is accepted and no response arrives. The
    // deadline cannot interrupt the detached read parked in availableData.
    switch await firstOutcome(within: .seconds(10), { try await client.listTools() }) {
    case .failed(let error as MCPClientError):
        #expect(error.description.contains("write to the MCP server failed"), "unexpected typed error: \(error.description)")
    case .value:
        Issue.record("a server that closed its stdin answered")
    case .failed(let error):
        Issue.record("unexpected error: \(error)")
    case .timedOut:
        Issue.record("listTools did not finish before the 10-second deadline")
    }
    await client.disconnect()
}
}
#endif
