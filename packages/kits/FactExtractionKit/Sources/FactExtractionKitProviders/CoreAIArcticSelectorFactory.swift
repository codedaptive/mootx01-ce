import Foundation
import CorpusKitProviders
import FactExtractionKit
import ModelRuntimeKit

#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKitProviders

/// Loads an Arctic CoreAI backend: a standalone selector package
/// (`arctic-template-selector-coreai`, `arctic-cls-multihead-v1`) or a finder
/// member (`arctic-finder-member-coreai`, `arctic-finder-member-v1`). The
/// architecture picks the graph form (`ArcticGraphForm`). A standalone
/// package's tokenizer is its `vocab.txt`; a member's is the one tokenizer
/// file its folder holds (`ArcticMemberTokenizer.File`): `vocab.txt`, or the
/// pinned XLM-R `tokenizer.json`, whose graphs must be Float16 hi/lo. A
/// member's id form (Int16 ids or Float16 hi/lo planes) is read per length
/// from each `main_l<L>`'s inputs (`ArcticIDForm`). `computeUnit` is the
/// unit the asset prefers, nil meaning the form's own (`ArcticGraphForm.unit`).
/// The load walks the compute ladder down from it (`CoreAIModelLoad`): a
/// refused unit is recorded and the next one loads. Placement is the load
/// path; a stack sample is the proof.
public struct CoreAIArcticSelectorFactory: ModelRuntimeBackendFactory {
    public let directory: URL
    public let computeUnit: FactComputeUnit?
    public init(directory: URL, computeUnit: FactComputeUnit? = nil) {
        self.directory = directory; self.computeUnit = computeUnit
    }
    public func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        let model = directory.appendingPathComponent("selector.aimodel"), vocab = directory.appendingPathComponent("vocab.txt")
        switch (descriptor.architecture, descriptor.backendABI) {
        case ("arctic-template-selector-coreai", "arctic-cls-multihead-v1"):
            let manifest: ArcticSelectorManifest
            do {
                try descriptor.validateAssetCoverage(roots: [model, vocab, directory.appendingPathComponent("selector_manifest.json"),
                    directory.appendingPathComponent("templates")])
                manifest = try ArcticSelectorManifest(directory: directory)
            } catch let failure as RuntimeFailure {
                throw failure
            } catch {
                throw RuntimeFailure.assetMismatch
            }
            return try await CoreAIArcticSelectorBackend(directory: directory, form: .standalone,
                unit: computeUnit ?? ArcticGraphForm.standalone.unit, headOrder: manifest.headOrder,
                heads: manifest.heads.mapValues(\.labels), temperature: 1, tokenizer: .vocabTxt, vocabID: manifest.templateSHA256,
                sequenceLengths: [512])
        case ("arctic-finder-member-coreai", ArcticMemberManifest.architectureName):
            let manifest: ArcticMemberManifest, file: ArcticMemberTokenizer.File, vocabID: String
            do {
                file = try ArcticMemberTokenizer.File.present(in: directory)
                try descriptor.validateAssetCoverage(roots: [model, directory.appendingPathComponent(file.name),
                    directory.appendingPathComponent(ArcticMemberManifest.fileName)])
                manifest = try ArcticMemberManifest(directory: directory)
                guard let sha256 = descriptor.assets.first(where: { $0.name == file.name })?.sha256 else {
                    throw RuntimeFailure.assetMismatch
                }
                vocabID = sha256
            } catch let failure as RuntimeFailure {
                throw failure
            } catch {
                throw RuntimeFailure.assetMismatch
            }
            return try await CoreAIArcticSelectorBackend(directory: directory, form: .finderMember,
                unit: computeUnit ?? ArcticGraphForm.finderMember.unit, headOrder: ["categories"],
                heads: ["categories": manifest.labels], temperature: manifest.temperature,
                tokenizer: file, vocabID: vocabID, sequenceLengths: manifest.sequenceLengths)
        default: throw RuntimeFailure.unsupportedPackage
        }
    }
}

/// The Arctic CLS graphs for every listed size, in the form `ArcticGraphForm`
/// names, each with its id form (`ArcticIDForm`), one output per head. All
/// functions stay loaded until unload. Spans are tokenized by the package's
/// tokenizer file (`ArcticMemberTokenizer`: `vocab.txt`, or a member's pinned
/// XLM-R `tokenizer.json`) and padded with its pad id. Only
/// `categories` and `variant__*` heads are routing heads; each probability is
/// `sigmoid(logit / temperature)` (temperature 1 for a standalone package,
/// the member manifest's for a finder member).
private actor CoreAIArcticSelectorBackend: ModelRuntimeBackend {
    private var model: AIModel?
    private var functions: [Int: (graph: InferenceFunction, ids: ArcticIDForm)] = [:]
    private let sequenceLengths: [Int]
    private let form: ArcticGraphForm
    private let headOrder: [String]
    private let heads: [String: [String]]
    private let temperature: Double
    private let tokenizer: ArcticMemberTokenizer
    init(directory: URL, form: ArcticGraphForm, unit: FactComputeUnit, headOrder: [String], heads: [String: [String]],
         temperature: Double, tokenizer file: ArcticMemberTokenizer.File, vocabID: String,
         sequenceLengths: [Int]) async throws {
        self.form = form; self.headOrder = headOrder; self.heads = heads; self.temperature = temperature
        self.sequenceLengths = sequenceLengths
        do {
            tokenizer = try ArcticMemberTokenizer(directory: directory, file: file, vocabID: vocabID)
        } catch let failure as RuntimeFailure {
            throw failure
        } catch {
            throw RuntimeFailure.assetMismatch
        }
        let (model, loaded) = try await CoreAIModelLoad.model(
            contentsOf: directory.appendingPathComponent("selector.aimodel"), preferring: unit.modelComputeUnit,
            name: "arctic \(form == .standalone ? "selector" : "finder member") \(directory.lastPathComponent)"
        ) { model in (model, try form.functions(lengths: sequenceLengths, load: { try model.loadFunction(named: $0) })) }
        self.model = model
        functions = try form.graphs(loaded, headOrder: headOrder, tokenizer: file,
                                    outputs: { Array($0.descriptor.outputNames) },
                                    inputs: { CoreAIFunctionDescriber.inputs(of: $0) })
    }
    /// The labels this backend scores, as `head/label` ids in head order.
    private var routingIDs: [String] {
        headOrder.filter { $0 == "categories" || $0.hasPrefix("variant__") }.flatMap { head in heads[head]!.map { head + "/" + $0 } }
    }
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        guard request.labels.map(\.id) == routingIDs else { throw RuntimeFailure.inferenceFailed }
        let tokens = try tokenizer.tokenize(request.text)
        guard let length = ArcticGraphForm.graphLength(tokens: tokens.count, lengths: sequenceLengths)
        else { throw RuntimeFailure.requestLimitExceeded }
        guard let function = functions[length] else { throw RuntimeFailure.inferenceFailed }
        let inputs = try function.ids.inputs(tokens: tokens, padTokenID: tokenizer.padTokenID, length: length)
        await CoreAIExecutionGate.shared.acquire()
        defer { CoreAIExecutionGate.shared.release() }
        var outputs = try await function.graph.run(inputs: inputs)
        var scores: [String: Double] = [:]
        for name in headOrder {
            guard let labels = heads[name], let array = outputs.remove(name)?.ndArray else { throw RuntimeFailure.inferenceFailed }
            let values = try form.logits(array, count: labels.count)
            for index in 0..<values.count {
                let logit = values[index]
                guard logit.isFinite else { throw RuntimeFailure.inferenceFailed }
                if name == "categories" || name.hasPrefix("variant__") {
                    scores[name + "/" + labels[index]] = 1 / (1 + exp(-Double(logit) / temperature))
                }
            }
        }
        let ordered = try request.labels.map { label -> RuntimeScore in
            guard let value = scores[label.id] else { throw RuntimeFailure.inferenceFailed }
            return .init(labelID: label.id, value: value)
        }
        return .init(requestID: request.requestID, scores: ordered, coveredLabels: ordered.count, truncated: false)
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.unsupportedPackage }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample { .init(residentBytes: nil, workerBytes: nil, sampledAt: now) }
    func unload() async { functions.removeAll(); model = nil }
}
#endif
