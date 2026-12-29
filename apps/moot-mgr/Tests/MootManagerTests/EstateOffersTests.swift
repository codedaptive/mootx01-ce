import Foundation
import Testing
@testable import MootManager

@Suite struct EstateOffersTests {
    private let missing = #"{"state":"missingKey","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"choices":[{"id":"restore-last-good","title":"Restore","consequence":"Loss","isDestructive":true}]}"#
    private func plan(_ id: String) -> String {
        #"{"state":"migrationRequired","plan":{"id":"\#(id)","estate":{"id":"e","name":"Home","schemaVersion":"1.1"},"sourceVersion":"1.0","targetVersion":"1.1","expectedEffect":"upgrade"}}"#
    }
    private func lifecycle(_ json: String) throws -> EstateLifecyclePayload {
        try #require(EstateLifecyclePayload(state: Data(json.utf8)))
    }

    @Test func readDuringWriteRecordsNothing() throws {
        let writing = EstateOffers().startingWrite()
        let choice = writing.recording(try lifecycle(missing), readAt: writing.generation)
        #expect(choice.choiceIDs.isEmpty)
        #expect(choice.planID == nil)
        let planned = writing.recording(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), readAt: writing.generation)
        #expect(planned.choiceIDs.isEmpty)
        #expect(planned.planID == nil)
    }

    @Test func initialOffersAreEmpty() {
        let offers = EstateOffers()
        #expect(offers.choiceIDs == [])
        #expect(offers.planID == nil)
        #expect(offers.generation == 0)
        #expect(offers.writesInFlight == 0)
        #expect(offers.readToken == 0)
    }

    @Test func startingWriteClearsOffersAndIncrementsGeneration() throws {
        let choice = EstateOffers().recording(try lifecycle(missing), readAt: 0).startingWrite()
        #expect(choice.choiceIDs == [])
        #expect(choice.planID == nil)
        #expect(choice.generation == 1)
        #expect(choice.writesInFlight == 1)
        #expect(choice.readToken == nil)
        let second = choice.startingWrite()
        #expect(second.choiceIDs == [])
        #expect(second.planID == nil)
        #expect(second.generation == 2)
        #expect(second.writesInFlight == 2)
        let planned = EstateOffers().recording(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), readAt: 0).startingWrite()
        #expect(planned.planID == nil)
    }

    @Test func matchingReadRecordsLifecycleAndNilClears() throws {
        let initial = EstateOffers()
        let choice = initial.recording(try lifecycle(missing), readAt: initial.readToken)
        #expect(choice.choiceIDs == ["restore-last-good"])
        #expect(choice.planID == nil)
        #expect(choice.generation == 0)
        let planned = choice.recording(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), readAt: choice.readToken)
        #expect(planned.choiceIDs == [])
        #expect(planned.planID == "ABCDEF12-1234-5678-9ABC-DEF012345678")
        #expect(planned.generation == 0)
        let cleared = planned.recording(nil, readAt: planned.readToken)
        #expect(cleared.choiceIDs == [])
        #expect(cleared.planID == nil)
        #expect(cleared.generation == 0)
    }

    @Test func mismatchedReadLeavesReceiverUnchanged() throws {
        let choice = EstateOffers().startingWrite().finishingWrite(try lifecycle(missing), startedAt: 1)
        #expect(choice.recording(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), readAt: 0) == choice)
        let planned = EstateOffers().startingWrite().finishingWrite(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), startedAt: 1)
        #expect(planned.recording(nil, readAt: 2) == planned)
    }

    @Test func readStartedBeforeWriteCannotRecordAfterWriteFinishes() throws {
        let initial = EstateOffers()
        let read = initial.readToken
        let writing = initial.startingWrite()
        let finished = writing.finishingWrite(nil, startedAt: writing.generation)
        let after = finished.recording(try lifecycle(missing), readAt: read)
        #expect(after.choiceIDs.isEmpty)
        #expect(after.planID == nil)
        #expect(after.writesInFlight == 0)
    }

    @Test func readStartedDuringWriteCannotRecordAfterWriteFinishes() throws {
        let writing = EstateOffers().startingWrite()
        let read = writing.readToken
        #expect(read == nil)
        let finished = writing.finishingWrite(nil, startedAt: writing.generation)
        let after = finished.recording(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), readAt: read)
        #expect(after.choiceIDs.isEmpty)
        #expect(after.planID == nil)
        #expect(after.readToken == 1)
    }

    @Test func finishingWriteRecordsItsOwnReply() throws {
        let writing = EstateOffers().startingWrite()
        let finished = writing.finishingWrite(try lifecycle(missing), startedAt: writing.generation)
        #expect(finished.choiceIDs == ["restore-last-good"])
        #expect(finished.planID == nil)
        #expect(finished.generation == 1)
        #expect(finished.writesInFlight == 0)
        #expect(finished.readToken == 1)
    }

    @Test func overlappingWritesOnlyRecordLatestReply() throws {
        let first = EstateOffers().startingWrite()
        let second = first.startingWrite()
        let olderFinished = second.finishingWrite(try lifecycle(missing), startedAt: first.generation)
        #expect(olderFinished.choiceIDs.isEmpty)
        #expect(olderFinished.planID == nil)
        #expect(olderFinished.writesInFlight == 1)
        #expect(olderFinished.readToken == nil)
        let latestFinished = olderFinished.finishingWrite(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), startedAt: second.generation)
        #expect(latestFinished.choiceIDs.isEmpty)
        #expect(latestFinished.planID == "ABCDEF12-1234-5678-9ABC-DEF012345678")
        #expect(latestFinished.writesInFlight == 0)
        #expect(latestFinished.readToken == 2)
    }

    @Test func choiceMembershipIsExact() throws {
        let offers = EstateOffers().recording(try lifecycle(missing), readAt: 0)
        #expect(offers.offersChoice("restore-last-good"))
        #expect(!offers.offersChoice("Restore-last-good"))
        #expect(!offers.offersChoice("restore-last-good "))
        #expect(!offers.offersChoice("other"))
    }

    @Test func planMembershipUsesUUIDEquality() throws {
        let id = try #require(UUID(uuidString: "abcdef12-1234-5678-9abc-def012345678"))
        let other = try #require(UUID(uuidString: "abcdef12-1234-5678-9abc-def012345679"))
        let offers = EstateOffers().recording(try lifecycle(plan("ABCDEF12-1234-5678-9ABC-DEF012345678")), readAt: 0)
        #expect(offers.offersPlan(id))
        #expect(!offers.offersPlan(other))
        #expect(!EstateOffers().offersPlan(id))
        #expect(!EstateOffers().recording(try lifecycle(plan("not-a-uuid")), readAt: 0).offersPlan(id))
    }
}
