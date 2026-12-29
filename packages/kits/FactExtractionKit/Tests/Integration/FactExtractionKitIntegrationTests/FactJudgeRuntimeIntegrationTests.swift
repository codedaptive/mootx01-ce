import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

@Suite struct FactJudgeRuntimeIntegrationTests {
    @Test("an over-limit judge request is refused as requestLimitExceeded")
    func judgeRefusesAnOverLimitRequest() async throws {
        let root = try FactJudgeStageVector.package([:])
        defer { try? FileManager.default.removeItem(at: root) }
        let package = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest())
        let descriptor = try FactJudgeRuntime.descriptor(package: package)
        let registry = FactJudgeBackendRegistry()
        registry.register(package, for: descriptor.packageID)
        let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .inline, factory: JudgeFactory(registry: registry))
        let judge = RuntimeFactJudge(descriptor: descriptor, manager: manager)
        let span = FactJudgeStageVector.spans()[0]
        let candidate = FactJudgeCandidate(template: span.templates[0], variant: nil, fields: [:])
        let spanText = String(repeating: "a", count: FactJudgeRuntime.inputLimit)
        await #expect(throws: FactExtractionError.inferenceFailed("judge model: requestLimitExceeded")) {
            _ = try await judge.score(candidate, spanText: spanText)
        }
    }
}
