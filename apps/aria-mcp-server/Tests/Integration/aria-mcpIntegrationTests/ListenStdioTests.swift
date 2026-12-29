import AriaMCP
import Foundation
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import Testing
@testable import aria_mcp

struct ListenStdioTests {
    @Test func listenStdio() async throws {
        struct Response: Decodable {
            struct ToolList: Decodable {
                struct Tool: Decodable { let name: String }
                let tools: [Tool]
            }
            let id: Int
            let result: ToolList
        }

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let handle = try EstateHandle(manifest: ManifestValues(
            manifestVersion: "1", schemaVersion: "1", estateUUID: UUID().uuidString,
            estateName: "test", ownerIdentifier: "test", latticeCitation: "test",
            frameworkProfile: "test", frameworkProfileDefinition: "{}",
            zoomWindowLow: 0, zoomWindowHigh: 1, accessPosture: 0,
            provenanceDefaults: 0, activeStorageMode: 0, tablesPresent: "",
            createdAt: now, lastModified: now,
            bitmapLayoutVersion: "1", provenanceBitmapVersion: "1",
            federationGroupID: nil, miningPatternsHash: nil, tinyModelID: nil,
            tinyModelTrainingCorpusSize: nil, operationalBitmapLayouts: nil))
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "ARIA_MCP", version: "0.1.0"),
            tooling: ToolDispatcher(kit: GeniusLocusKit(), handle: handle, serverIdentity: "aria-mcp-server"))
        let input = Pipe()
        let output = Pipe()
        let log = LineRecorder()
        let request = #"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"# + "\n"
        try input.fileHandleForWriting.write(contentsOf: Data(request.utf8))
        try input.fileHandleForWriting.close()

        let reader = output.fileHandleForReading
        let bytes = AsyncStream<Data> { continuation in
            DispatchQueue.global().async {
                continuation.yield(reader.readDataToEndOfFile())
                continuation.finish()
            }
        }
        await AriaMCPMain.listenStdio(
            dispatcher: dispatcher, input: input.fileHandleForReading,
            output: output.fileHandleForWriting, log: log.append)
        try output.fileHandleForWriting.close()
        var iterator = bytes.makeAsyncIterator()
        let data = await iterator.next()
        let response = try JSONDecoder().decode(Response.self, from: #require(data))
        #expect(response.id == 1)
        #expect(response.result.tools.contains { $0.name == "moot_file_memory" })
        #expect(log.snapshot() == [
            "ARIA_MCP ready (\(dispatcher.tools.count) tools, stdio transport)",
            "ARIA_MCP exiting (stdin closed)",
        ])
    }
}
