import Foundation
import Testing
@testable import mootx01

@Suite("model notices")
struct ModelNoticesTests {
    @Test("outcome lines match the printed contract")
    func outcomeLines() {
        #expect(PayloadFileOutcome<ModelNotices>.placed.line == "✓ THIRD_PARTY_MODEL_NOTICES.txt: placed from the release payload")
        #expect(PayloadFileOutcome<ModelNotices>.unchanged.line == "✓ THIRD_PARTY_MODEL_NOTICES.txt: already in place")
        #expect(PayloadFileOutcome<ModelNotices>.missing.line == "! THIRD_PARTY_MODEL_NOTICES.txt: not placed, no release payload carries it (the model release assets do not)")
        #expect(PayloadFileOutcome<ModelNotices>.failed(reason: "copy failed").line == "✗ THIRD_PARTY_MODEL_NOTICES.txt: not placed, copy failed")
    }
}
