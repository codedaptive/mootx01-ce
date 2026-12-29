// codechi:test zut
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import Testing

struct LoRAGraphInputCheckTests {
    private static let a = LoRAGraphInput(name: "layers.0.q_proj.a", shape: [1, 3], isFloat16: true)
    private static let b = LoRAGraphInput(name: "layers.0.q_proj.b", shape: [2, 1], isFloat16: true)
    private static let cases: [([LoRAGraphInput], String, String?)] = [
        ([b, a], "float16", nil),
        ([], "float16", "the decode graph is missing adapter input layers.0.q_proj.a"),
        ([a], "float16", "the decode graph is missing adapter input layers.0.q_proj.b"),
        ([LoRAGraphInput(name: a.name, shape: [-1, 3], isFloat16: false)], "float16",
         "the decode graph has adapter input layers.0.q_proj.a of shape [-1, 3]; expected [1, 3]"),
        ([a, LoRAGraphInput(name: b.name, shape: [1, 2], isFloat16: true)], "float16",
         "the decode graph has adapter input layers.0.q_proj.b of shape [1, 2]; expected [2, 1]"),
        ([a, LoRAGraphInput(name: b.name, shape: [2, 1], isFloat16: false)], "float16",
         "the decode graph has adapter input layers.0.q_proj.b, which must be float16"),
        ([a, b], "float32", "the decode graph has adapter input layers.0.q_proj.a, which must be float16"),
    ]

    @Test(arguments: cases)
    func check(inputs: [LoRAGraphInput], dtype: String, reason: String?) throws {
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest(dtype: dtype))
        do {
            try LoRAGraphInputCheck.check(base, inputs: inputs, graph: "decode")
            #expect(reason == nil)
        } catch {
            let expected = try #require(reason)
            #expect(error == LoRARefusal.malformedBaseManifest(reason: expected))
        }
    }
}
