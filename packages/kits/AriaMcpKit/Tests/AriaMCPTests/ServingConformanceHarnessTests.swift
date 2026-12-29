import Foundation
import Testing
import AriaMCPTestSupport
import ServingLib

@Suite("AMK's server against its serving-conformance-v1 folder")
struct ServingConformanceHarnessTests {
    @Test func everyCaseOfTheFolderMatchesTheServer() async throws {
        let transport = InProcessServingFrameTransport(dispatcher: try await MCPNumberTokenFixture.makeDispatcher())
        let harness = ConformanceHarness(endpoint: try #require(URL(string: "http://127.0.0.1:8765/mcp")), transport: transport)
        let report = try await harness.run(folder: ServingConformanceFolder())
        #expect(report.differing == [])
        #expect(report.casesRun == 16)
    }
}
