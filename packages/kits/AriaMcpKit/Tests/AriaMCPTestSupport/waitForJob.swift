import Testing
import AriaMCPWire
import ServingLib
@testable import AriaMCP

/// Poll `moot_vault_job` every 100 ms until `structuredContent.data.status`
/// leaves `"running"` or 10 seconds elapse. Returns the final structured
/// data object. Polling (rather than a fixed sleep) makes tests robust to
/// cold-start ML model loading in `kit.capture` on the first run.
package func waitForJob(id: String, via dispatcher: ToolDispatcher) async throws -> [String: JSONValue] {
    var data: [String: JSONValue] = [:]
    for _ in 0..<100 {
        try await Task.sleep(nanoseconds: 100_000_000)   // 100 ms per poll
        let result = try await dispatcher.dispatch(
            name: "moot_vault_job", arguments: vaultArgs(["job_id": id]))
        data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        if data["status"] != .string("running") { break }
    }
    return data
}
