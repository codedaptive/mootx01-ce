import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA tensor file")
struct LoRATensorFileTests {
    private static func file(_ header: String, _ body: [UInt8]) -> Data {
        LoRAFixtureWriter.safetensors(header: Data(header.utf8), body: body)
    }

    @Test("tensors are read little-endian at their own offsets, whatever the header order")
    func readsTensors() throws {
        let data = Self.file("""
            {"__metadata__":{"format":"pt"},
             "t":{"dtype":"F16","shape":[2],"data_offsets":[2,6]},
             "s":{"dtype":"F16","shape":[1,1],"data_offsets":[0,2]}}
            """, [0x00, 0x3C, 0x01, 0x40, 0xFF, 0xFB])
        #expect(try LoRATensorFile(data: data, adapter: "contact").tensors == [
            "s": LoRATensor(name: "s", shape: [1, 1], bits: [0x3C00]),
            "t": LoRATensor(name: "t", shape: [2], bits: [0x4001, 0xFBFF]),
        ])
    }

    private static let shortHeader: Data = Data([9, 0, 0, 0, 0, 0, 0, 0]) + Data("{}".utf8)
    private static let hugeLength: Data = Data(repeating: 0xFF, count: 8) + Data("{}".utf8)
    private static let overCap: Data = Data([1, 0, 0, 1, 0, 0, 0, 0]) + Data("{}".utf8)
        + Data(repeating: 0x20, count: (16 << 20) - 1)
    private static let malformed: [(Data, String)] = [
        (Data([1, 0, 0]), "shorter than 8 bytes"),
        (shortHeader, "header length 9 is out of bounds"),
        (hugeLength, "header length 18446744073709551615 is out of bounds"),
        (overCap, "header length 16777217 is out of bounds"),
        (file("[]", []), "header is not a JSON object"),
        (file("{", []), "header is not a JSON object"),
        (file(#"{"t":{"shape":[1],"data_offsets":[0,2]}}"#, [0, 0]), "header entry t is malformed"),
        (file(#"{"t":{"dtype":"F16","data_offsets":[0,2]}}"#, [0, 0]), "header entry t is malformed"),
        (file(#"{"t":{"dtype":"F16","shape":[1]}}"#, [0, 0]), "header entry t is malformed"),
        (file(#"{"t":{"dtype":"F16","shape":[1],"data_offsets":[0,4]}}"#, [0, 0]), "data_offsets of t are out of bounds"),
        (file(#"{"t":{"dtype":"F16","shape":[1],"data_offsets":[2,0]}}"#, [0, 0]), "data_offsets of t are out of bounds"),
    ]

    @Test("a malformed file is refused, naming the adapter", arguments: malformed)
    func refusesAMalformedFile(data: Data, reason: String) {
        #expect(throws: LoRARefusal.malformedTensorFile(adapter: "contact", reason: reason)) {
            try LoRATensorFile(data: data, adapter: "contact")
        }
    }

    @Test("a wrong element type or byte size names the tensor", arguments: [
        ("F32", "[1]", LoRARefusal.unsupportedDType(adapter: "contact", tensor: "t", dtype: "F32")),
        ("F16", "[1]", LoRARefusal.tensorSizeMismatch(adapter: "contact", tensor: "t")),
        ("F16", "[4611686018427387904]", LoRARefusal.tensorSizeMismatch(adapter: "contact", tensor: "t")),
        ("F16", "[4611686018427387904,4]", LoRARefusal.tensorSizeMismatch(adapter: "contact", tensor: "t")),
    ])
    func refusesATensor(dtype: String, shape: String, refusal: LoRARefusal) {
        let data = Self.file(#"{"t":{"dtype":"\#(dtype)","shape":\#(shape),"data_offsets":[0,4]}}"#, [0, 0, 0, 0])
        #expect(throws: refusal) { try LoRATensorFile(data: data, adapter: "contact") }
    }

    @Test func refusesDuplicate() {
        let data = Self.file(#"{"t":{"dtype":"F16","dtype":"F32"}}"#, [])
        #expect(throws: LoRARefusal.malformedTensorFile(adapter: "contact", reason: "key dtype appears twice")) {
            try LoRATensorFile(data: data, adapter: "contact")
        }
    }
}
