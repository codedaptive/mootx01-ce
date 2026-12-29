import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

@Suite struct ArcticSelectorFindIntegrationTests {
    @Test func standaloneSelectorFindMapsReserveRefusal() async throws {
        let (root, _, _, _, selector) = try arcticSelectorFixture(conformance: FactFinderPackageIntegrationTests.conformance, limitBytes: 1)
        defer { try? FileManager.default.removeItem(at: root) }
        await #expect(throws: FactExtractionError.unavailable("Arctic selector: resourceDenied")) {
            _ = try await selector.find(text: "hello")
        }
    }
}
