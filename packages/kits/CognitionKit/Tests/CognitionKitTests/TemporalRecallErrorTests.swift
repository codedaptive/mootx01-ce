import Testing
import Foundation
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

// TemporalRecallErrorTests — tight mode with no resolvable window is caller
// misuse and fails (SPEC § 4.12). Swift throws
// `TemporalRecallError.tightModeRequiresWindow`; the Rust twin
// `tight_mode_without_window_is_refused` (temporal_recall/tests.rs) returns a
// substrate failure with operation `temporal_recall` whose detail is this
// error's description, byte for byte.
@Suite("Temporal recall tight-mode refusal")
struct TemporalRecallErrorTests {

    // The script answers the coarse grab with no hits, so no month-only
    // expansion can find a year, and the query states no date: no window.
    @Test("tight mode without a window is refused")
    func tightModeWithoutWindowIsRefused() async throws {
        let reads = RecipeEstateReadsFake()
        await reads.scriptRecallRequest { _, request in makeRecallResult(request: request, hits: []) }

        await #expect {
            _ = try await TemporalRecall.run(
                reads: reads, handle: makeTestHandle(), query: "what did we settle on the budget",
                filter: .currentlyBelieve, limit: 5, mode: .tight,
                now: Date(timeIntervalSince1970: 1_700_000_000))
        } throws: { error in
            guard case TemporalRecallError.tightModeRequiresWindow = error else { return false }
            return String(describing: error) == "temporal_recall: window \"tight\" requires a date — none was "
                + "parsed from the query and no from/to was supplied"
        }
    }
}
