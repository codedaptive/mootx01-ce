// Tests TransferJobCancelPayload(jobId: String, state: Data), a failable initializer over structuredContent.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferJobCancelPayloadTests {
    @Test(arguments: [
        (#"{}"#, #"{"action":"job-cancel","jobId":"job-J"}"#),
        (#"{"outcome":"cancelled","jobID":"forged","stage":{"stage":"beforeCommit"}}"#, #"{"action":"job-cancel","jobId":"job-J","outcome":"cancelled","stage":"beforeCommit"}"#),
        (#"{"outcome":"cancelled","stage":{"stage":"duringCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}"#, #"{"action":"job-cancel","jobId":"job-J","outcome":"cancelled","stage":"duringCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}"#),
        (#"{"outcome":"cancelled","stage":{"stage":"afterCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}}"#, #"{"action":"job-cancel","jobId":"job-J","outcome":"cancelled","stage":"afterCommit","counts":{"transferred":1,"skipped":0,"conflicted":0,"excluded":0,"failed":0}}"#),
        (#"{"outcome":"notFound"}"#, #"{"action":"job-cancel","jobId":"job-J","outcome":"notFound"}"#),
        (#"{"outcome":"alreadyComplete"}"#, #"{"action":"job-cancel","jobId":"job-J","outcome":"alreadyComplete"}"#),
        (#"{"outcome":"failed","reason":"encode-failed"}"#, #"{"action":"job-cancel","jobId":"job-J","outcome":"failed","reason":"unknown"}"#)
    ])
    func variantEncodesContractShape(input: String, expected: String) throws {
        let value = try #require(TransferJobCancelPayload(jobId: "job-J", state: Data(input.utf8)))
        let actual = try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
        let wanted = try #require(JSONSerialization.jsonObject(with: Data(expected.utf8)) as? NSDictionary)
        #expect(actual == wanted)
    }

    @Test(arguments: [#"{"outcome":"new"}"#, #"{"outcome":"cancelled","stage":7}"#])
    func undecodableReplyIsNil(_ input: String) {
        #expect(TransferJobCancelPayload(jobId: "job-J", state: Data(input.utf8)) == nil)
    }
}
