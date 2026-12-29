// WordClassContractTests.swift
// Pins word-class lookup, platform gating and the table's stable wire format.

import Testing
import Foundation
@testable import LatticeLib

@Suite("Word class contract")
struct WordClassContractTests {
    // Swift only: Rust uses an HMM tagger without an OS version gate.
    @Test("tagger is disabled below the minimum OS")
    func taggerDisabledBelowMinOSVersion() {
        let version = OperatingSystemVersion(majorVersion: 16, minorVersion: 9, patchVersion: 0)
        #expect(!LatticeLib.taggerEnabled(osVersion: version, minOSVersion: "17.0"))
    }

    // Swift only: Rust uses an HMM tagger without an OS version gate.
    @Test("tagger is enabled at and above the minimum OS")
    func taggerEnabledAtAndAboveMinOSVersion() {
        let at = OperatingSystemVersion(majorVersion: 17, minorVersion: 0, patchVersion: 0)
        let above = OperatingSystemVersion(majorVersion: 18, minorVersion: 2, patchVersion: 1)
        #expect(LatticeLib.taggerEnabled(osVersion: at, minOSVersion: "17.0"))
        #expect(LatticeLib.taggerEnabled(osVersion: above, minOSVersion: "17.0"))
    }

    // Swift only: Rust uses an HMM tagger without an OS version gate.
    @Test("unparseable minimum OS fails closed")
    func taggerFailsClosedOnUnparseableMinVersion() {
        let version = OperatingSystemVersion(majorVersion: 99, minorVersion: 0, patchVersion: 0)
        #expect(!LatticeLib.taggerEnabled(osVersion: version, minOSVersion: ""))
    }

    // Rust twins in rust/tests/word_class_contract_test.rs: word_class_raw_values_are_stable_lowercase,
    // word_class_serializes_to_lowercase_json, word_class_decodes_from_lowercase_json,
    // word_class_codable_round_trips_every_case, bundled_table_min_os_version_is_pinned,
    // and bundled_table_entries_are_lowercase.
    @Test("word class raw values are stable lowercase strings")
    func wordClassRawValuesAreStableLowercase() {
        #expect(WordClass.noun.rawValue == "noun")
        #expect(WordClass.verb.rawValue == "verb")
        #expect(WordClass.other.rawValue == "other")
    }

    @Test("word class serializes to lowercase JSON")
    func wordClassSerializesToLowercaseJson() throws {
        let data = try JSONEncoder().encode(WordClass.noun)
        let json = try #require(String(data: data, encoding: .utf8))
        #expect(json == "\"noun\"")
    }

    @Test("word class decodes from lowercase JSON")
    func wordClassDecodesFromLowercaseJson() throws {
        let decoded = try JSONDecoder().decode(WordClass.self, from: Data("\"verb\"".utf8))
        #expect(decoded == .verb)
    }

    @Test("word class Codable round-trips every case")
    func wordClassCodableRoundTripsEveryCase() throws {
        for value in [WordClass.noun, .verb, .other] {
            let data = try JSONEncoder().encode(value)
            let decoded = try JSONDecoder().decode(WordClass.self, from: data)
            #expect(decoded == value)
        }
    }

    @Test("bundled table pins its minimum OS version")
    func bundledTableMinOSVersionIsPinned() throws {
        let table = try #require(WordClassTable.loadBundled())
        #expect(table.minOSVersion == "17.0")
    }

    @Test("bundled table entries are lowercase")
    func bundledTableEntriesAreLowercase() throws {
        let table = try #require(WordClassTable.loadBundled())
        #expect(!table.nouns.isEmpty)
        #expect(!table.verbs.isEmpty)
        let mismatches = (table.nouns + table.verbs).filter { $0 != $0.lowercased() }
        #expect(mismatches.isEmpty, "Non-lowercase entries: \(mismatches)")
    }

    // Swift only: Rust WordClassTable derives Deserialize, not Serialize (rust/src/word_class_table.rs).
    @Test("word class table encodes snake case keys and round-trips")
    func wordClassTableEncodesSnakeCaseKeys() throws {
        let table = WordClassTable(
            tableVersion: "1.0.0", minOSVersion: "17.0", snapshotDate: "2026-01-01",
            nouns: ["dinner"], verbs: ["run"]
        )
        let data = try JSONEncoder().encode(table)
        let json = try #require(String(data: data, encoding: .utf8))
        #expect(json.contains("\"table_version\""))
        #expect(json.contains("\"min_os_version\""))
        #expect(json.contains("\"snapshot_date\""))
        let decoded = try JSONDecoder().decode(WordClassTable.self, from: data)
        #expect(decoded.tableVersion == table.tableVersion)
        #expect(decoded.minOSVersion == table.minOSVersion)
        #expect(decoded.snapshotDate == table.snapshotDate)
        #expect(decoded.nouns == table.nouns)
        #expect(decoded.verbs == table.verbs)
    }
}

/// rust/tests/fixtures/word_class_vectors.json, located from this source file
/// through a #filePath anchor, as FDCConformanceTests reads fdc_conformance.json.
private struct WordClassVectorFixture: Decodable {
    struct Vector: Decodable {
        let id: String
        let input: String
        let expected: WordClass
    }

    let schemaVersion: String
    let vectors: [Vector]

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case vectors
    }

    static func load(sourceFile: String = #filePath) throws -> WordClassVectorFixture {
        let url = URL(fileURLWithPath: sourceFile)
            .deletingLastPathComponent()  // LatticeLibTests/
            .deletingLastPathComponent()  // Tests/
            .deletingLastPathComponent()  // package root (LatticeLib/)
            .appendingPathComponent("rust/tests/fixtures/word_class_vectors.json")
        let data = try #require(
            try? Data(contentsOf: url),
            "word_class_vectors.json must be readable at \(url.path)")
        return try JSONDecoder().decode(WordClassVectorFixture.self, from: data)
    }
}

extension WordClassTableMutationTests {
    // Serialized under WordClassTableMutationTests because these tests swap the live table.
    @Suite("Word class contract live table", .serialized)
    struct WordClassContractLiveTests {
        init() throws {
            try LatticeTestEnvironment.prepare()
        }

        // Rust twins in rust/tests/word_class_contract_test.rs: verb_precedes_noun_for_token_in_both_sets,
        // uppercase_table_noun_folds_to_noun, and word_class_vectors_match.
        @Test("verb precedes noun for a token in both sets")
        func verbPrecedesNounForTokenInBothSets() {
            WordClassTableCache.swap(WordClassTable.loadBundled())
            #expect(WordClassTableCache.verbSet.contains("run"))
            #expect(WordClassTableCache.nounSet.contains("run"))
            #expect(LatticeLib.wordClass("run") == .verb)
        }

        @Test("uppercase table noun folds to noun")
        func uppercaseTableNounFoldsToNoun() {
            WordClassTableCache.swap(WordClassTable.loadBundled())
            #expect(LatticeLib.wordClass("Dinner") == .noun)
        }

        @Test("word class vectors match")
        func wordClassVectorsMatch() throws {
            WordClassTableCache.swap(WordClassTable.loadBundled())
            // The shared fixture rust/tests/fixtures/word_class_vectors.json, read by
            // both ports, pins table nouns, table verbs, verb-before-noun, uppercase
            // folding, digit-token HMM other, and the empty-token short circuit.
            let file = try WordClassVectorFixture.load()
            #expect(file.schemaVersion == "1")
            #expect(file.vectors.count == 9, "word_class_vectors.json must carry its 9 vectors")
            let vectors = file.vectors
            // z0rp is novel; avoid the shared novel cache, as Rust's word_class_no_record does.
            let failures = vectors.compactMap { vector -> String? in
                let actual = LatticeLib.wordClass(vector.input, recordNovel: false)
                return actual == vector.expected ? nil : "\(vector.id): expected \(vector.expected), got \(actual)"
            }
            #expect(failures.isEmpty, "Word-class vector failures: \(failures.joined(separator: "; "))")
        }
    }
}
