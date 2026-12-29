import Foundation
import ModelRuntimeKit
import Testing

@Suite("Resident step layout")
struct ResidentStepLayoutTests {
    private let base: LoRABaseManifest

    init() throws {
        base = try LoRABaseManifest(data: Data("""
        {"checkpoint_sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
         "adapter_inputs":[
           {"name":"a0","layer":0,"projection":"q","role":"A","shape":[2,4],"dtype":"float16"},
           {"name":"b0","layer":0,"projection":"q","role":"B","shape":[4,2],"dtype":"float16"},
           {"name":"a1","layer":1,"projection":"q","role":"A","shape":[2,4],"dtype":"float16"},
           {"name":"b1","layer":1,"projection":"q","role":"B","shape":[4,2],"dtype":"float16"}
         ]}
        """.utf8))
    }

    private static func tensor(_ name: String, _ shape: [Int] = [2, 1, 2, 8, 4], float16: Bool = true) -> LoRAGraphInput {
        LoRAGraphInput(name: name, shape: shape, isFloat16: float16)
    }

    private static func pair(_ shape: [Int]) -> [LoRAGraphInput] {
        [tensor("cache_k", shape), tensor("cache_v", shape)]
    }

    private static let key = tensor("cache_k")
    private static let value = tensor("cache_v")
    private static let cache = [key, value]
    private static let presentKey = tensor("present_cache_k")
    private static let presentValue = tensor("present_cache_v")
    private static let full = cache + [presentKey, presentValue]

    @Test func read() throws {
        let states = try ResidentStepLayout.read(base, graphs: [Self.cache, Self.cache], requiringPresent: false,
                                                 extendTokenShape: nil)
        #expect(states == (try ResidentStepLayout(names: ["cache_k", "cache_v"], shape: [2, 1, 2, 8, 4],
                                             elementType: "float16", extendChunkLength: nil)))
        #expect(states.kvMax == 8)
        let graph = [Self.tensor("tokens", [1, 3], float16: false)] + Self.full
        let layout = try ResidentStepLayout.read(base, graphs: [graph, graph, graph], requiringPresent: true,
                                                 extendTokenShape: [1, 3])
        #expect(layout == (try ResidentStepLayout(names: ["cache_k", "cache_v"], shape: [2, 1, 2, 8, 4],
                                             elementType: "float16", extendChunkLength: 3)))
    }

    private static let initRefusals: [([Int], String, Int?)] = [
        ([2, 1, 8, 4], "float16", nil),
        ([2, 1, 2, 8, 4, 1], "float16", nil),
        ([], "float16", nil),
        ([2, 0, 2, 8, 4], "float16", nil),
        ([2, 1, 2, -1, 4], "float16", nil),
        ([2, 1, 2, 8, 4], "float32", nil),
        ([2, 1, 2, 8, 4], "float16", 0),
        ([2, 1, 2, 8, 4], "float16", -1),
    ]

    @Test(arguments: initRefusals)
    func initRefuses(shape: [Int], elementType: String, extendChunkLength: Int?) {
        #expect(throws: RuntimeFailure.assetMismatch) {
            try ResidentStepLayout(names: ["cache_k", "cache_v"], shape: shape,
                                   elementType: elementType, extendChunkLength: extendChunkLength)
        }
    }

    private static let refusals: [([[LoRAGraphInput]], Bool, [Int]?)] = [
        ([], false, nil),
        ([[value]], false, nil),
        ([cache, [value]], false, nil),
        ([cache, [key]], false, nil),
        ([full, cache + [presentValue]], true, nil),
        ([full, cache + [presentKey]], true, nil),
        ([[tensor("cache_k", float16: false), value]], false, nil),
        ([[key, tensor("cache_v", float16: false)]], false, nil),
        ([cache + [tensor("present_cache_k", float16: false), presentValue]], true, nil),
        ([pair([2, 1, 8, 4])], false, nil),
        ([pair([2, 0, 2, 8, 4])], false, nil),
        ([pair([2, 1, 2, -1, 4])], false, nil),
        ([pair([3, 1, 2, 8, 4])], false, nil),
        ([[key, tensor("cache_v", [2, 1, 2, 8, 5])]], false, nil),
        ([cache + [presentKey, tensor("present_cache_v", [2, 1, 3, 8, 4])]], true, nil),
        ([cache, pair([2, 1, 2, 9, 4])], false, nil),
        ([cache, cache, pair([2, 1, 2, 8, 5])], false, [1, 3]),
        ([cache], false, []),
        ([cache], false, [1, 0]),
        ([cache], false, [1, -1]),
    ]

    @Test(arguments: refusals)
    func refuses(graphs: [[LoRAGraphInput]], requiringPresent: Bool, extendTokenShape: [Int]?) {
        #expect(throws: RuntimeFailure.assetMismatch) {
            try ResidentStepLayout.read(base, graphs: graphs, requiringPresent: requiringPresent,
                                        extendTokenShape: extendTokenShape)
        }
    }
}
