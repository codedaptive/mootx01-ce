import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA base charge")
struct LoRABaseChargeTests {
    @Test("the charge is the larger of the measured peak and the installed bytes", arguments: [
        (nil, nil, 0), (50, nil, 50), (nil, [60, 40], 100), (50, [60, 40], 100), (500, [60, 40], 500),
        (nil, [Int64.max, 1], Int64.max),
    ] as [(Int64?, [Int64]?, Int64)])
    func charge(peak: Int64?, files: [Int64]?, expected: Int64) throws {
        let installed = try files.map { sizes in
            try InstalledModelPackage(
                id: "base", kind: "extractor", runtime: "coreai", archiveSHA256: LoRAFixtureWriter.checkpoint,
                weightsID: "base@\(LoRAFixtureWriter.checkpoint)",
                files: sizes.enumerated().map {
                    InstalledModelPackage.File(path: "f\($0.offset)", sha256: LoRAFixtureWriter.checkpoint, bytes: $0.element)
                })
        }
        #expect(LoRABaseCharge.bytes(measuredPeakBytes: peak, installed: installed) == expected)
    }
}
