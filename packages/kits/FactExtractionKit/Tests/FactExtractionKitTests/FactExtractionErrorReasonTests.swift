import Testing
@testable import FactExtractionKit

@Suite struct FactExtractionErrorReasonTests {
    @Test(arguments: [
        (FactExtractionError.unavailable("model file missing: /tmp/m.onnx"), "model file missing: /tmp/m.onnx"),
        (.invalidRequest("source empty: span 0..0"), "source empty: span 0..0"),
        (.inferenceFailed("session run failed: code 6"), "session run failed: code 6"),
        (.malformedResponse("expected array: got object"), "expected array: got object"),
        (.needsSubdivision("context overflow: 4096 tokens"), "context overflow: 4096 tokens"),
        (.timedOut("deadline passed: 30s"), "deadline passed: 30s"),
    ])
    func reasonIsThePayloadWithoutPrefix(error: FactExtractionError, expected: String) {
        #expect(error.reason == expected)
    }
}
