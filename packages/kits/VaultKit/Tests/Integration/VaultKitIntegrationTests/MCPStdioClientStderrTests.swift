#if os(macOS)
import Testing
import Foundation
@testable import VaultKit

extension MCPChildSpawnTests {
/// Checks that the server's stderr is the null device. Inherited stderr could
/// instead alias the stdin pipe's read end.
@Test("the MCP server's stderr is the null device")
func childStderrIsTheNullDevice() async throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: directory) }
    let resultPath = directory.appendingPathComponent("stderr").path
    let script = #"read line; if [ /dev/fd/2 -ef /dev/null ]; then r=null; else r=other; fi; printf '%s\n' "$r" > "$1"; echo '{"jsonrpc":"2.0","id":1,"result":{}}'; exec sleep 5"#
    let client = MCPStdioClient(program: "sh", args: ["-c", script, "sh", resultPath])
    defer { Task { await client.disconnect() } }
    switch await firstOutcome(within: .seconds(10), { try await client.connect() }) {
    case .value:
        break
    case .failed(let error):
        Issue.record("unexpected error: \(error)")
        return
    case .timedOut:
        Issue.record("connect did not finish before the 10-second deadline")
        return
    }
    let result = try String(contentsOfFile: resultPath, encoding: .utf8)
    #expect(result.trimmingCharacters(in: .whitespacesAndNewlines) == "null")
}
}
#endif
