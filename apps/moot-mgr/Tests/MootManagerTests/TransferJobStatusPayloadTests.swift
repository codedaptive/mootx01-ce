// Tests TransferJobStatusPayload(jobId: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferJobStatusPayloadTests {
    @Test(arguments: [
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"queued","title":"secret","content":"secret","text":"secret","path":"/private"}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"queued"}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"running","processed":2,"total":3}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"running","processed":2,"total":3}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"waiting","reason":"private"}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"waiting","reason":"unknown"}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0},"receipt":"import-job-J-42"}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0},"receipt":"import-job-J-42"}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0},"receipt":"import-other-42"}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0}}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0},"receipt":"export-job-J-3"}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0},"receipt":"export-job-J-3"}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0},"receipt":"export-job-J-secret"}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"completed","counts":{"transferred":2,"skipped":1,"conflicted":0,"excluded":0,"failed":0}}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"failed","reason":"plan-stale","partial":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":1}}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"failed","reason":"plan-stale","partial":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":1}}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"cancelled","stage":{"stage":"beforeCommit"}}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"cancelled","stage":"beforeCommit"}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"cancelled","stage":{"stage":"duringCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"cancelled","stage":"duringCommit","stageCounts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}"#),
        (#"{"outcome":"status","jobID":"job-J","jobState":{"state":"cancelled","stage":{"stage":"afterCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}}"#, #"{"jobId":"job-J","outcome":"status","job":{"state":"cancelled","stage":"afterCommit","stageCounts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}"#),
        (#"{"outcome":"notFound"}"#, #"{"jobId":"job-J","outcome":"notFound"}"#),
        (#"{"outcome":"failed","reason":"encode-failed"}"#, #"{"jobId":"job-J","outcome":"failed","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(TransferJobStatusPayload(jobId: "job-J", state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{}"#, #"{"outcome":"status","jobID":"job-J","jobState":7}"#, #"{"outcome":"new"}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(TransferJobStatusPayload(jobId: "job-J", state: Data(input.utf8)) == nil)
    }
}
