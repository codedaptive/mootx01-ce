#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
@testable import FactExtractionKitProviders
import CorpusKitProviders
import Foundation
import ModelRuntimeKit
import MootProductIdentity
import Testing
@testable import MootFactExtractorActivation

func productFactory(_ slot: ProcessModelRuntime.MootAIChildSlot) -> ProcessModelRuntime.ProductNativeFactory {
    ProcessModelRuntime.ProductNativeFactory(tiny: ProcessModelRuntime.tinyFactory(mootai: slot), mootai: slot)
}

/// Placeholder packages of the three Core AI loads besides the Arctic selector,
/// under `root`: the FDC GLiClass classifier, LLMLingua's fp16 export and its
/// w8a16 export, each with its measured-peak receipt (the Arctic selector's
/// fixture is `ArcticPackageFixture`).
func otherCoreAIDescriptors(in root: URL) throws -> (fdc: ModelPackageDescriptor,
    linguaFP16: ModelPackageDescriptor, linguaW8A16: ModelPackageDescriptor) {
    func asset(_ name: String) throws -> URL {
        let url = root.appendingPathComponent(name)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        try Data("placeholder \(name)".utf8).write(to: url.appendingPathComponent("weights.bin"))
        try Data(#"{"schema_version":1,"measured_peak_bytes":300000000}"#.utf8)
            .write(to: try #require(ModelPackageReceipt.url(beside: url)))
        return url
    }
    try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    let tokenizer = root.appendingPathComponent("tokenizer.json")
    try Data("{}".utf8).write(to: tokenizer)
    let budget = root.appendingPathComponent("cl100k_base.tiktoken")
    try Data("a 0\n".utf8).write(to: budget)
    return (try ProcessModelRuntime.classifierDescriptor(modelURL: try asset("gliclass-edge-fp32.aimodel"),
                                                         tokenizerURL: tokenizer, checkpointRevision: "v1"),
            try ProcessModelRuntime.llmlinguaDescriptor(modelURL: try asset("mbert-ne-fp16.aimodel"), tokenizerURL: tokenizer,
                budgetTokenizerURL: budget, checkpointRevision: "v1", profile: .mbert, precision: "fp16"),
            try ProcessModelRuntime.llmlinguaDescriptor(modelURL: try asset("mbert-w8a16.aimodel"), tokenizerURL: tokenizer,
                budgetTokenizerURL: budget, checkpointRevision: "v1", profile: .mbert, precision: "w8a16"))
}
#endif
