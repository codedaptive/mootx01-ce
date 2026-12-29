// FDCMatcherBuildParityTests.swift — the FDCMatcher build must intern and index
// exactly what the shared fixture `rust/tests/fixtures/fdc_matcher_build_parity.json`
// says.
//
// The same fixture is asserted by the Rust port in
// `rust/src/fdc_matcher_build_tests.rs`, so both ports agree on one table of term
// ids, source-owned term ids and own-idf values.
//
// Every term in the fixture is NFC. Swift String equality follows canonical
// equivalence, while Rust compares bytes. Only NFC input keeps the two ports in
// agreement: a canonically-equivalent but byte-different term would match in
// Swift and miss in Rust. The NFC precondition is checked below on the UTF-8
// bytes, because `==` on Swift Strings would report an NFD term as equal to its
// NFC form and hide the problem.

import Foundation
import Testing
@testable import LatticeLib

@Suite("FDCMatcher build parity (shared Rust-semantics fixture)")
struct FDCMatcherBuildParityTests {

    /// The fields of `fdc_matcher_build_parity.json` that this test reads. The
    /// fixture's `description` key is ignored by the decoder.
    private struct Fixture: Decodable {
        let signatures: [String: [String]]
        let sourceSignatures: [String: SourceLists]
        let expected: Expected

        enum CodingKeys: String, CodingKey {
            case signatures
            case sourceSignatures = "source_signatures"
            case expected
        }

        struct SourceLists: Decodable {
            let label: [String]
            let alias: [String]
            let title: [String]
            let article: [String]
        }

        struct SourceIDLists: Decodable {
            let label: [Int]
            let alias: [Int]
            let title: [Int]
            let article: [Int]
        }

        struct Expected: Decodable {
            let termToID: [String: Int]
            let sourceTermIDs: [String: SourceIDLists]
            let ownN: Int
            let ownDF: [String: Int]
            let droppedSourceOnlyTerms: [String]

            enum CodingKeys: String, CodingKey {
                case termToID = "term_to_id"
                case sourceTermIDs = "source_term_ids"
                case ownN = "own_n"
                case ownDF = "own_df"
                case droppedSourceOnlyTerms = "dropped_source_only_terms"
            }
        }
    }

    /// Resolves the fixture the same way `FDCConformanceTests` does. Three
    /// directory levels up from this file reach the LatticeLib package root, and
    /// the fixture lives under `rust/tests/fixtures/`, which both ports read.
    private func fixtureURL(sourceFile: String = #filePath) -> URL {
        URL(fileURLWithPath: sourceFile)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("rust/tests/fixtures/fdc_matcher_build_parity.json")
    }

    @Test("init interns signature terms only; ids, source ids and own idf match the fixture")
    func buildMatchesFixture() throws {
        let url = fixtureURL()
        let data = try #require(
            try? Data(contentsOf: url),
            "fdc_matcher_build_parity.json must be readable at \(url.path)")
        let fixture = try JSONDecoder().decode(Fixture.self, from: data)
        let expected = fixture.expected

        // The fixture's inputs, converted to the shapes the public init takes.
        // The source lists in the JSON hold no duplicates, so Set conversion
        // drops nothing.
        let signatures: [String: Set<String>] = fixture.signatures.mapValues { Set($0) }
        var sourceSignatures: [String: FDCSignatureSources] = [:]
        for (code, lists) in fixture.sourceSignatures {
            sourceSignatures[code] = FDCSignatureSources(
                label: Set(lists.label), alias: Set(lists.alias),
                title: Set(lists.title), article: Set(lists.article))
        }

        // Fixture integrity. These guard the premises the assertions below rely
        // on, so a bad fixture fails here and not as a confusing matcher mismatch.
        let allFixtureTerms: Set<String> = Set(signatures.values.flatMap { $0 })
            .union(fixture.sourceSignatures.values.flatMap {
                $0.label + $0.alias + $0.title + $0.article
            })
        for term in allFixtureTerms {
            // String == hides NFD, so compare the UTF-8 bytes against the NFC form.
            #expect(
                Array(term.utf8) == Array(term.precomposedStringWithCanonicalMapping.utf8),
                "fixture term \(term.debugDescription) must be NFC")
        }
        #expect(
            Set(expected.ownDF.keys).isSubset(of: Set(expected.termToID.keys)),
            "every own_df term must appear in term_to_id, or the own-idf loop below misses it")
        #expect(
            sourceSignatures.count == expected.ownN,
            "own_n must equal the number of codes with a source entry")

        // Frame and lexicon are not read by any build phase; they only satisfy
        // the init. Codes are sorted so the frame is deterministic.
        let frame = FDCFrame(
            frameVersion: "t",
            codes: signatures.keys.sorted().map { FDCEntry(code: $0, label: $0) })
        let matcher = FDCMatcher(
            lexicon: CanonicalizationLexicon(version: "t", language: "en", entries: [:]),
            frame: frame,
            signatures: signatures,
            sourceSignatures: sourceSignatures,
            stopThreshold: 1)

        // 1. Interning. Only signature terms take ids, in ascending byte order.
        //    Source-only terms have no id and do not shift the ids of other terms.
        #expect(
            matcher.termToID == expected.termToID,
            "termToID must equal the fixture term_to_id exactly (keys and ids)")
        for term in expected.droppedSourceOnlyTerms {
            #expect(
                matcher.termToID[term] == nil,
                "source-only term \(term.debugDescription) must have no id")
        }

        // 2. Source-owned id lists, per code and per list. A dropped term is
        //    absent from its list, so the list is shorter, not padded.
        #expect(
            Set(matcher.sourceTermIDs.keys) == Set(expected.sourceTermIDs.keys),
            "sourceTermIDs must have exactly the fixture's source codes")
        for (code, want) in expected.sourceTermIDs {
            let got = matcher.sourceTermIDs[code]
            #expect(got?.label == want.label, "sourceTermIDs[\(code)].label")
            #expect(got?.alias == want.alias, "sourceTermIDs[\(code)].alias")
            #expect(got?.title == want.title, "sourceTermIDs[\(code)].title")
            #expect(got?.article == want.article, "sourceTermIDs[\(code)].article")
        }

        // 3. Own idf. A term in own_df has idf ln(own_n / own_df). It is compared
        //    by bit pattern, so -0.0 and 0.0 are not merged. A term absent from
        //    own_df has no own idf, and ownIDFByID has no keys beyond the fixture's.
        var expectedOwnIDFIDs = Set<Int>()
        for (term, id) in expected.termToID {
            if let df = expected.ownDF[term] {
                expectedOwnIDFIDs.insert(id)
                let want = Foundation.log(Double(expected.ownN) / Double(df))
                #expect(
                    matcher.ownIDFByID[id]?.bitPattern == want.bitPattern,
                    "ownIDFByID[\(id)] for \(term.debugDescription) must bit-equal ln(\(expected.ownN) / \(df))")
            } else {
                #expect(
                    matcher.ownIDFByID[id] == nil,
                    "term \(term.debugDescription) is not in own_df, so it must have no own idf")
            }
        }
        #expect(
            Set(matcher.ownIDFByID.keys) == expectedOwnIDFIDs,
            "ownIDFByID must have keys only for terms that appear in own_df")
    }
}
