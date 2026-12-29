// ScoreOrderingTests+SubjectOrdering.swift
// ScoreOrderingTests: gates 2 to 5, subject order, cross-estate determinism, payload score and the cross-port fixture (suite declared in ScoreOrderingTests.swift).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitTestSupport
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory

extension ScoreOrderingTests {
    // MARK: - 2. Subject ordering

    /// Equal-scored items appear in subject-ascending order.
    ///
    /// Three identical-content drawers with subjects "cc-gamma", "aa-alpha",
    /// "bb-beta" are recalled with limit=10. All three get equal final scores.
    /// The presentation comparator sorts by (score DESC, subject ASC), so the
    /// order must be aa-alpha, bb-beta, cc-gamma regardless of capture order or
    /// UUID draw. A revert to UUID or insertion ordering would produce a different
    /// ordering and fail this gate.
    @Test
    func equalScoredItemsReturnInSubjectAscendingOrder() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "subject-order")
        defer { Task { try? await kit.close(handle) } }

        // Capture in reverse subject-alphabetical order to prove insertion order
        // does not influence the result.
        for subject in ["cc-gamma", "aa-alpha", "bb-beta"] {
            _ = try await kit.capture(
                handle,
                frame(
                    content: "score-ordering-subject-order identical content gamma",
                    subject: subject),
                mode: .impatient, now: Self.writeInstant)
        }

        let result = try await kit.recall(
            handle,
            recallRequest(
                query: "score-ordering-subject-order identical content",
                limit: 10), now: Self.writeInstant)

        let subjects = result.hits.compactMap { $0.drawer?.subject }

        // The estate is provisioned with a KnowledgeWork profile which seeds wing
        // charter hint drawers. Those score lower than the three identical-content
        // items which directly match the query. Filter to the test-item subjects so
        // the ordering assertion is not perturbed by charter hits.
        let testSubjects = ["aa-alpha", "bb-beta", "cc-gamma"]
        let filteredSubjects = subjects.filter { testSubjects.contains($0) }

        #expect(
            filteredSubjects == testSubjects,
            "equal-scored hits must be ordered by subject ASC; test items in result: \(filteredSubjects), full result: \(subjects)")
    }

    // MARK: - 3. Cross-estate determinism

    /// Two same-recipe estates (different UUID draws) return the same result set
    /// and order for the same query, keyed by (score, subject).
    ///
    /// This is the 12/25 class from the study: before this contract, UUID-influenced
    /// tie-breaking made cross-estate ranking non-reproducible. Subjects are
    /// deterministic keys; if both estates return the same subject order, UUID has
    /// no influence on the output.
    @Test
    func crossEstateDeterminism() async throws {
        let subjects = ["sub-one", "sub-two", "sub-three"]
        let content = "determinism-cross-estate identical phrase content"
        let query = "determinism-cross-estate identical phrase"

        // Estate A
        let (kitA, handleA) = try await provision(ownerSuffix: "determinism-a")
        defer { Task { try? await kitA.close(handleA) } }
        for subject in subjects {
            _ = try await kitA.capture(handleA, frame(content: content, subject: subject), mode: .impatient, now: Self.writeInstant)
        }
        let resultA = try await kitA.recall(handleA, recallRequest(query: query, limit: 10), now: Self.writeInstant)
        let subjectsA = resultA.hits.compactMap { $0.drawer?.subject }

        // Estate B — identical recipe, fresh UUID draw.
        let (kitB, handleB) = try await provision(ownerSuffix: "determinism-b")
        defer { Task { try? await kitB.close(handleB) } }
        for subject in subjects {
            _ = try await kitB.capture(handleB, frame(content: content, subject: subject), mode: .impatient, now: Self.writeInstant)
        }
        let resultB = try await kitB.recall(handleB, recallRequest(query: query, limit: 10), now: Self.writeInstant)
        let subjectsB = resultB.hits.compactMap { $0.drawer?.subject }

        // Both estates are provisioned with a KnowledgeWork profile which seeds wing
        // charter hint drawers. Filter to the test-item subjects so the cross-estate
        // assertion is not perturbed by charter hits that also appear in both estates.
        let filteredA = subjectsA.filter { subjects.contains($0) }
        let filteredB = subjectsB.filter { subjects.contains($0) }

        #expect(
            filteredA == filteredB,
            "cross-estate results must be identical when (content, subject) recipe is the same; A=\(filteredA), B=\(filteredB)")

        // Both must include all three test subjects.
        #expect(
            !filteredA.isEmpty,
            "estate A must return at least one hit matching the test subjects")
        #expect(
            filteredA.count == subjects.count,
            "estate A must return all \(subjects.count) subjects; got \(filteredA.count) from \(subjectsA)")
    }

    // MARK: - 4. Payload score

    /// Every recall hit carries a non-zero final score.
    ///
    /// The score travels as a suffix on the dense row rendered by AriaMcpKit
    /// (` · %.4f`). This gate verifies the upstream field is populated before
    /// the serialization step, ensuring the score does not silently drop.
    @Test
    func recallHitPayloadCarriesNonZeroScore() async throws {
        let (kit, handle) = try await provision(ownerSuffix: "payload-score")
        defer { Task { try? await kit.close(handle) } }

        _ = try await kit.capture(
            handle,
            frame(content: "score-payload-test canary alpha beta"),
            mode: .impatient, now: Self.writeInstant)

        let result = try await kit.recall(
            handle,
            recallRequest(query: "score-payload-test canary", limit: 5), now: Self.writeInstant)

        #expect(!result.hits.isEmpty, "estate must produce at least one hit")
        for hit in result.hits {
            #expect(
                hit.score.final > 0,
                "hit \(hit.id) must carry a non-zero final score; got \(hit.score.final)")
        }
    }

    // MARK: - 5. Cross-port fixture

    /// Reads Tests/Conformance/score_ordering_fixture.json and verifies the
    /// expected subject order against a live recall run.
    ///
    /// The same fixture is read by Rust score_ordering_parity.rs, making this
    /// a golden-pin-twin assertion: one fixture, two ports, same ordering property.
    ///
    /// The fixture pins two items with different relevance to the query; the
    /// higher-relevance item (repeating query terms) must score higher and appear
    /// first. This fails if score ordering is dropped or the score field is zeroed.
    @Test
    func crossPortFixtureSubjectOrderMatches() async throws {
        // --- Load fixture ---
        struct FixtureItem: Decodable {
            let content: String
            let subject: String
        }
        struct Fixture: Decodable {
            let query: String
            let items: [FixtureItem]
            let expected_subject_order: [String]
        }

        let url = scoreOrderingFixtureURL()
        let data = try Data(contentsOf: url)
        let fixture = try JSONDecoder().decode(Fixture.self, from: data)

        // --- Provision and populate ---
        let (kit, handle) = try await provision(ownerSuffix: "cross-port-fixture")
        defer { Task { try? await kit.close(handle) } }

        for item in fixture.items {
            _ = try await kit.capture(
                handle,
                frame(content: item.content, subject: item.subject),
                mode: .impatient, now: Self.writeInstant)
        }

        let result = try await kit.recall(
            handle,
            recallRequest(query: fixture.query, limit: 20), now: Self.writeInstant)

        let subjects = result.hits.compactMap { $0.drawer?.subject }

        // Verify every expected item is present.
        for expectedSubject in fixture.expected_subject_order {
            #expect(
                subjects.contains(expectedSubject),
                "expected subject '\(expectedSubject)' missing from result; got \(subjects)")
        }

        // Verify the order of expected items matches the fixture.
        // Filter result subjects to only those listed in the fixture, preserving
        // the relative order from the result. This accommodates estates that may
        // return extra items without breaking the ordering assertion.
        let filteredSubjects = subjects.filter { fixture.expected_subject_order.contains($0) }
        #expect(
            filteredSubjects == fixture.expected_subject_order,
            "expected subject order \(fixture.expected_subject_order), got \(filteredSubjects)")
    }
}
