import Testing
@testable import MootManager

@Suite struct TransferOffersTests {
    @Test func recordReplacesAndEmptyRecordOnlyAffectsItsKey() {
        let book = TransferOffers()
        let read = book.readStart()
        book.record(.importPlan, ids: ["old"], readAt: read)
        book.record(.exportScopes, ids: ["scope"], readAt: read)
        book.record(.importPlan, ids: ["new"], readAt: read)
        #expect(!book.offers(.importPlan, "old"))
        #expect(book.offers(.importPlan, "new"))
        book.record(.importPlan, ids: [], readAt: read)
        #expect(!book.offers(.importPlan, "new"))
        #expect(book.offers(.exportScopes, "scope"))
    }

    @Test func beginWriteDropsAllOffersAndStaleReadsCannotRecordOrClear() {
        let book = TransferOffers()
        let old = book.readStart()
        for key: TransferOfferKey in [.importPlan, .exportScopes, .exportPlan, .job] {
            book.record(key, ids: ["old"], readAt: old)
        }
        let write = book.beginWrite()
        for key: TransferOfferKey in [.importPlan, .exportScopes, .exportPlan, .job] {
            #expect(!book.offers(key, "old"))
        }
        #expect(book.readStart() == nil)
        book.record(.importPlan, ids: ["during"], readAt: old)
        book.endWrite(recording: .job, ids: ["job"], startedAt: write)
        book.record(.importPlan, ids: ["stale"], readAt: old)
        book.record(.job, ids: [], readAt: old)
        #expect(!book.offers(.importPlan, "during"))
        #expect(!book.offers(.importPlan, "stale"))
        #expect(book.offers(.job, "job"))
    }

    @Test func readStartedDuringWriteCannotRecordAfterWriteEnds() {
        let book = TransferOffers()
        let write = book.beginWrite()
        let read = book.readStart()
        #expect(read == nil)
        book.endWrite(recording: .job, ids: ["job"], startedAt: write)
        book.record(.importPlan, ids: ["plan"], readAt: read)
        book.record(.job, ids: [], readAt: read)
        #expect(!book.offers(.importPlan, "plan"))
        #expect(book.offers(.job, "job"))
    }

    @Test func overlappingWritesOnlyLatestGenerationRecords() {
        let book = TransferOffers()
        let first = book.beginWrite()
        let second = book.beginWrite()
        book.endWrite(recording: .job, ids: ["stale"], startedAt: first)
        #expect(book.readStart() == nil)
        #expect(!book.offers(.job, "stale"))
        book.endWrite(recording: .job, ids: ["current"], startedAt: second)
        #expect(book.readStart() != nil)
        #expect(book.offers(.job, "current"))
    }

    @Test func extraEndNeverUndercountsNextWrite() {
        let book = TransferOffers()
        book.endWrite(recording: .job, ids: [], startedAt: -1)
        let write = book.beginWrite()
        #expect(book.readStart() == nil)
        book.endWrite(recording: .job, ids: [], startedAt: write)
        #expect(book.readStart() != nil)
    }
}
