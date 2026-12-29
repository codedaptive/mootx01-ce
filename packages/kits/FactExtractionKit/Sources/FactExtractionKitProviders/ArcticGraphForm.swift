import FactExtractionKit
import ModelRuntimeKit
import ModelRuntimeKitProviders

#if os(macOS) && canImport(CoreAI)
import CoreAI

/// The two Arctic Core AI graph forms the product loads.
enum ArcticGraphForm: Equatable {
    /// The standalone selector's float32 graph: `main`, Int32 `input_ids` and
    /// `attention_mask` [1, 512], one float32 output per head at its label
    /// count. The engine refuses float32 and Int32, so it prefers the GPU.
    case standalone
    /// A finder member's fp16 engine graphs: `main_l<L>` for each listed L,
    /// taking Float16 `input_hi`, `input_lo` and `attention_mask` [1, L], or,
    /// for a `vocab.txt` member only, Int16 `input_ids` and Float16
    /// `attention_mask` [1, L], read per length from the graph's inputs
    /// (`ArcticIDForm.member`), with an fp16 `categories` output padded to a
    /// multiple of 32 (`EngineOutput`).
    /// Prefers the Neural Engine.
    case finderMember

    /// The smallest listed graph that fits the tokens, including the member
    /// tokenizer's own start and end specials.
    static func graphLength(tokens: Int, lengths: [Int]) -> Int? {
        lengths.first { $0 >= tokens }
    }

    /// The entrypoint the form exports for `length` positions.
    func entrypoint(length: Int) -> String { self == .standalone ? "main" : "main_l\(length)" }
    /// The unit the form prefers unless the factory names one; the ladder
    /// moves down from it.
    var unit: FactComputeUnit { self == .standalone ? .gpu : .neuralEngine }

    func functions<Graph>(lengths: [Int], load: (String) throws -> Graph?) throws -> [Int: Graph] {
        var functions: [Int: Graph] = [:]
        for length in lengths {
            guard let graph = try load(entrypoint(length: length)) else {
                throw self == .standalone ? RuntimeFailure.unsupportedPackage : RuntimeFailure.assetMismatch
            }
            functions[length] = graph
        }
        return functions
    }

    func graphs<Graph>(_ functions: [Int: Graph], headOrder: [String], tokenizer: ArcticMemberTokenizer.File,
                       outputs: (Graph) -> [String],
                       inputs: (Graph) -> [String: CoreAIValueDescription]) throws -> [Int: (graph: Graph, ids: ArcticIDForm)] {
        var graphs: [Int: (graph: Graph, ids: ArcticIDForm)] = [:]
        for (length, graph) in functions {
            guard Set(headOrder).isSubset(of: Set(outputs(graph))) else { throw RuntimeFailure.assetMismatch }
            graphs[length] = (graph, self == .standalone
                ? try ArcticIDForm.standalone(inputs(graph), length: length)
                : try ArcticIDForm.member(inputs(graph), length: length, tokenizer: tokenizer))
        }
        return graphs
    }

    /// One head's logits from its output array, `count` labels.
    ///
    /// - Throws: `RuntimeFailure.inferenceFailed` when the array is not the
    ///   form's type and width.
    func logits(_ array: NDArray, count: Int) throws -> [Float] {
        switch self {
        case .standalone:
            guard let values = array.view(as: Float.self).contiguousElements, values.count == count else {
                throw RuntimeFailure.inferenceFailed
            }
            var copied: [Float] = []
            for index in 0..<values.count { copied.append(values[index]) }
            return copied
        case .finderMember:
            return try EngineOutput.leading(array, count: count)
        }
    }
}
#endif
