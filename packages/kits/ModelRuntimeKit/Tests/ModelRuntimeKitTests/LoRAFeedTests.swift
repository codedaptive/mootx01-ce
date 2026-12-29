// codechi:test zut
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

struct LoRAFeedTests {
    @Test("the zero adapter has one all-zero tensor per base input")
    func zeroAdapter() throws {
        let zero = LoRAAdapter.zero(base: try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest()))
        #expect(zero == LoRAAdapter(adapterID: "zero", rank: 0, alpha: 0, templates: [], tensors: [
            LoRATensor(name: "layers.0.q_proj.a", shape: [1, 3], bits: [0, 0, 0]),
            LoRATensor(name: "layers.0.q_proj.b", shape: [2, 1], bits: [0, 0]),
        ], installedBytes: 0))
    }

    private static let a = LoRATensor(name: "layers.0.q_proj.a", shape: [1, 3], bits: [1, 2, 3])
    private static let b = LoRATensor(name: "layers.0.q_proj.b", shape: [2, 1], bits: [4, 5])
    private static let cases: [([LoRATensor], [String], LoRARefusal?)] = [
        ([a, b], ["input_ids"], nil),
        ([], ["input_ids", b.name, a.name], .adapterInputInStep(input: "layers.0.q_proj.b")),
        ([b, a], [], .malformedManifest(adapter: "x", reason: "tensors are not in feed order")),
        ([LoRATensor(name: "z", shape: [1], bits: [1]), LoRATensor(name: "y", shape: [1], bits: [2])], [],
         .tensorNamesMismatch(adapter: "x", missing: ["layers.0.q_proj.a", "layers.0.q_proj.b"], unexpected: ["y", "z"])),
        ([a, LoRATensor(name: b.name, shape: [2], bits: [4, 5])], [],
         .shapeMismatch(adapter: "x", tensor: "layers.0.q_proj.b", expected: [2, 1], found: [2])),
    ]

    @Test(arguments: cases)
    func bind(tensors: [LoRATensor], steps: [String], refusal: LoRARefusal?) throws {
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        let adapter = LoRAAdapter(adapterID: "x", rank: 1, alpha: 2, templates: [], tensors: tensors, installedBytes: 10)
        if let refusal {
            #expect(throws: refusal) { try LoRAFeed.bind(adapter, base: base, stepInputs: steps) }
        } else {
            #expect(try LoRAFeed.bind(adapter, base: base, stepInputs: steps) == [Self.a, Self.b])
        }
    }
}
