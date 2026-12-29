import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewOfferTests {
    @Test func onlyOffersActionsAndChoicesInTheirGroup() throws {
        let input = #"{"id":"abcdef12-1234-5678-9abc-def012345678","kind":"morning","generatedAt":"2026-01-02T03:04:05Z","sourceEstateState":"ready","sections":[],"actions":[{"id":"11111111-1111-1111-1111-111111111111","expectedEffect":"Keep","isReversible":true,"reversalAvailable":true}],"duplicateGroups":[{"id":"22222222-2222-2222-2222-222222222222","reason":"Duplicate","recordIDs":[],"choices":[{"id":"33333333-3333-3333-3333-333333333333","description":"Keep"}]},{"id":"44444444-4444-4444-4444-444444444444","reason":"Other","recordIDs":[],"choices":[{"id":"55555555-5555-5555-5555-555555555555","description":"Other"}]}],"completionStatus":{"state":"notStarted"}}"#
        let value = try JSONDecoder().decode(ReviewSessionPayload.self, from: Data(input.utf8))
        let offer = ReviewOffer(session: value)
        #expect(offer.sessionId == "abcdef12-1234-5678-9abc-def012345678")
        #expect(offer.offersAction("11111111-1111-1111-1111-111111111111"))
        #expect(!offer.offersAction("99999999-9999-9999-9999-999999999999"))
        #expect(offer.offersChoice("33333333-3333-3333-3333-333333333333", inGroup: "22222222-2222-2222-2222-222222222222"))
        #expect(!offer.offersChoice("55555555-5555-5555-5555-555555555555", inGroup: "22222222-2222-2222-2222-222222222222"))
        #expect(!offer.offersChoice("33333333-3333-3333-3333-333333333333", inGroup: "99999999-9999-9999-9999-999999999999"))
    }
}
