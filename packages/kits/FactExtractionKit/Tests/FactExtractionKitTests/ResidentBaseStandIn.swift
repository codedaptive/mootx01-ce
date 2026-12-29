#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import FactExtractionKit
@testable import FactExtractionKitProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import ModelRuntimeKitTestSupport

struct ResidentTestLoader: TemplateAdapterLoader {
    let result: TemplateAdapterLoad
    func load(adapterID: String) async -> TemplateAdapterLoad { result }
}

struct ResidentTestOutput: ResidentStepLogits {
    let value: NDArray?
    consuming func logits() throws -> NDArray {
        guard let value else { throw FactExtractionError.inferenceFailed("NuExtract resident step returned no logits") }
        return value
    }
}

final class ResidentBaseStandIn: ResidentBase, @unchecked Sendable {
    struct Call {
        let kind: String
        let request: LoRAAdapterBoundRequest
        let adapter: ResidentAdapterChoice
        let shapes: [String: [Int]]
        let values: [String: [Int32]]
        let state: [Int32]
    }
    let baseManifest: LoRABaseManifest
    let chargeBytes: Int64 = 0
    let loadRecord: ResidentBaseLoadRecord
    let stepLayout: ResidentStepLayout
    var calls: [Call] = []
    var failure: (any Error)?
    var failureKind: String?
    var failOnce = false
    var noLogitsKind: String?
    var cursor = 0

    init(extend: Int? = nil, kvMax: Int = 16) throws {
        baseManifest = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        loadRecord = ResidentBaseLoadRecord(kvMax: kvMax, prefillInputLength: 8, boundAdapterInputCount: 2,
            boundAdapter: "zero", advertisedMaximumInput: 8, assets: [], runID: UUID())
        stepLayout = try ResidentStepLayout(names: ["cache_k"], shape: [1, 1, 1, kvMax, 1], elementType: "float16", extendChunkLength: extend)
    }
    func freshStates() throws -> [String: NDArray] { ["cache_k": NDArray(scalars: [Int32(7)], shape: [1])] }
    func adapter(for request: LoRAAdapterBoundRequest) async throws -> LoRAAdapter { throw LoRARefusal.adapterNotInstalled(adapter: request.adapterID) }
    func prefill(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: [String: NDArray], states: inout [String: NDArray]) async throws -> ResidentTestOutput {
        try record("prefill", request, adapter, inputs, &states)
    }
    func decode(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: [String: NDArray], states: inout [String: NDArray]) async throws -> ResidentTestOutput {
        try record("decode", request, adapter, inputs, &states)
    }
    func extend(_ request: LoRAAdapterBoundRequest, adapter: ResidentAdapterChoice, inputs: [String: NDArray], states: inout [String: NDArray]) async throws -> ResidentTestOutput {
        try record("extend", request, adapter, inputs, &states)
    }
    private func record(_ kind: String, _ request: LoRAAdapterBoundRequest, _ adapter: ResidentAdapterChoice, _ inputs: [String: NDArray],
                        _ states: inout [String: NDArray]) throws -> ResidentTestOutput {
        let values = inputs.mapValues(Self.ints)
        let state = states["cache_k"].map(Self.ints) ?? []
        calls.append(Call(kind: kind, request: request, adapter: adapter, shapes: inputs.mapValues(\.shape), values: values, state: state))
        if let failure, failureKind == nil || failureKind == kind {
            if failOnce { self.failure = nil }
            throw failure
        }
        states["cache_k"] = NDArray(scalars: [Int32(calls.count + 7)], shape: [1])
        if noLogitsKind == kind {
            noLogitsKind = nil
            return ResidentTestOutput(value: nil)
        }
        let id = [1, 2, 3, 2, 4, 5, 6][cursor % 7]
        cursor += 1
        var logits = [Float](repeating: 0, count: 7)
        logits[id] = 1
        return ResidentTestOutput(value: NDArray(scalars: logits, shape: [1, 7]))
    }
    private static func ints(_ array: NDArray) -> [Int32] {
        guard let elements = array.view(as: Int32.self).contiguousElements else { return [] }
        var copied: [Int32] = []
        for index in 0..<elements.count { copied.append(elements[index]) }
        return copied
    }
}

func residentTestEngine(_ base: ResidentBaseStandIn, result: TemplateAdapterLoad = .loaded) throws -> ResidentNuExtractEngine<ResidentBaseStandIn, ResidentTestLoader> {
    let table = try TemplateAdapterTable(rows: [
        TemplateAdapterRow(template: "one", adapterID: "a", pick: .measured),
        TemplateAdapterRow(template: "two", adapterID: "b", pick: .measured),
        TemplateAdapterRow(template: "zero", adapterID: "zero", pick: .measured),
        TemplateAdapterRow(template: "plain", adapterID: nil, pick: .base),
    ])
    return ResidentNuExtractEngine(base: base, encode: { $0.utf8.map { Int32($0) } }, decode: { ids in
        ids.map { ["", "{", "\"", "a", ":", "1", "}"][Int($0)] }.joined()
    }, stopIDs: [], maximumNewTokens: 7, table: table, loader: ResidentTestLoader(result: result))
}
#endif
