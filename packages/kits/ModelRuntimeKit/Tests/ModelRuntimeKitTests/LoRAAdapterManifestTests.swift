import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA adapter manifest")
struct LoRAAdapterManifestTests {
    @Test("every field is read")
    func readsEveryField() throws {
        let manifest = try LoRAAdapterManifest(data: LoRAFixtureWriter.adapterManifest(id: "contact-v1"), package: "pkg")
        #expect(manifest.adapterID == "contact-v1")
        #expect(manifest.baseCheckpointSHA256 == LoRAFixtureWriter.checkpoint)
        #expect(manifest.rank == 1 && manifest.alpha == 2)
        #expect(manifest.projections == ["q_proj"] && manifest.templates == ["contact"])
        #expect(manifest.tensors.map(\.name) == ["layers.0.q_proj.a", "layers.0.q_proj.b"])
        #expect(manifest.tensors.map(\.shape) == [[1, 3], [2, 1]])
        #expect(manifest.tensors.map(\.dtype) == ["float16", "float16"])
    }

    @Test("a missing adapter id names the package", arguments: ["null", "\"\""])
    func refusesAMissingID(value: String) throws {
        let data = try LoRAFixtureWriter.adapterManifest(id: "x", overrides: ["adapter_id": value])
        #expect(throws: LoRARefusal.missingAdapterID(package: "pkg")) {
            try LoRAAdapterManifest(data: data, package: "pkg")
        }
    }

    @Test("a malformed field names the adapter", arguments: [
        ("rank", "0", "rank is not a positive integer"),
        ("rank", "-4", "rank is not a positive integer"),
        ("rank", "4.5", "rank is not a positive integer"),
        ("rank", "\"4\"", "rank is not a positive integer"),
        ("projections", "\"q_proj\"", "projections is not an array of strings"),
        ("projections", "[1]", "projections is not an array of strings"),
        ("templates", "null", "templates is not an array of strings"),
        ("templates", "[1]", "templates is not an array of strings"),
        ("tensors", "null", "tensors is not an array"),
        ("tensors", #"[{"name":"t","shape":[1]}]"#, "tensors entry 0 is malformed"),
        ("tensors", #"[{"name":"t","shape":["1"],"dtype":"float16"}]"#, "tensors entry 0 is malformed"),
    ])
    func refusesAMalformedField(key: String, value: String, reason: String) throws {
        let data = try LoRAFixtureWriter.adapterManifest(id: "contact-v1", overrides: [key: value])
        #expect(throws: LoRARefusal.malformedManifest(adapter: "contact-v1", reason: reason)) {
            try LoRAAdapterManifest(data: data, package: "pkg")
        }
    }

    private static let cases: [(String, LoRARefusal)] = [
        (#"[{"k":1,"k":2}]"#, .malformedManifest(adapter: "pkg", reason: "not a JSON object")),
        (#"{"adapter_id":"x","adapter_id":"y"}"#, .malformedManifest(adapter: "pkg", reason: "key adapter_id appears twice")),
        (#"{"adapter_id":"x"}"#, .malformedManifest(adapter: "x", reason: "form is missing")),
        (#"{"adapter_id":"x","form":1}"#, .malformedManifest(adapter: "x", reason: "form is missing")),
        (#"{"adapter_id":"x","form":"wrong"}"#, .malformedManifest(adapter: "x", reason: "form wrong is not runtime-lora-v1")),
        (#"{"adapter_id":"x","form":"runtime-lora-v1"}"#,
         .malformedManifest(adapter: "x", reason: "base_checkpoint_sha256 is not 64 lowercase hex characters")),
    ]

    @Test(arguments: cases)
    func refusesInvalidForm(json: String, refusal: LoRARefusal) {
        #expect(throws: refusal) { try LoRAAdapterManifest(data: Data(json.utf8), package: "pkg") }
    }

    @Test(arguments: ["null", "\"AB\"", "\"\(String(repeating: "A", count: 64))\""])
    func refusesInvalidDigest(value: String) throws {
        let data = try LoRAFixtureWriter.adapterManifest(id: "x", overrides: ["base_checkpoint_sha256": value])
        #expect(throws: LoRARefusal.malformedManifest(adapter: "x", reason: "base_checkpoint_sha256 is not 64 lowercase hex characters")) {
            try LoRAAdapterManifest(data: data, package: "pkg")
        }
    }

    @Test(arguments: ["8.0", "8.5", "1e2", "0", "-1", "true", "null", "\"8\""])
    func refusesInvalidAlpha(value: String) {
        let json = #"{"adapter_id":"x","form":"runtime-lora-v1","base_checkpoint_sha256":"\#(LoRAFixtureWriter.checkpoint)","rank":1,"alpha":\#(value)}"#
        #expect(throws: LoRARefusal.malformedManifest(adapter: "x", reason: "alpha is not a positive integer")) {
            try LoRAAdapterManifest(data: Data(json.utf8), package: "pkg")
        }
    }
}
