import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA check against the base")
struct LoRACheckTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        var adapter: [String: String] = [:]
        var base: [String: String] = [:]
        let refusal: LoRARefusal
    }

    private static let a = "layers.0.q_proj.a"
    private static let b = "layers.0.q_proj.b"
    private static let otherSHA = String(repeating: "cd", count: 32)

    private static func tensors(_ entries: (String, String, String)...) -> String {
        "[" + entries.map { #"{"name":"\#($0.0)","shape":\#($0.1),"dtype":"\#($0.2)"}"# }.joined(separator: ",") + "]"
    }

    static let rows: [Row] = [
        Row(testDescription: "base checksum, before any later mismatch",
            adapter: ["base_checkpoint_sha256": "\"\(otherSHA)\"", "projections": "[]", "rank": "9"],
            refusal: .baseChecksumMismatch(adapter: "contact", expected: LoRAFixtureWriter.checkpoint, found: otherSHA)),
        Row(testDescription: "projection list, before tensor names",
            adapter: ["projections": "[\"v_proj\"]", "tensors": "[]"],
            refusal: .projectionListMismatch(adapter: "contact", expected: ["q_proj"], found: ["v_proj"])),
        Row(testDescription: "tensor names, before element types",
            adapter: ["tensors": tensors((a, "[1,3]", "int8"), ("z", "[1]", "float16"), ("y", "[1]", "float16"))],
            refusal: .tensorNamesMismatch(adapter: "contact", missing: [b], unexpected: ["y", "z"])),
        Row(testDescription: "element type, before the same tensor's shape",
            adapter: ["tensors": tensors((a, "[1,4]", "float32"), (b, "[2,1]", "float16"))],
            refusal: .unsupportedDType(adapter: "contact", tensor: a, dtype: "float32")),
        Row(testDescription: "shape, before rank",
            adapter: ["rank": "2", "tensors": tensors((a, "[1,3]", "float16"), (b, "[1,2]", "float16"))],
            refusal: .shapeMismatch(adapter: "contact", tensor: b, expected: [2, 1], found: [1, 2])),
        Row(testDescription: "rank of an A tensor", adapter: ["rank": "3"],
            refusal: .rankMismatch(adapter: "contact", tensor: a, rank: 3)),
        Row(testDescription: "rank of a B tensor",
            adapter: ["tensors": tensors((a, "[1,3]", "float16"), (b, "[1,2]", "float16"))],
            base: ["adapter_inputs": """
                [{"name":"\(a)","layer":0,"projection":"q_proj","role":"A","shape":[1,3],"dtype":"float16"},
                 {"name":"\(b)","layer":0,"projection":"q_proj","role":"B","shape":[1,2],"dtype":"float16"}]
                """],
            refusal: .rankMismatch(adapter: "contact", tensor: b, rank: 1)),
    ]

    @Test("the first mismatch is refused, naming the adapter", arguments: rows)
    func refusesTheFirstMismatch(row: Row) throws {
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest(overrides: row.base))
        let manifest = try LoRAAdapterManifest(
            data: LoRAFixtureWriter.adapterManifest(id: "contact", overrides: row.adapter), package: "pkg")
        #expect(throws: row.refusal) { try LoRACheck.check(manifest, against: base) }
    }

    @Test("projection and tensor order must match")
    func ordersThatMatter() throws {
        var spec = LoRAFixtureWriter.Spec()
        spec.projections = ["q_proj", "v_proj"]
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest(spec))
        let reversed = try LoRAAdapterManifest(
            data: LoRAFixtureWriter.adapterManifest(id: "contact", spec, reversed: true), package: "pkg")
        #expect(throws: LoRARefusal.malformedManifest(adapter: "contact", reason: "tensors are not in feed order")) {
            try LoRACheck.check(reversed, against: base)
        }
        let swapped = try LoRAAdapterManifest(data: LoRAFixtureWriter.adapterManifest(
            id: "contact", spec, overrides: ["projections": "[\"v_proj\",\"q_proj\"]"]), package: "pkg")
        #expect(throws: LoRARefusal.projectionListMismatch(
            adapter: "contact", expected: ["q_proj", "v_proj"], found: ["v_proj", "q_proj"])) {
            try LoRACheck.check(swapped, against: base)
        }
    }
}
