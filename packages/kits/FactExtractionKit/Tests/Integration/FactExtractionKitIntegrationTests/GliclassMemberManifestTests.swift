import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

@Suite struct GliclassMemberManifestTests {
    @Test(arguments: [
        (nil, false), (#""text_features":true"#, true), (#""text_features":false"#, false),
        (#""text_features":null"#, nil), (#""text_features":1"#, nil), (#""text_features":"true""#, nil),
    ] as [(String?, Bool?)])
    func textFeatures(field: String?, expected: Bool?) throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent("gliclass-member-\(UUID())")
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let fields = [#""schema_version":2"#, #""architecture":"gliclass-finder-member-v1""#, #""runtime":"gliclass-coreai""#,
                      #""labels":["a","b"]"#, #""max_labels":2"#, #""sequence_length":1408"#, #""temperature":1.5"#,
                      #""class_token_pooling":"average""#] + (field.map { [$0] } ?? [])
        try Data("{\(fields.joined(separator: ","))}".utf8).write(to: directory.appendingPathComponent("member_manifest.json"))
        guard let expected else {
            #expect(throws: FactExtractionError.invalidRequest("invalid GLiClass finder member")) {
                try GliclassMemberManifest(directory: directory, runtime: "gliclass-coreai")
            }
            return
        }
        #expect(try GliclassMemberManifest(directory: directory, runtime: "gliclass-coreai").textFeatures == expected)
    }
}
