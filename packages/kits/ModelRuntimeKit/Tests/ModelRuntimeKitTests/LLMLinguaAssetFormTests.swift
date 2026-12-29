#if (os(macOS) || os(iOS)) && canImport(CoreAI)
import Foundation
import Testing
import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

extension LLMLinguaCoreAIBackendTests {
    @Test func precisionSelectsTheExportForm() {
        #expect(LLMLinguaAssetForm(precision: "w8a16") == .singleGraph)
        #expect(LLMLinguaAssetForm(precision: "fp32") == .singleGraph)
        #expect(LLMLinguaAssetForm(precision: "fp16") == .neuralEngineSplit)
        #expect(LLMLinguaAssetForm(precision: "bf16") == nil)
        #expect(LLMLinguaAssetForm(precision: "") == nil)
    }
}
#endif
