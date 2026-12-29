#if os(macOS)
import ArgumentParser
import GeniusLocusKit
import Testing
@testable import mootx01

/// Rust twins: mootx01's dream_error_line_tests.rs (dream_error_line_prints_refusal_closed_estate_or_cycle_error, the message)
/// and dream_exit_code_tests.rs (dream_exit_code_fails_on_cycle_err, the exit 1).
@Suite("mootx01 dream duty refusal exit")
struct DreamDutyRefusalTests {
    @Test func refusalExitsFailureWithMessage() {
        let refusal = DreamDutyRefusal(duty: .spanEncode)
        #expect(DreamCommand.exitCode(for: refusal) == ExitCode.failure)
        #expect(DreamCommand.message(for: refusal) == "mootx01 dream: span-encode duty refused: HLC counter exhausted: the clock cannot mint a later stamp")
    }
}
#endif
