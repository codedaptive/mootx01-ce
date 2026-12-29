import Foundation
import Testing
@testable import MootManager

@Suite struct ReviewSessionOutcomePayloadTests {
    // A session reply without skippedCount, which the decoder still accepts.
    private let daemon = #"{"outcome":"session","session":{"id":"abcdef12-1234-5678-9abc-def012345678","kind":"morning","generatedAt":"2026-01-02T03:04:05Z","sourceEstateState":"private","sections":[{"id":"11111111-1111-1111-1111-111111111111","title":"Today","items":[{"id":"22222222-2222-2222-2222-222222222222","subject":"Subject","detail":"Detail"}]}],"actions":[{"id":"33333333-3333-3333-3333-333333333333","expectedEffect":"Effect","isReversible":true,"reversalAvailable":false}],"duplicateGroups":[{"id":"44444444-4444-4444-4444-444444444444","reason":"Duplicate","recordIDs":["55555555-5555-5555-5555-555555555555"],"choices":[{"id":"66666666-6666-6666-6666-666666666666","description":"Keep"}]}],"completionStatus":{"state":"notStarted"}}}"#
    private let expected = #"{"outcome":"session","session":{"id":"abcdef12-1234-5678-9abc-def012345678","kind":"morning","generatedAt":"2026-01-02T03:04:05Z","sections":[{"id":"11111111-1111-1111-1111-111111111111","title":"Today","items":[{"id":"22222222-2222-2222-2222-222222222222","subject":"Subject","detail":"Detail"}]}],"actions":[{"id":"33333333-3333-3333-3333-333333333333","expectedEffect":"Effect","isReversible":true,"reversalAvailable":false}],"duplicateGroups":[{"id":"44444444-4444-4444-4444-444444444444","reason":"Duplicate","recordIds":["55555555-5555-5555-5555-555555555555"],"choices":[{"id":"66666666-6666-6666-6666-666666666666","description":"Keep"}]}],"completionStatus":{"state":"notStarted"}}}"#

    @Test func daemonShapeDropsPrivateAndOmitsSkippedCount() throws {
        let value = try #require(ReviewSessionOutcomePayload(state: Data(daemon.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }
    // SPEC §17.2 contract fixture: a session reply with skippedCount.
    @Test func specSessionReportsSkippedCount() throws {
        let input = #"{"outcome":"session","skippedCount":3,"session":{"id":"abcdef12-1234-5678-9abc-def012345678","kind":"morning","generatedAt":"2026-01-02T03:04:05Z","sourceEstateState":"ready","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"notStarted"}}}"#
        let value = try #require(ReviewSessionOutcomePayload(state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual["skippedCount"] as? Int == 3)
    }
    @Test func blockedReasonIsFiltered() throws {
        let value = try #require(ReviewSessionOutcomePayload(state: Data(#"{"outcome":"blocked","reason":"Secret drawer text"}"#.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        #expect(actual == ["outcome":"blocked", "reason":"unknown"] as NSDictionary)
    }
    @Test(arguments: ["{}", #"{"outcome":"new"}"#, #"{"outcome":"session"}"#, #"{"outcome":"blocked"}"#, #"{"outcome":"blocked","reason":"daemon-blocked","skippedCount":-1}"#, #"{"outcome":"blocked","reason":"daemon-blocked","skippedCount":"3"}"#])
    func rejectsInvalid(_ input: String) { #expect(ReviewSessionOutcomePayload(state: Data(input.utf8)) == nil) }
}
