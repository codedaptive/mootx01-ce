#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import LatticeLibProviders
import Testing

/// A missing lattice model fails before the compute ladder records a placement.
@Suite struct LatticeCoreAIModelLoadTests {
    @Test("a missing asset fails at once on no unit")
    func missingAssetFailsAtOnce() async {
        let missing = FileManager.default.temporaryDirectory.appendingPathComponent("absent-\(UUID().uuidString).aimodel")
        let placements = ModelPlacements()
        await #expect(throws: RuntimeFailure.unavailableBackend) {
            _ = try await LatticeCoreAIModelLoad.onLadder(recordingIn: placements)(
                missing, .neuralEngine, LatticeClassifierGraph.loadLabel)
        }
        #expect(placements.all().isEmpty)
    }
}
#endif
