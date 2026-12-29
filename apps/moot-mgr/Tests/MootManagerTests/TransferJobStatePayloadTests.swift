// Tests TransferJobStatePayload(jobId: String, state: Data), a failable initializer over a jobState object.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferJobStatePayloadTests {
    @Test(arguments: [
        (#"{"state":"queued","title":"secret","content":"secret","text":"secret","path":"/private"}"#, #"{"state":"queued"}"#),
        (#"{"state":"running","processed":1,"total":2}"#, #"{"state":"running","processed":1,"total":2}"#),
        (#"{"state":"waiting","reason":"policy-refused"}"#, #"{"state":"waiting","reason":"policy-refused"}"#),
        (#"{"state":"waiting","reason":"job-interrupted"}"#, #"{"state":"waiting","reason":"job-interrupted"}"#),
        (#"{"state":"waiting","reason":"encode-failed"}"#, #"{"state":"waiting","reason":"unknown"}"#),
        (#"{"state":"completed","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0},"receipt":"export-job-J-10"}"#, #"{"state":"completed","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0},"receipt":"export-job-J-10"}"#),
        (#"{"state":"completed","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0},"receipt":"import-other-10"}"#, #"{"state":"completed","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}"#),
        (#"{"state":"failed","reason":"private","partial":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":1}}"#, #"{"state":"failed","reason":"unknown","partial":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":1}}"#),
        (#"{"state":"cancelled","stage":{"stage":"beforeCommit"}}"#, #"{"state":"cancelled","stage":"beforeCommit"}"#),
        (#"{"state":"cancelled","stage":{"stage":"duringCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}"#, #"{"state":"cancelled","stage":"duringCommit","stageCounts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}"#),
        (#"{"state":"cancelled","stage":{"stage":"afterCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}"#, #"{"state":"cancelled","stage":"afterCommit","stageCounts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(TransferJobStatePayload(jobId: "job-J", state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: ["{}", #"{"state":"new"}"#, #"{"state":"running","processed":"1"}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(TransferJobStatePayload(jobId: "job-J", state: Data(input.utf8)) == nil)
    }
}
