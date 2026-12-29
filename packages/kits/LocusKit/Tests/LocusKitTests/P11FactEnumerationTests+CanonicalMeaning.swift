// P11FactEnumerationTests+CanonicalMeaning.swift
// The P11FactEnumerationTests queries that keep a fact's canonical meaning:
// positive birthdays, negative and hypothetical assertions, employment history.

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

extension P11FactEnumerationTests {

    @Test("positive birthday enumeration preserves precision, evidence, and independent work coverage")
    func positiveBirthdayQueryExcludesNegativeAndHypotheticalRows() async throws {
        let seeded = try await seedEstate()
        let expectedCoverage = FactCoverage(eligibleSources: 13, completedWithFacts: 7,
            completedEmpty: 1, filteredNegative: 0, partial: 1, rejected: 1,
            failed: 1, unsupported: 1, deferred: 1, legacyUnknown: 0, complete: false)
        let page = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            shapeID: "birthday", predicateIDs: ["birthday_on"], limit: 16),
            coverageResolver: { _ in expectedCoverage })
        #expect(Set(page.facts.map { $0.canonicalValue.normalizedValue }) ==
            ["--06-20", "--03-14", "--07-04", "2026-02"])
        let monthOnly = try #require(page.facts.first { $0.canonicalValue.normalizedValue == "2026-02" })
        #expect(monthOnly.canonicalValue.temporalPrecision == .month)
        #expect(page.facts.allSatisfy { $0.canonicalValue.polarity == .positive })
        #expect(page.facts.allSatisfy { $0.source.currentState == .current && $0.source.evidenceAvailable })
        let attributed = try #require(page.facts.first { $0.fact.subject == "Bob" })
        #expect(attributed.canonicalValue.attribution == "Alice")
        #expect(attributed.canonicalValue.modality == .quoted)
        #expect(attributed.fact.evidenceQuote == "Alice said, \"Bob's birthday is July 4.\"")
        let unicodeEvidence = try #require(page.facts.first { $0.fact.subject == "Zoë" })
        #expect(unicodeEvidence.fact.evidenceEnd == unicodeEvidence.fact.evidenceQuote.unicodeScalars.count)
        #expect(unicodeEvidence.fact.evidenceEndUTF8Byte == unicodeEvidence.fact.evidenceQuote.utf8.count)
        #expect(page.enumerationComplete)
        #expect(page.coverage == expectedCoverage,
                "source-work completion remains independent from the three returned fact rows")
    }

    @Test("explicit assertion queries retain negative and hypothetical birthday meaning")
    func assertionKindAndPolarityQueriesDoNotRecastClaims() async throws {
        let seeded = try await seedEstate()
        let negative = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            shapeID: "birthday", predicateIDs: ["birthday_on"], assertionKinds: [.asserted],
            polarities: [.negative], modalities: [.factual], limit: 10))
        #expect(negative.facts.map { $0.canonicalValue.normalizedValue } == ["1988-05-02"])
        #expect(negative.facts.first?.canonicalValue.polarity == .negative)
        let hypothetical = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            shapeID: "birthday", predicateIDs: ["birthday_on"], assertionKinds: [.hypothesized],
            polarities: [.positive], modalities: [.hypothetical], limit: 10))
        #expect(hypothetical.facts.map { $0.canonicalValue.normalizedValue } == ["--04-09"])
        #expect(hypothetical.facts.first?.fact.assertionKind == .hypothesized)
        #expect(hypothetical.facts.first?.canonicalValue.modality == .hypothetical)
    }

    @Test("employment history preserves predicate meaning and current/superseded source context")
    func employmentHistoryUsesSourceStateWithoutTenseRewrite() async throws {
        let seeded = try await seedEstate()
        let query = FactQuery(catalogID: "fact-shapes-development-v1", shapeID: "work",
            predicateIDs: ["works_at", "has_role"], subject: "Jacke",
            sourceStates: [.current, .superseded], assertionKinds: [.asserted],
            polarities: [.positive], modalities: [.factual], limit: 10)
        let history = try await seeded.estate.queryFacts(query)
        #expect(Set(history.facts.map { "\($0.fact.predicate)=\($0.fact.object)" }) ==
            ["works_at=Acme", "has_role=designer", "works_at=Northstar", "has_role=researcher"])
        #expect(history.facts.allSatisfy { $0.fact.predicate == "works_at" || $0.fact.predicate == "has_role" })
        #expect(history.facts.first { $0.fact.object == "Acme" }?.source.currentState == .current)
        let old = try #require(history.facts.first { $0.fact.object == "Northstar" })
        #expect(old.source.currentState == .superseded)
        #expect(old.source.visibleSuccessorIDs == [try #require(seeded.sourceIDs["work-current"])])
        let oldOnly = try await seeded.estate.queryFacts(FactQuery(catalogID: query.catalogID,
            shapeID: query.shapeID, predicateIDs: query.predicateIDs, subject: query.subject,
            scope: .sourceIDs([old.source.sourceID]), sourceStates: [.superseded],
            assertionKinds: query.assertionKinds, polarities: query.polarities,
            modalities: query.modalities, limit: 10))
        #expect(oldOnly.facts.count == 2 && oldOnly.facts.allSatisfy { $0.source.visibleSuccessorIDs.isEmpty },
                "source scope removes a denied successor ID from history context")
        let currentOnly = try await seeded.estate.queryFacts(FactQuery(catalogID: query.catalogID,
            shapeID: query.shapeID, predicateIDs: query.predicateIDs, subject: query.subject,
            sourceStates: [.current], assertionKinds: query.assertionKinds,
            polarities: query.polarities, modalities: query.modalities, limit: 10))
        #expect(Set(currentOnly.facts.map { "\($0.fact.predicate)=\($0.fact.object)" }) ==
            ["works_at=Acme", "has_role=designer"],
                "filtering source states must happen before enumeration")
        #expect(currentOnly.coverage == .unavailable,
                "missing extraction coverage remains legacy-unknown, not completed-empty")
    }
}
