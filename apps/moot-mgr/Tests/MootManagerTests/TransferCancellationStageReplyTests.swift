// Tests TransferCancellationStageReply, decoded from a CancellationStage object.
import Foundation
import Testing
@testable import MootManager

@Suite struct TransferCancellationStageReplyTests {
    private let counts = #"{"transferred":1,"skipped":2,"conflicted":0,"excluded":0,"failed":0}"#

    @Test func beforeCommitHasNoCounts() throws {
        let value = try JSONDecoder().decode(TransferCancellationStageReply.self, from: Data(#"{"stage":"beforeCommit","counts":\#(counts)}"#.utf8))
        #expect(value.stage == "beforeCommit")
        #expect(value.counts == nil)
    }

    @Test(arguments: ["duringCommit", "afterCommit"])
    func committedStagesCarryCounts(stage: String) throws {
        let value = try JSONDecoder().decode(TransferCancellationStageReply.self, from: Data(#"{"stage":"\#(stage)","counts":\#(counts)}"#.utf8))
        #expect(value.stage == stage)
        #expect(value.counts?.transferred == 1)
        #expect(value.counts?.skipped == 2)
    }

    @Test(arguments: [#"{"stage":"duringCommit"}"#, #"{"stage":"afterCommit"}"#, #"{"stage":"later"}"#, #"{}"#])
    func unknownStageOrMissingCountsFails(_ input: String) {
        #expect(throws: DecodingError.self) { try JSONDecoder().decode(TransferCancellationStageReply.self, from: Data(input.utf8)) }
    }
}
