#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Testing
@testable import FactExtractionKitProviders

@Suite("Arctic member graph sizes")
struct ArcticMemberSizesConformanceTests {
    struct Vector: Decodable {
        struct Case: Decodable {
            let name: String
            let lengths: [Int]
            let tokens: [Int32]
            let pad_token_id: Int32
            let length: Int?
            let ids: [Int16]?
            let mask: [Int]?
        }
        let cases: [Case]
    }

    @Test("shared graph selection and padding boundaries")
    func graphSelectionAndPadding() throws {
        let url = TemplateProjectionConformanceTests.conformance.appendingPathComponent("arctic_member_sizes_v1.json")
        let cases = try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url)).cases
        #expect(cases.count == 12)
        for item in cases {
            let chosen = ArcticGraphForm.graphLength(tokens: item.tokens.count, lengths: item.lengths)
            #expect(chosen == item.length, "\(item.name)")
            guard let length = item.length else { continue }
            #expect(ArcticGraphForm.finderMember.entrypoint(length: length) == "main_l\(length)", "\(item.name)")
            #expect(ArcticGraphForm.standalone.entrypoint(length: length) == "main", "\(item.name)")
            let inputs = try ArcticIDForm.int16IDs.inputs(tokens: item.tokens, padTokenID: item.pad_token_id, length: length)
            let ids = try #require(inputs["input_ids"])
            let mask = try #require(inputs["attention_mask"])
            #expect(ids.shape == [1, length] && ids.scalarType == .int16, "\(item.name)")
            #expect(mask.shape == [1, length] && mask.scalarType == .float16, "\(item.name)")
            guard let idValues = ids.view(as: Int16.self).contiguousElements,
                  let maskValues = mask.view(as: Float16.self).contiguousElements else {
                Issue.record("\(item.name): inputs are not contiguous")
                continue
            }
            var copiedIDs: [Int16] = []
            var copiedMask: [Float] = []
            for index in 0..<idValues.count { copiedIDs.append(idValues[index]) }
            for index in 0..<maskValues.count { copiedMask.append(Float(maskValues[index])) }
            #expect(copiedIDs == item.ids, "\(item.name)")
            #expect(copiedMask == item.mask?.map(Float.init), "\(item.name)")
        }
    }
}
#endif
