#if os(macOS) && canImport(CoreAI)
import Testing
import FactExtractionKit
import ModelRuntimeKit
import ModelRuntimeKitProviders
@testable import FactExtractionKitProviders

@Suite struct ArcticGraphLoadTests {
    private struct Graph {
        let outputs: [String]
        var inputs: [String: CoreAIValueDescription] = [:]
    }

    private enum LoadError: Error, Equatable {
        case refused(Int)
        case unexpectedEntrypoint(String)
    }

    private static func int16Set(_ length: Int) -> [String: CoreAIValueDescription] {
        ["input_ids": CoreAIValueDescription(shape: [1, length], scalar: .int16),
         "attention_mask": CoreAIValueDescription(shape: [1, length], scalar: .float16)]
    }

    private static func int32Set(_ length: Int) -> [String: CoreAIValueDescription] {
        ["input_ids": CoreAIValueDescription(shape: [1, length], scalar: .int32),
         "attention_mask": CoreAIValueDescription(shape: [1, length], scalar: .int32)]
    }

    private static func hiLoSet(_ length: Int) -> [String: CoreAIValueDescription] {
        ["input_hi": CoreAIValueDescription(shape: [1, length], scalar: .float16),
         "input_lo": CoreAIValueDescription(shape: [1, length], scalar: .float16),
         "attention_mask": CoreAIValueDescription(shape: [1, length], scalar: .float16)]
    }

    @Test func finderMemberPropagatesLoadErrorUnchanged() {
        #expect(throws: LoadError.refused(256)) {
            _ = try ArcticGraphForm.finderMember.functions(lengths: [128, 256]) { name -> Graph? in
                switch name {
                case "main_l128": return Graph(outputs: ["categories"])
                case "main_l256": throw LoadError.refused(256)
                default: throw LoadError.unexpectedEntrypoint(name)
                }
            }
        }
    }

    @Test func nilStandaloneMainIsUnsupportedPackage() {
        #expect(throws: RuntimeFailure.unsupportedPackage) {
            _ = try ArcticGraphForm.standalone.functions(lengths: [512]) { _ -> Graph? in nil }
        }
    }

    @Test func nilFinderMemberGraphIsAssetMismatch() {
        #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try ArcticGraphForm.finderMember.functions(lengths: [128, 256]) { name -> Graph? in
                switch name {
                case "main_l128": return Graph(outputs: ["categories"])
                case "main_l256": return nil
                default: throw LoadError.unexpectedEntrypoint(name)
                }
            }
        }
    }

    @Test func capturedWalkEndsOnMissingFinderMemberEntrypoint() async {
        let walk = await ModelCompileAhead.capturingMissing { () async -> (any Error)? in
            do {
                _ = try await ModelComputeLadder.load(model: "arctic", preferring: .neuralEngine,
                                                      entry: { $0 == .cpu ? .none : .missing }) { _ in
                    try ArcticGraphForm.finderMember.functions(lengths: [128]) { _ -> Graph? in nil }
                }
                return nil
            } catch {
                return error
            }
        }
        #expect(walk.value as? RuntimeFailure == .assetMismatch)
        #expect(walk.missing == [.neuralEngine, .gpu])
    }

    @Test func finderMemberLoadsEachLengthEntrypoint() throws {
        let functions = try ArcticGraphForm.finderMember.functions(lengths: [128, 256]) { name -> Graph? in
            Graph(outputs: [name])
        }
        #expect(functions.mapValues(\.outputs) == [128: ["main_l128"], 256: ["main_l256"]])
    }

    @Test func missingHeadOutputIsAssetMismatch() {
        #expect(throws: RuntimeFailure.assetMismatch) {
            _ = try ArcticGraphForm.standalone.graphs(
                [512: Graph(outputs: ["categories"], inputs: Self.int32Set(512))], headOrder: ["categories", "variant__age"],
                tokenizer: .vocabTxt, outputs: { $0.outputs }, inputs: { $0.inputs })
        }
    }

    @Test(arguments: [
        ([128: int16Set(128), 256: hiLoSet(256)], [128: ArcticIDForm.int16IDs, 256: .float16HiLo]),
        ([128: int16Set(128), 256: ["input_ids": CoreAIValueDescription(shape: [1, 256], scalar: .int32)]], nil)
    ] as [([Int: [String: CoreAIValueDescription]], [Int: ArcticIDForm]?)])
    func finderMemberIDFormPerLength(sets: [Int: [String: CoreAIValueDescription]], expected: [Int: ArcticIDForm]?) throws {
        let functions = sets.mapValues { Graph(outputs: ["categories"], inputs: $0) }
        guard let expected else {
            #expect(throws: RuntimeFailure.assetMismatch) {
                try ArcticGraphForm.finderMember.graphs(functions, headOrder: ["categories"], tokenizer: .vocabTxt,
                                                        outputs: { $0.outputs }, inputs: { $0.inputs })
            }
            return
        }
        let graphs = try ArcticGraphForm.finderMember.graphs(functions, headOrder: ["categories"], tokenizer: .vocabTxt,
                                                             outputs: { $0.outputs }, inputs: { $0.inputs })
        #expect(graphs.mapValues(\.ids) == expected)
    }

    @Test(arguments: [
        (int32Set(512), [512: ArcticIDForm.int32IDs]),
        (["input_ids": CoreAIValueDescription(shape: [1, 512], scalar: .float32),
          "attention_mask": CoreAIValueDescription(shape: [1, 512], scalar: .float32)], nil)
    ] as [([String: CoreAIValueDescription], [Int: ArcticIDForm]?)])
    func standaloneIDFormReadsGraphInputs(set: [String: CoreAIValueDescription], expected: [Int: ArcticIDForm]?) throws {
        let functions = [512: Graph(outputs: ["categories"], inputs: set)]
        guard let expected else {
            #expect(throws: RuntimeFailure.assetMismatch) {
                try ArcticGraphForm.standalone.graphs(functions, headOrder: ["categories"], tokenizer: .vocabTxt,
                                                      outputs: { $0.outputs }, inputs: { $0.inputs })
            }
            return
        }
        let graphs = try ArcticGraphForm.standalone.graphs(functions, headOrder: ["categories"], tokenizer: .vocabTxt,
                                                           outputs: { $0.outputs }, inputs: { $0.inputs })
        #expect(graphs.mapValues(\.ids) == expected)
    }
}
#endif
