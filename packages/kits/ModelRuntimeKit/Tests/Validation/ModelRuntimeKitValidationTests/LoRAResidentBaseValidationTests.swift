#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
@testable import ModelRuntimeKitProviders
import ModelRuntimeKitTestSupport
import Testing

@Suite("LoRA resident base validation", .serialized,
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_LORA_COREAI_BASE_DIR"] != nil))
struct LoRAResidentBaseValidationTests {
    private struct NoBackendFactory: ModelRuntimeBackendFactory {
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
            throw RuntimeFailure.unavailableBackend
        }
    }

    private static func tensor(_ name: String, _ descriptor: InferenceValue.Descriptor?) throws -> ResidentDescriptorEvidence.Tensor {
        guard case .ndArray(let array)? = descriptor else { throw RuntimeFailure.unavailableBackend }
        let scalar = array.scalarType == .float16 ? ResidentDescriptorCheck.float16 : String(describing: array.scalarType)
        return ResidentDescriptorEvidence.Tensor(name: name, scalarType: scalar,
            shape: array.shape, rank: array.rank, hasDynamicShape: array.hasDynamicShape)
    }

    private static func loadBase(directory: URL, asset: String, environment: [String: String], preferring unit: ModelComputeUnit)
        async throws -> (CoreAIResidentBase, String, String, String, String) {
        let prefill = environment["MOOT_LORA_COREAI_PREFILL_FUNCTION"] ?? "prefill_b"
        let decode = environment["MOOT_LORA_COREAI_DECODE_FUNCTION"] ?? "decode_b"
        let extend = environment["MOOT_LORA_COREAI_EXTEND_FUNCTION"] ?? "extend_b"
        let cache = LoRAAdapterCache(base: try LoRABaseManifest.read(directory: directory),
            manager: ModelRuntimeManager(limitBytes: .max, hostPolicy: .inline, factory: NoBackendFactory()),
            locate: { _ in nil })
        let tokenInput = environment["MOOT_LORA_COREAI_TOKEN_INPUT"] ?? "input_ids"
        let base = try await CoreAIResidentBase.load(directory: directory, asset: asset,
            prefill: prefill, decode: decode, extend: extend == "none" ? nil : extend,
            tokenInput: tokenInput, cache: cache, preferring: unit)
        return (base, prefill, decode, extend, tokenInput)
    }

    @Test("Resident base compile ahead: measure entry and placement on the chosen accelerator (neural-engine by default, gpu by MOOT_LORA_COREAI_COMPILE_UNIT); threshold inPlace and exact unit; source ADR 0321, MODELRUNTIMEKIT_SPEC resident base")
    func compileAheadPlacesOnChosenAccelerator() async throws {
        let environment = ProcessInfo.processInfo.environment
        let directory = URL(fileURLWithPath: try #require(environment["MOOT_LORA_COREAI_BASE_DIR"]), isDirectory: true)
        let asset = try #require(environment["MOOT_LORA_COREAI_BASE_ASSET"])
        let rawUnit = environment["MOOT_LORA_COREAI_COMPILE_UNIT"] ?? "neural-engine"
        let unit = try #require(ModelComputeUnit(rawValue: rawUnit), "Unknown MOOT_LORA_COREAI_COMPILE_UNIT: \(rawUnit)")
        try #require(unit != .cpu, "MOOT_LORA_COREAI_COMPILE_UNIT must be neural-engine or gpu")
        let assetURL = directory.appendingPathComponent(asset)
        let hash = try CoreAICompiledCache.entryName(hashFile: assetURL.appendingPathComponent("main.hash")) ?? "unreadable"
        print("resident compile ahead: bundle=\(Bundle.main.bundleIdentifier ?? "nil") os=\(CoreAICompiledCache.currentOSVersion) "
            + "folder=\(CoreAICompiledCache.cacheFolderName()) hash=\(hash) unit=\(unit.rawValue)")
        let compiles = await ModelCompileAhead.compile(model: asset, units: [unit], announce: { _, _ in }) { _ in
            _ = try await Self.loadBase(directory: directory, asset: asset, environment: environment, preferring: unit)
        }
        try #require(compiles == [ModelUnitCompile(model: asset, unit: unit, outcome: .compiled)] ||
            compiles == [ModelUnitCompile(model: asset, unit: unit, outcome: .alreadyCompiled)],
            "measure compile results \(compiles); threshold one \(rawUnit) compiled or alreadyCompiled; source ADR 0321")
        try #require(CoreAIModelLoad.unitEntry(unit, asset: assetURL, cacheRoot: CoreAICompiledCache.defaultRoot) == .inPlace,
            "measure compiled \(rawUnit) entry; threshold inPlace; source ADR 0321")
        _ = try await Self.loadBase(directory: directory, asset: asset, environment: environment, preferring: unit)
        let placement = ModelPlacements.shared.all().last { $0.model == asset }
        try #require(placement?.unit == unit && placement?.requestedUnit == unit,
            "measure placement; threshold \(rawUnit) exact; source ADR 0321 / MODELRUNTIMEKIT_SPEC resident base")
    }

    @Test func loadInstalledBase() async throws {
        let environment = ProcessInfo.processInfo.environment
        let directory = URL(fileURLWithPath: try #require(environment["MOOT_LORA_COREAI_BASE_DIR"]), isDirectory: true)
        let asset = try #require(environment["MOOT_LORA_COREAI_BASE_ASSET"])
        guard let installed = try InstalledModelPackage.read(directory: directory) else {
            Issue.record("An installed base with model-package.json is required")
            return
        }
        let pins = installed.files(under: asset)
        guard !pins.isEmpty else {
            Issue.record("No files pinned for \(asset) in model-package.json")
            return
        }
        let (base, prefill, decode, extend, tokenInput) = try await Self.loadBase(
            directory: directory, asset: asset, environment: environment, preferring: .neuralEngine)
        let peak = try PeakMemory.bytes(.ruMaxrss)
        let record = base.loadRecord
        let shapes = try ResidentDescriptorCheck.Expected.read(environment: environment)
        var expected: [(ResidentBaseStep, String)] = [(.prefill, prefill), (.decode, decode)]
        if extend != "none" { expected.append((.extend, extend)) }
        let key = ResidentStepLayout.stateNames[0]
        let value = ResidentStepLayout.stateNames[1]
        let functions = try expected.map { step, name in
            let descriptor = try #require(base.descriptor(for: step))
            return try ResidentDescriptorEvidence.Function(step: step.rawValue, function: name,
                tokenInput: Self.tensor(tokenInput, descriptor.inputDescriptor(of: tokenInput)),
                cacheK: Self.tensor(key, descriptor.stateDescriptor(of: key)),
                cacheV: Self.tensor(value, descriptor.stateDescriptor(of: value)))
        }
        let evidence = ResidentDescriptorEvidence(port: "swift", runID: record.runID.uuidString.lowercased(),
            functions: functions)
        _ = try ValidationReceipt.write(evidence.json, to: ValidationReceipt.destination(environment: environment,
            temporaryDirectory: FileManager.default.temporaryDirectory, defaultName: "moot-resident-base-descriptors-swift.json",
            variable: "MOOT_LORA_DESCRIPTOR_EVIDENCE_PATH"), outside: directory)
        let failures = ResidentDescriptorCheck.failures(evidence, expected: shapes)
        for failure in failures { Issue.record(Comment(rawValue: failure.description)) }
        try #require(failures.isEmpty)

        try #require(record.assets.count == expected.count)
        for (entry, (step, name)) in zip(record.assets, expected) {
            try #require(entry.path == asset)
            try #require(entry.files == pins)
            try #require(entry.step == step)
            try #require(entry.function == name)
        }
        let data = try Data(contentsOf: directory.appendingPathComponent(LoRABaseManifest.fileName))
        let manifest = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        let inputs = try #require(manifest["adapter_inputs"] as? [[String: Any]])
        try #require(inputs.allSatisfy { $0["dtype"] as? String == LoRAInputSpec.float16 })
        if let cache = shapes.cache {
            try #require(cache.count == 5 && record.kvMax == cache[3],
                "kv_max: measure cache dim 3; threshold \(cache) dim 3 from \(ResidentDescriptorCheck.Expected.cacheVariable); source aimodel export requirement and MODELRUNTIMEKIT_INTERFACE resident step layout")
        }
        if let token = shapes.prefillToken {
            try #require(record.prefillInputLength == token.last,
                "prefill_input_length: measure prefill token last dim; threshold \(token) from \(ResidentDescriptorCheck.Expected.prefillTokenVariable); source aimodel export requirement")
        }
        try #require(record.advertisedMaximumInput == 2048)
        try #require(record.boundAdapterInputCount == inputs.count)
        try #require(record.boundAdapter == "zero")

        let receipt = try ResidentBaseLoadReceipt.record(port: "swift", loadRecord: record, adapterInputs: inputs.count,
            checkpointSHA256: base.baseManifest.checkpointSHA256, peakBytes: peak, peakMethod: .ruMaxrss)
        _ = try ValidationReceipt.write(receipt, defaultName: "moot-resident-base-load-swift.json", outside: directory)
    }
}
#endif
