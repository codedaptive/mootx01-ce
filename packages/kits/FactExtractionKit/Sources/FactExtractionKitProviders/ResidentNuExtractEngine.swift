#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders

final class ResidentNuExtractEngine<Base: ResidentBase, Loader: TemplateAdapterLoader>: @unchecked Sendable
where Base.StepInputs == [String: NDArray], Base.StepStates == [String: NDArray], Base.StepOutputs: ResidentStepLogits {
    private let gate = CoreAIExecutionGate()
    private let steps: ResidentTinySteps<Base>
    private let encode: @Sendable (String) -> [Int32]
    private let decode: @Sendable ([Int32]) -> String
    private let stopIDs: Set<Int32>
    private let maximumNewTokens: Int
    private let table: TemplateAdapterTable
    private let loader: Loader
    private var decoder: TinyGreedyDecoder

    init(base: Base, encode: @escaping @Sendable (String) -> [Int32], decode: @escaping @Sendable ([Int32]) -> String,
         stopIDs: Set<Int32>, maximumNewTokens: Int, table: TemplateAdapterTable, loader: Loader,
         reusesPrefix: Bool = true) {
        steps = ResidentTinySteps(base: base)
        self.encode = encode
        self.decode = decode
        self.stopIDs = stopIDs
        self.maximumNewTokens = maximumNewTokens
        self.table = table
        self.loader = loader
        decoder = TinyGreedyDecoder(reusesPrefix: reusesPrefix)
    }

    func generate(_ prompt: String, template: String, budget: FactWorkBudget? = nil) async throws -> String {
        switch await chooseTemplateAdapter(template: template, table: table, loader: loader) {
        case .unavailable(let reason): throw FactExtractionError.unavailable(reason)
        case .serveBase: return try await generateZero(prompt, budget: budget)
        case .serve(let id): return try await generate(prompt, adapter: .named, adapterID: id, budget: budget)
        }
    }

    func generateZero(_ prompt: String, budget: FactWorkBudget? = nil) async throws -> String {
        try await generate(prompt, adapter: .zero, adapterID: "zero", budget: budget)
    }

    private func generate(_ prompt: String, adapter: ResidentAdapterChoice, adapterID: String,
                          budget: FactWorkBudget?) async throws -> String {
        await gate.acquire()
        defer {
            if steps.stepFailed {
                decoder = TinyGreedyDecoder(reusesPrefix: decoder.reusesPrefix)
                steps.resetStepFailure()
            }
            gate.release()
        }
        if let previous = steps.request, (steps.adapter, previous.adapterID) != (adapter, adapterID) {
            decoder = TinyGreedyDecoder(reusesPrefix: decoder.reusesPrefix)
        }
        steps.adapter = adapter
        steps.request = LoRAAdapterBoundRequest(requestID: UUID(), adapterID: adapterID,
            renderedInput: Data(prompt.utf8), maximumOutputTokens: maximumNewTokens,
            deadline: budget?.deadlineUnixMilliseconds.map { Date(timeIntervalSince1970: Double($0) / 1000) } ?? .distantFuture)
        return try await tinyGenerate(encoded: encode(prompt), budget: budget, capacity: steps.capacity,
            prefillTokens: steps.prefillTokens, maximumNewTokens: maximumNewTokens, stopIDs: stopIDs,
            decoder: decoder, steps: steps, decode: decode)
    }
}
#endif
