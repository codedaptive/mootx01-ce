// TemplateMaskTests+WireForm.swift
// The KGFact JSON wire form of templateBitmap: a zero mask is omitted, a set one round-trips.
import Foundation
import Testing
@testable import LocusKit

extension TemplateMaskTests {
    @Test("the wire form omits a zero mask and round-trips a set one")
    func wireForm() throws {
        let plain = KGFact(id: "f1", subject: "s", predicate: "p", object: "o", sourceDrawerID: "", filedAt: Self.filedAt)
        let plainJSON = try JSONSerialization.jsonObject(with: JSONEncoder().encode(plain)) as! [String: Any]
        #expect(plainJSON["templateBitmap"] == nil)
        #expect(try JSONDecoder().decode(KGFact.self, from: JSONEncoder().encode(plain)).templateBitmap == 0)
        let template = KGFact(id: "f2", subject: "s", predicate: "p", object: "o", sourceDrawerID: "",
            templateBitmap: 1 << 9, filedAt: Self.filedAt)
        #expect(try JSONDecoder().decode(KGFact.self, from: JSONEncoder().encode(template)) == template)
        #expect(KGFactExtractionMetadata.empty.templateBitmap == 0)
    }
}
