import Foundation
import Testing
@testable import FactExtractionKit

private struct P11CanonicalFixture: Decodable {
    struct Entry: Decodable {
        let key: String
        let candidate: FactCandidate
        let polarity: CanonicalFactPolarity
        let modality: CanonicalFactModality
        let attribution: String?
        let outcome: String
        let normalizedValue: String?
        let precision: String?
        let shapeID: String?
    }
    let entries: [Entry]

    static func load() throws -> Self {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/p11_canonical_facts.json")
        let base = try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
        let calendar = try JSONDecoder().decode(Self.self, from: Data(contentsOf: url.deletingLastPathComponent().appendingPathComponent("p11_calendar_facts.json")))
        return Self(entries: base.entries + calendar.entries)
    }
}

@Suite("P11 canonical fact normalization")
struct P11CanonicalFactNormalizerTests {
    @Test("shared birthday, assertion and work rows preserve typed meaning")
    func fixtureCandidatesNormalizeWithoutInventingMeaning() throws {
        let fixture = try P11CanonicalFixture.load()
        #expect(FactShapeCatalog.catalogID == "fact-shapes-development-v1")
        #expect(FactShapeCatalog.shape(id: "birthday")?.predicates.contains("birthday_on") == true)
        #expect(FactShapeCatalog.shape(forPredicate: "works_at")?.id == "work")

        for entry in fixture.entries {
            let input = CanonicalFactInput(candidate: entry.candidate, polarity: entry.polarity,
                modality: entry.modality, attribution: entry.attribution)
            switch CanonicalFactNormalizer.normalize(input) {
            case .accepted(let value):
                #expect(entry.outcome == "accepted", "\(entry.key) should be rejected")
                #expect(value.normalizedValue == entry.normalizedValue)
                #expect(value.temporalPrecision?.rawValue == entry.precision)
                #expect(value.shapeID == entry.shapeID)
                #expect(value.predicateID == entry.candidate.predicate)
                #expect(value.assertionKind == entry.candidate.assertionKind)
                #expect(value.polarity.rawValue == entry.polarity.rawValue)
                #expect(value.modality.rawValue == entry.modality.rawValue)
                #expect(value.attribution == entry.attribution)
                #expect(value.catalogDigest == FactShapeCatalog.digest)
                #expect(value.payloadVersion == 1)
            case .rejected(let rejection):
                #expect(rejection.rawValue == entry.outcome, "\(entry.key) rejection category")
            }
        }
    }

    @Test("partial dates keep unknown years and unsupported or invalid dates are rejected")
    func partialDatePrecisionAndStrictRejection() throws {
        let fixture = try P11CanonicalFixture.load()
        let current = try #require(fixture.entries.first { $0.key == "birthday-current" })
        let unknownYear = try #require(fixture.entries.first { $0.key == "birthday-unknown-year" })
        #expect(current.normalizedValue == "--06-20" && current.precision == "monthDay")
        #expect(unknownYear.normalizedValue == "--03-14" && unknownYear.precision == "monthDay")
        let invalid = try #require(fixture.entries.first { $0.key == "birthday-invalid-calendar" })
        let unsupported = try #require(fixture.entries.first { $0.key == "unsupported-predicate" })
        if case .rejected(let rejection) = CanonicalFactNormalizer.normalize(
            CanonicalFactInput(candidate: invalid.candidate)) {
            #expect(rejection == .invalidCalendarValue)
        } else { #expect(Bool(false), "invalid calendar values must stay unresolved") }
        if case .rejected(let rejection) = CanonicalFactNormalizer.normalize(
            CanonicalFactInput(candidate: unsupported.candidate)) {
            #expect(rejection == .unsupportedPredicate)
        } else { #expect(Bool(false), "unsupported predicates are not repaired") }
    }
}
