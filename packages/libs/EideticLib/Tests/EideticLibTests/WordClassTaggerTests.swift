// WordClassTaggerTests.swift
// Shared-vector conformance for LatticeLib.wordClass(_:).
// Vectors are in ../SharedVectors/word_class_vectors.json.

import Testing
import Foundation
@testable import EideticLib
@testable import LatticeLib

/// One word-class vector from word_class_vectors.json.
private struct WordClassVector: Decodable {
    let id: String
    let input: String
    let expected: WordClass
    let path: String
}

private struct WordClassVectorFile: Decodable {
    let schemaVersion: String
    let vectors: [WordClassVector]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case vectors
    }
}

@Suite("Word-class shared-vector conformance")
struct WordClassSharedVectorTests {

    private func loadVectors() throws -> WordClassVectorFile {
        // The test target copies ../SharedVectors as a directory
        // (Package.swift `.copy("../SharedVectors")`), so the file
        // lives under the SharedVectors subdirectory of the bundle.
        let url = try #require(
            Bundle.module.url(
                forResource: "word_class_vectors",
                withExtension: "json",
                subdirectory: "SharedVectors"
            ),
            "word_class_vectors.json must ship in the test bundle"
        )
        let data = try Data(contentsOf: url)
        return try JSONDecoder().decode(WordClassVectorFile.self, from: data)
    }

    @Test("shared-vector schema is one")
    func sharedVectorSchemaIsOne() throws {
        let file = try loadVectors()
        #expect(file.schemaVersion == "1")
        #expect(
            !file.vectors.isEmpty,
            "shared vectors file must carry at least one vector"
        )
    }

    /// Every vector resolves to its expected WordClass.
    @Test("all shared vectors match")
    func allSharedVectorsMatch() throws {
        let file = try loadVectors()
        var failures: [String] = []
        for vector in file.vectors {
            let actual = LatticeLib.wordClass(vector.input)
            if actual != vector.expected {
                failures.append(
                    "\(vector.id): expected \(vector.expected) got \(actual)"
                )
            }
        }
        #expect(
            failures.isEmpty,
            "Shared-vector conformance failures:\n\(failures.joined(separator: "\n"))"
        )
    }

}
