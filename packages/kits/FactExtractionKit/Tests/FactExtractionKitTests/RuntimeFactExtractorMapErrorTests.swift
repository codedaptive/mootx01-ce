import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import ModelRuntimeKit

@Suite struct RuntimeFactExtractorMapErrorTests {
    /// A load failure is unavailable, a cancellation fails the inference and a
    /// runtime deadline times out, with the same text as Rust.
    /// Rust twin: `map_error_tests::a_runtime_failure_maps_to_its_extraction_error`.
    @Test(arguments: [
        (RuntimeFailure.unavailableBackend, FactExtractionError.unavailable("model runtime: unavailableBackend")),
        (.assetMismatch, .unavailable("model runtime: assetMismatch")),
        (.cancelled, .inferenceFailed("runtime request cancelled")),
        (.deadlineExceeded, .timedOut("runtime deadline exceeded")),
    ])
    func aRuntimeFailureMapsToItsExtractionError(
        failure: RuntimeFailure, expected: FactExtractionError
    ) async throws {
        let extractor = try RuntimeFactExtractorEnvelopeTests.extractor(answering: Data(), factory: FailingRuntimeBackend(failure: failure))
        await #expect(throws: expected) {
            _ = try await extractor.generatePrompt("prompt", budget: RuntimeFactExtractorEnvelopeTests.budget)
        }
        await #expect(throws: expected) {
            _ = try await extractor.extract(FactExtractionRequest(sourceID: "source", sourceDigest: "digest",
                sourceText: "text", eligibleSourceSpans: [], maximumFacts: 4))
        }
    }
}
