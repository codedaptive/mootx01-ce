import Foundation
import Testing
@testable import FactExtractionKitProviders

private let memberBase = #""schema_version":1,"architecture":"arctic-finder-member-v1","head_hidden_size":1,"temperature":1.0,"heads":{"categories":{"kind":"multilabel","labels":["age"]}}"#

@Test("The member manifest decodes its optional output key", arguments: [
    ("absent", "", .success(nil)),
    ("present", #","output":{"name":"logits","width":48,"heads":[{"name":"categories","width":20,"columns":[0,20]},{"name":"variant__birthday","width":3,"columns":[20,23]}]}"#,
     .success(ArcticMemberOutput(name: "logits", width: 48, heads: [
        ArcticMemberOutputHead(name: "categories", width: 20, columns: [0, 20]),
        ArcticMemberOutputHead(name: "variant__birthday", width: 3, columns: [20, 23]),
     ]))),
    ("three-element columns", #","output":{"name":"logits","width":48,"heads":[{"name":"categories","width":20,"columns":[0,20,21]}]}"#,
     .failure),
] as [(String, String, MemberOutputExpectation)])
func memberManifestDecodesOptionalOutput(row: String, output: String, expected: MemberOutputExpectation) throws {
    let bytes = Data(("{" + memberBase + output + "}").utf8)
    switch expected {
    case .success(let value):
        #expect(try JSONDecoder().decode(ArcticMemberManifest.self, from: bytes).output == value, "\(row)")
    case .failure:
        #expect(throws: DecodingError.self, "\(row)") { try JSONDecoder().decode(ArcticMemberManifest.self, from: bytes) }
    }
}

enum MemberOutputExpectation: Sendable {
    case success(ArcticMemberOutput?)
    case failure
}
