import Foundation
import Testing

/// The judge digest that `ProductNativeFactory.load` hands the mootai child is read
/// through FactExtractionKit's `FactJudgeBackendRegistry.judgeTemplateSHA256(for:)`,
/// not through the judge package's field. The two agree today; the accessor is the
/// one path the registry owns, so a later change to how the registry keys its
/// packages reaches the load site without a second edit.
///
/// The load path runs behind `canImport(CoreAI)` and needs a live child, so this
/// gate reads `ProcessModelRuntime.swift` by path, as `MootAIServeUnloadBoundTests`
/// reads its command. It fails while the load site reads `judge?.templateSHA256`.
@Suite("The judge digest is read through the registry accessor")
struct JudgeDigestAccessorGateTests {
    /// The text of `Sources/MootFactExtractorActivation/ProcessModelRuntime.swift`.
    /// `#filePath` is `apps/mootx01/Tests/<target>/<file>`, so three levels up is `apps/mootx01`.
    private static func runtimeSource() throws -> String {
        let package = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
        return try String(contentsOf: package.appendingPathComponent(
            "Sources/MootFactExtractorActivation/ProcessModelRuntime.swift"), encoding: .utf8)
    }

    /// The load site passes the accessor's answer, keyed by the descriptor being loaded.
    @Test func theLoadSiteReadsTheJudgeDigestThroughTheAccessor() throws {
        let source = try Self.runtimeSource()
        #expect(source.contains("judgeTemplateSHA256: ProcessModelRuntime.judgeBackends.judgeTemplateSHA256(for: descriptor)"))
    }

    /// The judge package's own field is not read at the load site.
    @Test func theLoadSiteDoesNotReadTheJudgePackageField() throws {
        let source = try Self.runtimeSource()
        #expect(!source.contains("judge?.templateSHA256"))
    }
}
