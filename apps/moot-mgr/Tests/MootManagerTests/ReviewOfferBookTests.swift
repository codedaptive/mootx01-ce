import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewOfferBookTests {
    private func session(_ input: String) throws -> ReviewSessionPayload {
        try JSONDecoder().decode(ReviewSessionPayload.self, from: Data(input.utf8))
    }
    private let morning = #"{"id":"11111111-1111-1111-1111-111111111111","kind":"morning","generatedAt":"now","sourceEstateState":"ready","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}"#
    private let next = #"{"id":"22222222-2222-2222-2222-222222222222","kind":"morning","generatedAt":"now","sourceEstateState":"ready","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}"#
    private let weekly = #"{"id":"33333333-3333-3333-3333-333333333333","kind":"weekly","generatedAt":"now","sourceEstateState":"ready","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}"#

    @Test func recordsReplacesClearsAndBeginWriteDrops() throws {
        let book = ReviewOfferBook()
        book.record(kind: "morning", session: try session(morning), readAt: book.readStart())
        book.record(kind: "weekly", session: try session(weekly), readAt: book.readStart())
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111")?.sessionId == "11111111-1111-1111-1111-111111111111")
        #expect(book.offer(forSession: "33333333-3333-3333-3333-333333333333")?.sessionId == "33333333-3333-3333-3333-333333333333")
        book.record(kind: "morning", session: try session(next), readAt: book.readStart())
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111") == nil)
        #expect(book.offer(forSession: "22222222-2222-2222-2222-222222222222")?.sessionId == "22222222-2222-2222-2222-222222222222")
        book.clear(kind: "morning", readAt: book.readStart())
        #expect(book.offer(forSession: "22222222-2222-2222-2222-222222222222") == nil)
        #expect(book.offer(forSession: "33333333-3333-3333-3333-333333333333") != nil)
        book.beginWrite()
        #expect(book.offer(forSession: "33333333-3333-3333-3333-333333333333") == nil)
        book.endWrite()
    }

    @Test func riderClearDropsOfferAtMatchingGeneration() throws {
        let book = ReviewOfferBook()
        book.record(kind: "morning", session: try session(morning), readAt: book.readStart())
        let read = book.readStart()
        book.clear(kind: "morning", readAt: read)
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111") == nil)
    }

    @Test func riderClearLeavesOtherKinds() throws {
        let book = ReviewOfferBook()
        book.record(kind: "morning", session: try session(morning), readAt: book.readStart())
        book.record(kind: "weekly", session: try session(weekly), readAt: book.readStart())
        book.clear(kind: "morning", readAt: book.readStart())
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111") == nil)
        #expect(book.offer(forSession: "33333333-3333-3333-3333-333333333333")?.sessionId == "33333333-3333-3333-3333-333333333333")
    }

    @Test func riderClearFromBeforeWritePreservesNewOffer() throws {
        let book = ReviewOfferBook()
        let oldRead = book.readStart()
        book.beginWrite()
        book.endWrite()
        book.record(kind: "morning", session: try session(morning), readAt: book.readStart())
        book.clear(kind: "morning", readAt: oldRead)
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111")?.sessionId == "11111111-1111-1111-1111-111111111111")
    }

    @Test func riderClearFromDuringWritePreservesNewOffer() throws {
        let book = ReviewOfferBook()
        book.beginWrite()
        let read = book.readStart()
        #expect(read == nil)
        book.endWrite()
        book.record(kind: "morning", session: try session(morning), readAt: book.readStart())
        book.clear(kind: "morning", readAt: read)
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111")?.sessionId == "11111111-1111-1111-1111-111111111111")
    }

    @Test func riderClearDuringWriteLeavesWriteInFlight() throws {
        let book = ReviewOfferBook()
        let read = book.readStart()
        book.beginWrite()
        book.clear(kind: "morning", readAt: read)
        #expect(book.readStart() == nil)
        book.endWrite()
        book.record(kind: "morning", session: try session(morning), readAt: book.readStart())
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111")?.sessionId == "11111111-1111-1111-1111-111111111111")
    }

    @Test func readStartedBeforeWriteCannotRecordAfterItEnds() throws {
        let book = ReviewOfferBook()
        let read = book.readStart()
        #expect(read != nil)
        book.beginWrite()
        book.endWrite()
        book.record(kind: "morning", session: try session(morning), readAt: read)
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111") == nil)
    }

    @Test func readStartedDuringWriteCannotRecordAfterItEnds() throws {
        let book = ReviewOfferBook()
        book.beginWrite()
        let read = book.readStart()
        #expect(read == nil)
        book.endWrite()
        book.record(kind: "morning", session: try session(morning), readAt: read)
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111") == nil)
    }

    @Test func readAfterWriteEndsRecords() throws {
        let book = ReviewOfferBook()
        book.beginWrite()
        book.endWrite()
        let read = book.readStart()
        #expect(read != nil)
        book.record(kind: "morning", session: try session(morning), readAt: read)
        #expect(book.offer(forSession: "11111111-1111-1111-1111-111111111111")?.sessionId == "11111111-1111-1111-1111-111111111111")
    }

    @Test func overlappingWritesBlockReadsUntilBothEnd() {
        let book = ReviewOfferBook()
        book.beginWrite()
        book.beginWrite()
        #expect(book.readStart() == nil)
        book.endWrite()
        #expect(book.readStart() == nil)
        book.endWrite()
        #expect(book.readStart() != nil)
    }

    @Test func extraEndDoesNotUndercountNextWrite() {
        let book = ReviewOfferBook()
        book.endWrite()
        book.beginWrite()
        #expect(book.readStart() == nil)
        book.endWrite()
        #expect(book.readStart() != nil)
    }
}
