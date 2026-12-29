// TemplateMaskTests+MaskVector.swift
// KGFact.templateBitmap(forBits:) and KGFact.templateBits against the shared template_bits_v1 vector.
import Foundation
import Testing
@testable import LocusKit

extension TemplateMaskTests {
    private struct Vector: Decodable {
        struct Mask: Decodable { let bits: [Int]; let mask: Int64 }
        let masks: [Mask]
        let invalid_bits: [Int]
    }

    /// The vector lives beside the template library it pins, in
    /// FactExtractionKit; LocusKit reads it for the mask encode/decode half.
    private static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("FactExtractionKit/Tests/Conformance/template_bits_v1.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    @Test("mask encode and decode match the shared vector")
    func maskVector() throws {
        let vector = try Self.vector()
        for item in vector.masks {
            #expect(KGFact.templateBitmap(forBits: item.bits) == item.mask, "\(item.bits)")
            let fact = KGFact(subject: "s", predicate: "p", object: "o", sourceDrawerID: "",
                templateBitmap: item.mask, filedAt: Self.filedAt)
            #expect(fact.templateBits == item.bits.sorted(), "\(item.mask)")
        }
        for bit in vector.invalid_bits {
            #expect(KGFact.templateBitmap(forBits: [0, bit]) == nil, "bit \(bit)")
        }
    }
}
