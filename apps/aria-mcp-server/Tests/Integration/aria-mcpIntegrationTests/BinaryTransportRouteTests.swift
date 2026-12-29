import Foundation
import Testing

@Suite("aria-mcp binary transport route")
struct BinaryTransportRouteTests: BinaryRunning {
    @Test func httpPortServesJSONRPCOverHTTP() async throws {
        let binary = try #require(Self.binaryPath())
        let scratch = try Self.makeScratch()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let port = try Self.freeLoopbackPort()
        let child = try Self.spawnBinary(binary, arguments: ["--in-memory"], scratch: scratch,
                                         extraEnvironment: ["MOOTX01_HTTP_PORT": String(port)])
        defer { child.stop() }
        let initialize = """
        {"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"binary-test","version":"1.0"}}}
        """
        let initializeResponse: (Data, HTTPURLResponse)
        do {
            initializeResponse = try await Self.postJSON(initialize, port: port, child: child)
        } catch {
            #expect(Bool(false), "HTTP initialize failed: \(error.localizedDescription)")
            return
        }
        let (initializeData, initializeHTTP) = initializeResponse
        #expect(initializeHTTP.statusCode == 200)
        let initialized = try #require(JSONSerialization.jsonObject(with: initializeData) as? [String: Any])
        #expect(initialized["id"] as? Int == 1)
        #expect(initialized["result"] != nil)
        #expect(initialized["error"] == nil)
        let (toolsData, toolsHTTP) = try await Self.postJSON(
            "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}", port: port, child: child)
        #expect(toolsHTTP.statusCode == 200)
        let listed = try #require(JSONSerialization.jsonObject(with: toolsData) as? [String: Any])
        #expect(listed["id"] as? Int == 2)
        let result = try #require(listed["result"] as? [String: Any])
        let tools = try #require(result["tools"] as? [[String: Any]])
        let names = tools.compactMap { $0["name"] as? String }
        #expect(names.contains("moot_file_memory"))
        #expect(names.contains("moot_memory_search"))
        #expect(child.process.isRunning)
    }
}
