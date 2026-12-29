import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

/// A Tiny request with no budget deadline gets 60 s plus 100 ms per output
/// token the package allows, so a run to the output cap is the entry's
/// incomplete output, not a timed-out source. Rust twin:
/// `the_default_deadline_covers_a_generation_to_the_output_cap`.
@Suite struct RuntimeFactExtractorDeadlineTests {
    @Test func theDefaultDeadlineCoversAGenerationToTheOutputCap() {
        #expect(RuntimeFactExtractor.defaultDeadlineSeconds(outputLimit: 0) == 60)
        #expect(abs(RuntimeFactExtractor.defaultDeadlineSeconds(outputLimit: 1024) - 162.4) < 1e-9)
    }

    /// A budget deadline already past is timed out before the runtime admits
    /// the request, with the same text as Rust. Rust twin:
    /// `a_past_deadline_is_timed_out_before_admission`.
    @Test func aPastDeadlineIsTimedOutBeforeAdmission() async throws {
        let extractor = try RuntimeFactExtractorEnvelopeTests.extractor(answering: Data())
        let budget = FactWorkBudget(maximumInputTokens: 6144, maximumChunks: 1, maximumFacts: 8,
                                    deadlineUnixMilliseconds: 0)
        await #expect(throws: FactExtractionError.timedOut("shaped request deadline elapsed")) {
            _ = try await extractor.generatePrompt("prompt", budget: budget)
        }
    }
}
