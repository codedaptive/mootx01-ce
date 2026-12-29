#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

@Suite struct LatticeClassifierRouteTests {
    @Test("The FGZ lattice classifier package routes to the mootai child")
    func latticeClassifierRoutesToTheChild() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("fdc-route-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let fdc = try otherCoreAIDescriptors(in: root).fdc
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let factory = ProcessModelRuntime.ProductNativeFactory(tiny: ProcessModelRuntime.tinyFactory(mootai: slot),
                                                               mootai: slot)
        await #expect(throws: RuntimeFailure.unavailableBackend) { _ = try await factory.load(descriptor: fdc) }
    }
}
#endif
