// ReductionConformanceTests.swift
//
// The Swift half of the reduction conformance gate. The shared fixture
// Fixtures/reduction_vectors.json is read by this suite and by the Rust test
// rust/tests/reduction_conformance.rs, which resolves the same file as
// CARGO_MANIFEST_DIR/../Tests/NeuronKitTests/Fixtures/reduction_vectors.json.
// Both ports build the same ReductionCandidate set from the fixture's candidate
// rows, reduce each case's composition at the case's limit, and assert that the
// ranked id list equals the case's expected_order.
//
// What the gate asserts, and what it deliberately does not:
//   - ORDER only, with no score tolerance. The fixture records ranked id lists,
//     not per-candidate scores, and the Rust twin asserts order only.
//   - One test per fixture case, so a divergence names the composition that
//     broke. A case added to the fixture is picked up without a code change.
//   - Fail, not skip, on an unknown composition. The Rust twin skips a
//     composition its build does not know. CompositionGrid.named(_:) degrades an
//     unknown name to `text`, so the Swift gate checks membership first and
//     fails if the name is absent.
//
// Hamming. The Swift RecallScoreVector carries an explicit integer
// hammingDistance, defaulting to the -1 sentinel. Rust carries no such field and
// derives the distance from the vector column instead. The fixture's contract is
// that both ports build identical candidates, so the builder below performs the
// same derivation. No fixture case reads the hamming term today.

import Foundation
import Testing
import GeniusLocusKit
@testable import NeuronKit

/// The fixture document, decoded from Fixtures/reduction_vectors.json. The
/// fixture's `_comment` key is not declared here, so the decoder ignores it.
fileprivate struct ReductionFixture: Decodable, Sendable {
    let candidates: [ReductionFixtureCandidate]
    let cases: [ReductionFixtureCase]
}

/// One candidate row. Snake_case JSON keys map through explicit CodingKeys.
fileprivate struct ReductionFixtureCandidate: Decodable, Sendable {
    let id: String
    let content: String
    let room: String
    let udcCode: String
    let dense: Float
    let vector: Float
    let coOccurrence: Float
    let bm25: Float
    let isCurrentlyBelieved: Bool
    let coarseRank: Int

    enum CodingKeys: String, CodingKey {
        case id, content, room, dense, vector, bm25
        case udcCode = "udc_code"
        case coOccurrence = "co_occurrence"
        case isCurrentlyBelieved = "is_currently_believed"
        case coarseRank = "coarse_rank"
    }
}

/// One composition case: the query, the limit, and the ranked id list the
/// reduce must return. The display name is the case name, so each test reads
/// as the case it checks.
fileprivate struct ReductionFixtureCase: Decodable, Sendable, CustomTestStringConvertible {
    let name: String
    let composition: String
    let query: String
    let limit: Int
    let expectedOrder: [String]

    enum CodingKeys: String, CodingKey {
        case name, composition, query, limit
        case expectedOrder = "expected_order"
    }

    var testDescription: String { name }
}

@Suite("Reduction conformance: shared fixture, Swift and Rust rank-identical")
struct ReductionConformanceTests {

    /// The shared fixture, in the package's Tests tree. Resolved from this source
    /// file's path, the same way LensVectorConformanceTests reads lens_vectors.json.
    fileprivate static var fixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/reduction_vectors.json")
    }

    /// Decodes the fixture. Throws on a missing or malformed file, so a broken
    /// fixture fails the gate instead of passing it with zero cases.
    fileprivate static func loadFixture() throws -> ReductionFixture {
        let data = try Data(contentsOf: fixtureURL)
        return try JSONDecoder().decode(ReductionFixture.self, from: data)
    }

    /// The cases the per-case tests run. An unreadable fixture yields an empty
    /// list here, and `fixtureLoadsWithCases` fails on that, so an empty list
    /// cannot pass silently.
    fileprivate static let fixtureCases: [ReductionFixtureCase] =
        (try? loadFixture().cases) ?? []

    /// Mirrors Rust's `HammingDistance::hamming_distance`: the integer distance is
    /// recovered from the vector column as round(256 - vector * 256), clamped to
    /// 0...256. NaN maps to 0, matching Rust's saturating `as i32` cast.
    fileprivate static func hammingDistance(fromSimilarity vector: Float) -> Int {
        let d = (256.0 - Double(vector) * 256.0).rounded()
        if d.isNaN { return 0 }
        return Int(min(max(d, 0), 256))
    }

    /// Builds the ReductionCandidate a fixture row describes, field for field as
    /// the Rust builder does. qid and udcFacets stay unset. Event and filed times
    /// stay nil. span and cross are not scored. final equals the vector column.
    /// precisionScore keeps its default of 0, since the fold sets it.
    fileprivate static func candidate(from spec: ReductionFixtureCandidate) -> NeuronKit.ReductionCandidate {
        NeuronKit.ReductionCandidate(
            id: spec.id,
            content: spec.content,
            room: spec.room,
            score: RecallScoreVector(
                locus: 0,
                bm25: spec.bm25,
                vector: spec.vector,
                fieldFit: 0,
                coOccurrence: spec.coOccurrence,
                temporal: 0,
                graph: 0,
                preference: 0,
                redundancyPenalty: 0,
                final: spec.vector,
                hammingDistance: hammingDistance(fromSimilarity: spec.vector),
                dense: spec.dense,
                span: .nan,
                cross: .nan
            ),
            udcCode: spec.udcCode,
            udcFacets: nil,
            coarseRank: spec.coarseRank,
            eventTime: nil,
            filedAt: nil,
            isCurrentlyBelieved: spec.isCurrentlyBelieved
        )
    }

    // MARK: - Fixture

    @Test("the shared fixture loads, with candidates and at least one composition case")
    func fixtureLoadsWithCases() throws {
        let fixture = try Self.loadFixture()
        #expect(!fixture.candidates.isEmpty, "the fixture declares no candidates")
        #expect(!fixture.cases.isEmpty,
                "the fixture declares no composition cases, so the per-case gate would pass vacuously")
    }

    // MARK: - Per-case rank identity

    @Test("reduce ranks the fixture case in its recorded order",
          arguments: ReductionConformanceTests.fixtureCases)
    fileprivate func caseRanksInRecordedOrder(_ fixtureCase: ReductionFixtureCase) throws {
        let fixture = try Self.loadFixture()
        let candidates = fixture.candidates.map(Self.candidate(from:))

        // Fail on an unknown composition. CompositionGrid.named(_:) would
        // otherwise degrade to `text` and compare the wrong recipe.
        #expect(NeuronKit.CompositionGrid.names.contains(fixtureCase.composition),
                "case '\(fixtureCase.name)': composition '\(fixtureCase.composition)' is not in the Swift grid")

        let composition = NeuronKit.CompositionGrid.named(fixtureCase.composition)
        let query = NeuronKit.ReductionQuery(text: fixtureCase.query)
        let ranked = NeuronKit.reduce(
            composition: composition,
            query: query,
            candidates: candidates,
            limit: fixtureCase.limit
        )
        let order = ranked.map(\.id)
        #expect(order == fixtureCase.expectedOrder,
                "case '\(fixtureCase.name)' (composition '\(fixtureCase.composition)') produced rank order \(order), expected \(fixtureCase.expectedOrder) — Swift/Rust reduction divergence")
    }
}
