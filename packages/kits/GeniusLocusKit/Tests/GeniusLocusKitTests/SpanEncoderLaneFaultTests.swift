import Testing
import CorpusKit
@testable import GeniusLocusKit

@Suite struct SpanEncoderLaneFaultTests {
    @Test func fatalCasesAreDeterminedByCaseNotText() {
        for text in ["", "transient", "unrelated"] {
            #expect(SpanEncoderLaneFault.isLaneFatal(EncoderError.deadlineExceeded(text)))
            #expect(SpanEncoderLaneFault.isLaneFatal(EncoderError.modelDead(text)))
        }
    }

    @Test func otherErrorsAreNotFatal() {
        let errors: [any Error] = [EncoderError.inferenceFailed("deadlineExceeded"),
            EncoderError.engineRefused("transient"), EncoderError.loadFailed("modelDead"),
            EncoderError.modelUnavailable("deadlineExceeded"),
            EncoderError.tokenizerMismatch(expected: "a", actual: "b"), CancellationError()]
        for error in errors { #expect(!SpanEncoderLaneFault.isLaneFatal(error)) }
    }
}
