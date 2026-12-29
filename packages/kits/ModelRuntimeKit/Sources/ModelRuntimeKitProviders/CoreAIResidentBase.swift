#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

public final class CoreAIResidentBase: ResidentBase {
    public typealias StepInputs = [String: NDArray]
    public typealias StepStates = [String: NDArray]
    public typealias StepOutputs = InferenceFunction.Outputs

    static let excludedUnits: Set<ModelComputeUnit> = [.cpu]

    public let baseManifest: LoRABaseManifest
    public let chargeBytes: Int64
    public let loadRecord: ResidentBaseLoadRecord
    public let stepLayout: ResidentStepLayout
    private let cache: LoRAAdapterCache
    private let model: AIModel
    private let functions: [ResidentBaseStep: InferenceFunction]
    private let gates: [ResidentBaseStep: ResidentStepGate]

    private init(baseManifest: LoRABaseManifest, chargeBytes: Int64, loadRecord: ResidentBaseLoadRecord,
                 stepLayout: ResidentStepLayout, cache: LoRAAdapterCache, model: AIModel,
                 functions: [ResidentBaseStep: InferenceFunction]) {
        self.stepLayout = stepLayout
        self.baseManifest = baseManifest
        self.chargeBytes = chargeBytes
        self.loadRecord = loadRecord
        self.cache = cache
        self.model = model
        self.functions = functions
        self.gates = Dictionary(uniqueKeysWithValues: functions.keys.map { ($0, ResidentStepGate()) })
    }

    public static func load(directory: URL, asset: String, prefill: String, decode: String, extend: String?,
                            tokenInput: String, cache: LoRAAdapterCache,
                            preferring: ModelComputeUnit) async throws -> CoreAIResidentBase {
        let manifest = try LoRABaseManifest.read(directory: directory)
        guard InstalledModelPackage.isPackagePath(asset) else { throw RuntimeFailure.assetMismatch }
        let installed = try InstalledModelPackage.read(directory: directory)
        let url = directory.appendingPathComponent(asset)
        let charge = try LoRABaseCharge.bytes(
            measuredPeakBytes: LoRABaseCharge.rootMeasuredPeak(in: directory),
            installed: installed)
        var steps: [(ResidentBaseStep, String)] = [(.prefill, prefill), (.decode, decode)]
        if let extend { steps.append((.extend, extend)) }
        let (model, functions) = try await openBase(
            url, name: asset, preferring: preferring, opening: { try await AIModel(contentsOf: url, options: $0) }
        ) { model in
            var loaded: [ResidentBaseStep: InferenceFunction] = [:]
            for (step, name) in steps {
                guard let function = try model.loadFunction(named: name) else { throw RuntimeFailure.unavailableBackend }
                loaded[step] = function
            }
            return (model, loaded)
        }
        let pins = installed?.files(under: asset) ?? []
        var graphs: [[LoRAGraphInput]] = []
        let assets = try steps.map { step, name in
            guard let descriptor = functions[step]?.descriptor else { throw RuntimeFailure.unavailableBackend }
            let inputs = descriptor.inputNames.compactMap { input -> LoRAGraphInput? in
                guard case .ndArray(let array)? = descriptor.inputDescriptor(of: input) else { return nil }
                return graphInput(name: input, layout: array)
            }
            try LoRAGraphInputCheck.check(manifest, inputs: inputs, graph: step.rawValue)
            graphs.append(descriptor.stateNames.compactMap { state -> LoRAGraphInput? in
                guard case .ndArray(let array)? = descriptor.stateDescriptor(of: state) else { return nil }
                return graphInput(name: state, layout: array)
            })
            return ResidentBaseAsset(step: step, path: asset, function: name, files: pins)
        }
        func tokenShape(_ function: InferenceFunction) -> [Int] {
            guard case .ndArray(let ids)? = function.descriptor.inputDescriptor(of: tokenInput) else { return [] }
            return ids.shape
        }
        let layout = try ResidentStepLayout.read(manifest, graphs: graphs, requiringPresent: false,
                                                 extendTokenShape: functions[.extend].map(tokenShape))
        let zero = LoRAAdapter.zero(base: manifest)
        let record = try ResidentBaseLoadRecord(
            kvMax: layout.kvMax, prefillInputLength: LoRAPrefillLength.read(inputShape: functions[.prefill].map(tokenShape) ?? []),
            boundAdapterInputCount: bind(zero, base: manifest, inputs: [:]).count, boundAdapter: zero.adapterID,
            advertisedMaximumInput: ResidentBaseLoadRecord.advertisedMaximumInput, assets: assets, runID: UUID())
        return CoreAIResidentBase(baseManifest: manifest, chargeBytes: charge, loadRecord: record,
                                  stepLayout: layout, cache: cache, model: model, functions: functions)
    }

    static func openBase<M, T>(_ url: URL, name: String, preferring preferred: ModelComputeUnit,
                               recordingIn placements: ModelPlacements = .shared,
                               rule: ModelProcessPolicy.EngineRefusalRule = ModelProcessPolicy.engineRefusalRule,
                               gpuFirst: Set<String> = ModelProcessPolicy.gpuFirstModels,
                               startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit,
                               refusedInProcess: @Sendable () -> Bool = { ModelProcessPolicy.engineRefusedInProcess },
                               cacheRoot: URL = CoreAICompiledCache.defaultRoot,
                               opening open: (SpecializationOptions) async throws -> M,
                               loading: (M) async throws -> T) async throws -> T {
        try await CoreAIModelLoad.load([url], name: name, preferring: preferred, recordingIn: placements,
                                       rule: rule, gpuFirst: gpuFirst, startUnit: startUnit,
                                       refusedInProcess: refusedInProcess, cacheRoot: cacheRoot,
                                       excluding: excludedUnits, opening: open, loading: loading)
    }

    static func graphInput(name: String, layout: some CoreAIArrayLayout) -> LoRAGraphInput {
        LoRAGraphInput(name: name, shape: layout.shape, isFloat16: layout.scalarType == .float16)
    }

    public func adapter(for request: LoRAAdapterBoundRequest) async throws -> LoRAAdapter {
        try await cache.adapter(for: request)
    }

    public func descriptor(for step: ResidentBaseStep) -> InferenceFunctionDescriptor? {
        functions[step]?.descriptor
    }

    func run(_ step: ResidentBaseStep, request: LoRAAdapterBoundRequest, adapter choice: ResidentAdapterChoice,
             inputs: StepInputs, states: inout StepStates) async throws -> StepOutputs {
        guard Date() < request.deadline else { throw RuntimeFailure.deadlineExceeded }
        let adapter = try await choice.adapter(for: request, base: baseManifest, cache: cache)
        let feed = try Self.bind(adapter, base: baseManifest, inputs: inputs)
        guard let function = functions[step], let gate = gates[step] else { throw RuntimeFailure.unsupportedPackage }
        let keyName = ResidentStepLayout.stateNames[0]
        let valueName = ResidentStepLayout.stateNames[1]
        guard var key = states.removeValue(forKey: keyName) else { throw RuntimeFailure.inferenceFailed }
        defer { states[keyName] = key }
        guard var value = states.removeValue(forKey: valueName) else { throw RuntimeFailure.inferenceFailed }
        defer { states[valueName] = value }
        var views = InferenceFunction.MutableViews()
        views.insert(&key, for: keyName)
        views.insert(&value, for: valueName)
        await gate.acquire()
        do {
            let outputs = try await function.run(inputs: feed, states: views)
            await gate.release()
            return outputs
        } catch {
            await gate.release()
            throw error
        }
    }

    private static func bind(_ adapter: LoRAAdapter, base: LoRABaseManifest, inputs: StepInputs) throws -> StepInputs {
        var feed = inputs
        for tensor in try LoRAFeed.bind(adapter, base: base, stepInputs: Array(inputs.keys)) {
            feed[tensor.name] = NDArray(scalars: tensor.bits.map(Float16.init(bitPattern:)), shape: tensor.shape)
        }
        return feed
    }
}
#endif
