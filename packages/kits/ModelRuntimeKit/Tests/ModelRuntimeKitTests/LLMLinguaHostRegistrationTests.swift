#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKitProviders

private func descriptor(architecture: String, precision: String) throws -> ModelPackageDescriptor {
    try ModelPackageDescriptor(packageID: "", checkpointRevision: "r", assets: [], tokenizerHash: "",
        architecture: architecture, precision: precision, backendABI: "coreai-llmlingua2-token-scores-v2",
        adapterVersion: "v", supportedTaskKinds: ["token-scoring", "structured-generation"], languages: [],
        inputLimit: 512, outputLimit: 0, installedBytes: 0, estimatedPeakBytes: 1).identified()
}

@Test("the LLMLingua registration matches the fp16 and w8a16 exports of either architecture and nothing else", arguments: [
    ("llmlingua2-mbert-coreai", "fp16", true), ("llmlingua2-xlmr-coreai", "fp16", true),
    ("llmlingua2-mbert-coreai", "w8a16", true), ("llmlingua2-xlmr-coreai", "w8a16", true),
    ("llmlingua2-mbert-coreai", "fp32", false), ("gliclass-coreai", "fp16", false)
])
func llmlinguaRegistrationMatches(architecture: String, precision: String, expected: Bool) throws {
    #expect(LLMLinguaHostRegistration.registration.name == "llmlingua2-coreai")
    #expect(try LLMLinguaHostRegistration.registration.matches(descriptor(architecture: architecture, precision: precision))
        == expected)
}

@Test("the LLMLingua load refuses an unserved precision, and a served one with no assets listed", arguments: [
    ("int4", RuntimeFailure.unsupportedPackage), ("fp16", .assetMismatch), ("w8a16", .assetMismatch)
])
func llmlinguaLoadBackendRefusesBeforeLoading(precision: String, expected: RuntimeFailure) async throws {
    let package = try descriptor(architecture: "llmlingua2-mbert-coreai", precision: precision)
    await #expect(throws: expected) {
        try await LLMLinguaHostRegistration.loadBackend(package)
    }
}
@Test("the LLMLingua factory refuses an invalid identity before checking assets")
func llmlinguaFactoryRefusesInvalidIdentityBeforeAssets() async throws {
    let package = ModelPackageDescriptor(packageID: "invalid", checkpointRevision: "r", assets: [], tokenizerHash: "",
        architecture: "llmlingua2-mbert-coreai", precision: "fp32", backendABI: "coreai-llmlingua2-token-scores-v2",
        adapterVersion: "v", supportedTaskKinds: ["token-scoring", "structured-generation"], languages: [],
        inputLimit: 512, outputLimit: 0, installedBytes: 0, estimatedPeakBytes: 1)
    let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    let factory = LLMLinguaCoreAIBackendFactory(modelURL: root.appendingPathComponent("model"),
                                                 tokenizerURL: root.appendingPathComponent("tokenizer"))
    await #expect(throws: RuntimeFailure.unsupportedPackage) {
        try await factory.load(descriptor: package)
    }
}
#endif
