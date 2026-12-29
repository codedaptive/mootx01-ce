@testable import FactExtractionKitProviders
import Foundation
import Testing

/// Each shipped Core AI judge manifest's start_chip reads as gpu (S-644).
/// Inputs are the package folders named by the two environment variables. A manifest without
/// start_chip reads as neural_engine and fails. A case whose variable is unset or empty passes without checking.
@Suite struct ShippedJudgeStartChipIntegrationTests {
    @Test(arguments: ["MOOT_CROSS_ENCODER_JUDGE_V23_COREAI", "MOOT_CROSS_ENCODER_JUDGE_V30_COREAI"])
    func shippedManifestPrefersGPU(env: String) throws {
        guard let path = ProcessInfo.processInfo.environment[env], !path.isEmpty else { return }
        let manifest = URL(fileURLWithPath: path).appendingPathComponent(FactJudgePackage.manifestName)
        let bytes = try Data(contentsOf: manifest)
        #expect(try FactJudgeStartChip.preferredUnit(manifest: bytes) == .gpu, "\(env)")
    }
}
