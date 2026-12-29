// P11FactEnumerationTests+FilteredPaging.swift
// The filtered-paging tests of P11FactEnumerationTests: the event-time
// window and the legacy typed filters, each applied before paging and bound to the cursor.

import CryptoKit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

extension P11FactEnumerationTests {

    /// The event-time window selects facts by `filedAt`, inclusive at both
    /// ends, before paging: every page holds only facts inside the window, the
    /// pages together hold exactly them, and a cursor issued under one window
    /// is refused under another.
    @Test("the event window selects facts before paging and binds the cursor")
    func eventWindowSelectsBeforePaging() async throws {
        let seeded = try await seedEstate(timeStep: 1)
        func query(after: Date? = nil, before: Date? = nil, limit: Int = 1000, cursor: String? = nil) -> FactQuery {
            FactQuery(catalogID: "fact-shapes-development-v1",
                      predicateIDs: ["birthday_on", "lives_in", "works_at", "has_role"],
                      sourceStates: [.current, .superseded], assertionKinds: [.asserted, .hypothesized],
                      polarities: [.positive, .negative, .unknown], modalities: [.factual, .quoted, .hypothetical, .uncertain],
                      limit: limit, cursor: cursor, eventAfter: after, eventBefore: before)
        }
        let all = try await seeded.estate.queryFacts(query()).facts
        let times = Array(Set(all.map(\.fact.filedAt))).sorted()
        #expect(times.count >= 3, "the fixture files facts at three or more instants")
        let after = times[1], before = times[times.count - 2]
        let inside = Set(all.filter { $0.fact.filedAt >= after && $0.fact.filedAt <= before }.map(\.fact.id))
        // Two or more facts inside, so a limit-1 page always issues a cursor and
        // the cursor-binding check below always runs.
        #expect(inside.count >= 2 && inside.count < all.count)
        var paged = Set<String>()
        var cursor: String?
        while true {
            let page = try await seeded.estate.queryFacts(query(after: after, before: before, limit: 1, cursor: cursor))
            #expect(page.facts.count <= 1)
            for record in page.facts {
                #expect(record.fact.filedAt >= after && record.fact.filedAt <= before, "\(record.fact.id) is outside the window")
                #expect(paged.insert(record.fact.id).inserted, "\(record.fact.id) paged twice")
            }
            if page.enumerationComplete { break }
            cursor = page.nextCursor
        }
        #expect(paged == inside, "the pages hold exactly the facts inside the window")
        let since = try await seeded.estate.queryFacts(query(after: times[times.count - 1])).facts
        #expect(!since.isEmpty && since.allSatisfy { $0.fact.filedAt == times[times.count - 1] })
        let until = try await seeded.estate.queryFacts(query(before: times[0])).facts
        #expect(!until.isEmpty && until.allSatisfy { $0.fact.filedAt == times[0] })
        let first = try await seeded.estate.queryFacts(query(after: after, before: before, limit: 1))
        let next = try #require(first.nextCursor, "two facts inside a limit-1 window issue a cursor")
        do {
            _ = try await seeded.estate.queryFacts(query(after: after.addingTimeInterval(-1), before: before, limit: 1, cursor: next))
            Issue.record("a cursor issued under one window must not page another")
        } catch FactQueryError.invalidCursor { }
    }

    @Test("legacy typed filters apply before pagination and remain bound to the cursor")
    func legacyFiltersPrecedeCanonicalPage() async throws {
        let seeded = try await seedEstate()
        let all = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["birthday_on"], limit: 16))
        let target = try #require(all.facts.last)
        #expect(all.facts.count > 1)
        let filtered = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["birthday_on"], limit: 1, textQuery: "BIRTHDAY_ON",
            object: target.fact.object, predicate: "birthday_on"))
        #expect(filtered.facts.map { $0.fact.id } == [target.fact.id])
        #expect(filtered.enumerationComplete)
        let first = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
            predicateIDs: ["birthday_on"], limit: 1))
        let cursor = try #require(first.nextCursor)
        do {
            _ = try await seeded.estate.queryFacts(FactQuery(catalogID: "fact-shapes-development-v1",
                predicateIDs: ["birthday_on"], limit: 1, cursor: cursor, textQuery: "birthday_on"))
            Issue.record("changed legacy query must invalidate the page cursor")
        } catch FactQueryError.invalidCursor { }
    }
}
