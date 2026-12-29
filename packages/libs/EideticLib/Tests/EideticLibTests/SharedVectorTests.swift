// SharedVectorTests.swift
//
// Cross-port conformance gates for the three vector files that are not
// lookup vectors. This suite reads each of these files under
// Tests/SharedVectors.
//
//   grammar_vectors.json      SPEC I-8 / C-4   FDC code grammar
//   segmenter_vectors.json    SPEC I-9 / C-11  delimiter segmentation
//   code_state_vectors.json   SPEC I-11        LatticeCodeState wire form
//
// The vector files are the reference. A port that disagrees with a vector is
// wrong, whichever port it is.

import Testing
import Foundation
@testable import EideticLib
import LatticeLib

// MARK: - Loading

/// Reads a vector file from the test bundle's SharedVectors folder and
/// checks that its `schema_version` is `"1"`.
private func loadVectorFile<T: Decodable & SchemaVersioned>(
    _ name: String, as type: T.Type
) throws -> T {
    let url = try #require(
        Bundle.module.url(
            forResource: name,
            withExtension: "json",
            subdirectory: "SharedVectors"
        ),
        "\(name).json must ship in the test bundle under SharedVectors/"
    )
    let file = try JSONDecoder().decode(T.self, from: Data(contentsOf: url))
    #expect(file.schemaVersion == "1", "\(name).json must be schema_version 1")
    return file
}

private protocol SchemaVersioned {
    var schemaVersion: String { get }
}

// MARK: - Vector schemas

private struct GrammarFile: Decodable, SchemaVersioned {
    let schemaVersion: String
    let vectors: [Vector]

    struct Vector: Decodable {
        let id: String
        let code: String
        let wellFormed: Bool

        enum CodingKeys: String, CodingKey {
            case id, code
            case wellFormed = "well_formed"
        }
    }

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case vectors
    }
}

private struct SegmenterFile: Decodable, SchemaVersioned {
    let schemaVersion: String
    let vectors: [Vector]

    struct Vector: Decodable {
        let id: String
        let input: String
        let segments: [String]
    }

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case vectors
    }
}

private struct CodeStateFile: Decodable, SchemaVersioned {
    let schemaVersion: String
    let vectors: [Vector]

    struct Vector: Decodable {
        let id: String
        let state: String
        let code: String
        let wire: Wire
    }

    struct Wire: Decodable, Equatable {
        let state: String
        let code: String
    }

    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version"
        case vectors
    }
}

// MARK: - Suite

@Suite("EideticLib shared vectors")
struct SharedVectorTests {

    /// Every grammar vector gets the same verdict from EideticLib's
    /// `LatticeCodeGrammar` and from LatticeLib's `Code`, and both equal the
    /// vector. A mismatch between the two implementations fails here even
    /// when one of them matches the vector.
    @Test("grammar vectors match LatticeCodeGrammar and LatticeLib Code")
    func grammarVectorsMatchLatticeCodeGrammarAndLatticeLibCode() throws {
        let file = try loadVectorFile("grammar_vectors", as: GrammarFile.self)
        #expect(!file.vectors.isEmpty)

        var failures: [String] = []
        for v in file.vectors {
            let eidetic = LatticeCodeGrammar.isWellFormed(v.code)
            let lattice = Code.isWellFormed(v.code)
            if eidetic != v.wellFormed || lattice != v.wellFormed {
                failures.append(
                    "\(v.id): code=\(v.code.debugDescription) expected=\(v.wellFormed) "
                    + "LatticeCodeGrammar=\(eidetic) LatticeLib.Code=\(lattice)"
                )
            }
        }
        #expect(
            failures.isEmpty,
            "Grammar conformance FAILED: \(failures.count)/\(file.vectors.count) vectors diverge:\n\(failures.joined(separator: "\n"))"
        )
    }

    /// `maxExtensionDigits` is pinned to the same value in EideticLib and
    /// LatticeLib (SPEC I-8).
    @Test("max extension digits agree with LatticeLib")
    func maxExtensionDigitsAgreeWithLatticeLib() {
        #expect(LatticeCodeGrammar.maxExtensionDigits == 8)
        #expect(LatticeCodeGrammar.maxExtensionDigits == Code.maxExtensionDigits)
    }

    /// Every segmenter vector splits to exactly the listed segments, and the
    /// segments join back to the input (SPEC B-10, I-9, C-11).
    @Test("segmenter vectors match delimiter segmentation")
    func segmenterVectorsMatchDelimiterSegmentation() throws {
        let file = try loadVectorFile("segmenter_vectors", as: SegmenterFile.self)
        #expect(!file.vectors.isEmpty)

        var failures: [String] = []
        for v in file.vectors {
            let got = EideticLib.sentencesByDelimiter(v.input).map(String.init)
            // Compare scalar by scalar: Swift String equality treats
            // canonically equivalent sequences as equal, which would hide a
            // split that falls inside a grapheme cluster.
            let sameSegments = got.count == v.segments.count
                && zip(got, v.segments).allSatisfy {
                    Array($0.unicodeScalars) == Array($1.unicodeScalars)
                }
            if !sameSegments {
                failures.append(
                    "\(v.id): input=\(v.input.debugDescription) expected=\(v.segments) got=\(got)"
                )
            }
            if Array(got.joined().unicodeScalars) != Array(v.input.unicodeScalars) {
                failures.append("\(v.id): segments do not join back to the input")
            }
        }
        #expect(
            failures.isEmpty,
            "Segmenter conformance FAILED:\n\(failures.joined(separator: "\n"))"
        )
    }

    /// Every code-state vector encodes to exactly its wire object and
    /// decodes from it back to the same state (SPEC I-11). Each vector's
    /// code also classifies as SPEC B-5 says: a well-formed code gives the
    /// vector's state against the set of `known` vector codes; a code that
    /// fails the grammar gives `.malformed`. That lets a wire-only vector
    /// such as `pending_unicode_raw` pin a raw payload classification
    /// would never produce.
    @Test("code state vectors pin the wire form")
    func codeStateVectorsPinTheWireForm() throws {
        let file = try loadVectorFile("code_state_vectors", as: CodeStateFile.self)
        #expect(!file.vectors.isEmpty)

        let encoder = JSONEncoder()
        let decoder = JSONDecoder()
        var failures: [String] = []
        let knownCodes = Set(file.vectors.filter { $0.state == "known" }.map(\.code))
        for v in file.vectors {
            let state: LatticeCodeState
            switch v.state {
            case "malformed": state = .malformed(v.code)
            case "known": state = .known(v.code)
            case "pending": state = .pending(v.code)
            default:
                failures.append("\(v.id): unknown state tag \(v.state)")
                continue
            }
            let expectedClass: LatticeCodeState =
                LatticeCodeGrammar.isWellFormed(v.code) ? state : .malformed(v.code)
            let classified = EideticLib.classifyLatticeCode(v.code, knownCodes: knownCodes)
            if classified != expectedClass {
                failures.append("\(v.id): classified \(classified) expected \(expectedClass)")
            }
            let encoded = try encoder.encode(state)
            let wire = try decoder.decode(CodeStateFile.Wire.self, from: encoded)
            if wire != v.wire {
                failures.append("\(v.id): encoded \(wire) expected \(v.wire)")
            }
            let wireData = try JSONEncoder().encode(
                [ "state": v.wire.state, "code": v.wire.code ])
            if try decoder.decode(LatticeCodeState.self, from: wireData) != state {
                failures.append("\(v.id): wire object did not decode to \(state)")
            }
        }
        #expect(
            failures.isEmpty,
            "Wire-form conformance FAILED:\n\(failures.joined(separator: "\n"))"
        )
    }

    /// An unknown `state` tag is a decoding error, not a silent default.
    @Test("code state decoding rejects an unknown tag")
    func codeStateDecodingRejectsAnUnknownTag() {
        let json = Data(#"{"state":"resolved","code":"540"}"#.utf8)
        #expect(throws: DecodingError.self) {
            _ = try JSONDecoder().decode(LatticeCodeState.self, from: json)
        }
    }
}
