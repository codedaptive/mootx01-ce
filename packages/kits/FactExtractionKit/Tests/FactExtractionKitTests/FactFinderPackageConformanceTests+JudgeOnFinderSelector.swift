import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit

extension FactFinderPackageConformanceTests {
    @Test("a judge loads against the library of a finder selector package")
    func aJudgeLoadsAgainstAFinderSelectorLibrary() throws {
        let finders = try Self.package()
        defer { try? FileManager.default.removeItem(at: finders) }
        let library = try SelectorTemplatePackage.installedLibrary(directory: finders)
        let judge = try FactJudgeStageVector.package(["manifest": ["template_sha256": library.digest] as [String: Any]])
        defer { try? FileManager.default.removeItem(at: judge) }
        let package = try FactJudgePackage(directory: judge, templateSHA256: library.digest)
        let descriptor = try FactJudgeRuntime.descriptor(package: package)
        #expect(descriptor.backendABI == "fact-judge-v1")
        #expect(descriptor.estimatedPeakBytes == descriptor.installedBytes)
    }
}
