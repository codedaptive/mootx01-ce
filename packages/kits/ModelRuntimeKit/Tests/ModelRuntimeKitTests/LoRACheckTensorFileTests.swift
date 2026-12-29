import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA tensor file against the adapter manifest")
struct LoRACheckTensorFileTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let entries: [String]
        let refusal: LoRARefusal?
    }

    private static let a = #"{"name":"layers.0.q_proj.a","shape":[1,3],"dtype":"float16"}"#
    private static let b = #"{"name":"layers.0.q_proj.b","shape":[2,1],"dtype":"float16"}"#
    private static let extra = #"{"name":"extra","shape":[1],"dtype":"float16"}"#
    private static let wrongType = #"{"name":"layers.0.q_proj.a","shape":[1,3],"dtype":"float32"}"#
    private static let wrongShape = #"{"name":"layers.0.q_proj.b","shape":[1,2],"dtype":"float16"}"#
    private static let bothWrong = #"{"name":"layers.0.q_proj.a","shape":[3,1],"dtype":"int8"}"#

    static let rows: [Row] = [
        Row(testDescription: "matching tensors", entries: [a, b], refusal: nil),
        Row(testDescription: "missing from file", entries: [a, b, extra],
            refusal: .tensorNamesMismatch(adapter: "contact", missing: ["extra"], unexpected: [])),
        Row(testDescription: "unexpected in file", entries: [a],
            refusal: .tensorNamesMismatch(adapter: "contact", missing: [], unexpected: ["layers.0.q_proj.b"])),
        Row(testDescription: "unsupported manifest dtype", entries: [wrongType, b],
            refusal: .unsupportedDType(adapter: "contact", tensor: "layers.0.q_proj.a", dtype: "float32")),
        Row(testDescription: "file shape differs", entries: [a, wrongShape],
            refusal: .shapeMismatch(adapter: "contact", tensor: "layers.0.q_proj.b", expected: [1, 2], found: [2, 1])),
        Row(testDescription: "names before dtype", entries: [bothWrong, b, extra],
            refusal: .tensorNamesMismatch(adapter: "contact", missing: ["extra"], unexpected: [])),
        Row(testDescription: "dtype before the same tensor's shape", entries: [bothWrong, b],
            refusal: .unsupportedDType(adapter: "contact", tensor: "layers.0.q_proj.a", dtype: "int8")),
        Row(testDescription: "first manifest shape before later dtype", entries: [wrongShape, wrongType],
            refusal: .shapeMismatch(adapter: "contact", tensor: "layers.0.q_proj.b", expected: [1, 2], found: [2, 1])),
    ]

    @Test(arguments: rows)
    func checkTensorFile(row: Row) throws {
        let manifest = try LoRAAdapterManifest(data: LoRAFixtureWriter.adapterManifest(
            id: "contact", overrides: ["tensors": "[\(row.entries.joined(separator: ","))]"]), package: "pkg")
        let file = try LoRATensorFile(data: LoRAFixtureWriter.tensorFile(), adapter: "contact")
        if let refusal = row.refusal {
            #expect(throws: refusal) { try LoRACheck.checkTensorFile(file, against: manifest) }
        } else {
            #expect(throws: Never.self) { try LoRACheck.checkTensorFile(file, against: manifest) }
        }
    }
}
