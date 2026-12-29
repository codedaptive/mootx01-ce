import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA base manifest")
struct LoRABaseManifestTests {
    @Test("the feed order is the array order, and projections are listed by first appearance")
    func parsesInArrayOrder() throws {
        var spec = LoRAFixtureWriter.Spec()
        spec.layers = 2
        spec.projections = ["v_proj", "q_proj"]
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest(spec))
        #expect(base.checkpointSHA256 == LoRAFixtureWriter.checkpoint)
        #expect(base.projections == ["v_proj", "q_proj"])
        #expect(base.adapterInputs.map(\.name) == [
            "layers.0.v_proj.a", "layers.0.v_proj.b", "layers.0.q_proj.a", "layers.0.q_proj.b",
            "layers.1.v_proj.a", "layers.1.v_proj.b", "layers.1.q_proj.a", "layers.1.q_proj.b",
        ])
        let last = try #require(base.adapterInputs.last)
        #expect(last.layer == 1 && last.projection == "q_proj" && last.role == .b)
        #expect(last.shape == [2, 1] && last.dtype == "float16")
    }

    private static func entry(_ from: String = "", _ to: String = "") -> String {
        let text = #"{"name":"t","layer":0,"projection":"q_proj","role":"A","shape":[4,16],"dtype":"float16"}"#
        return from.isEmpty ? text : text.replacingOccurrences(of: from, with: to)
    }

    @Test("a malformed base manifest is refused", arguments: [
        ("checkpoint_sha256", "null"),
        ("checkpoint_sha256", "\"\(String(repeating: "AB", count: 32))\""),
        ("checkpoint_sha256", "\"abab\""),
        ("adapter_inputs", "null"),
        ("adapter_inputs", "[]"),
        ("adapter_inputs", "[1]"),
        ("adapter_inputs", "[\(entry()),\(entry())]"),
        ("adapter_inputs", "[\(entry(#""name":"t","#, ""))]"),
        ("adapter_inputs", "[\(entry(#""layer":0"#, #""layer":"0""#))]"),
        ("adapter_inputs", "[\(entry(#""projection":"q_proj","#, ""))]"),
        ("adapter_inputs", "[\(entry(#""A""#, #""C""#))]"),
        ("adapter_inputs", "[\(entry("[4,16]", "[]"))]"),
        ("adapter_inputs", "[\(entry("[4,16]", "[4,0]"))]"),
        ("adapter_inputs", "[\(entry("[4,16]", "[4,-1]"))]"),
        ("adapter_inputs", "[\(entry(#","dtype":"float16""#, ""))]"),
    ])
    func refusesMalformed(key: String, value: String) throws {
        let data = try LoRAFixtureWriter.baseManifest(overrides: [key: value])
        #expect { try LoRABaseManifest(data: data) } throws: { Self.isMalformed($0) }
    }

    @Test("bytes that are not a JSON object are refused", arguments: ["[]", "{", ""])
    func refusesNonObject(text: String) {
        #expect { try LoRABaseManifest(data: Data(text.utf8)) } throws: { Self.isMalformed($0) }
    }

    private static func isMalformed(_ error: any Error) -> Bool {
        if case .malformedBaseManifest = error as? LoRARefusal { true } else { false }
    }

    @Test(arguments: ["[4611686018427387904,4]", "[4611686018427387904]"])
    func refusesOverflow(shape: String) throws {
        let data = try LoRAFixtureWriter.baseManifest(overrides: ["adapter_inputs": "[\(Self.entry("[4,16]", shape))]"])
        #expect(throws: LoRARefusal.malformedBaseManifest(reason: "adapter_inputs entry 0 is malformed")) {
            try LoRABaseManifest(data: data)
        }
    }

    @Test func refusesDuplicate() {
        #expect(throws: LoRARefusal.malformedBaseManifest(reason: "key name appears twice")) {
            try LoRABaseManifest(data: Data(#"{"adapter_inputs":[{"name":1,"name":2}]}"#.utf8))
        }
    }
}
