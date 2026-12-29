#if os(macOS)
import ArgumentParser
import Foundation
import GeniusLocusKit
import Testing
@testable import mootx01

/// Rust twin of the refusal rows: AriaMcpKit's pay_dream_duties_refusal_tests.rs (dream_refusal_pass, dream_refusal_cycle).
/// The warning and closed-estate rows are Swift-only: the Rust dream stages live in AriaMcpKit
/// (pay_dream_duties.rs) and print other text.
@Suite("mootx01 dream stage refusal and warning")
struct DreamStageTests {
    struct ProbeError: Error, CustomStringConvertible {
        var description: String { "probe failure" }
    }

    struct Row: CustomStringConvertible {
        let name: String
        let label: String
        let duty: DutyKind?
        let error: any Error
        let expectedRefusal: DreamDutyRefusal?
        let expectedExit: ExitCode?
        let expectedLogs: [String]
        var description: String { name }
    }

    @Test(arguments: [
        Row(name: "duty counter exhaustion", label: "chest re-bin", duty: .chestRebin,
            error: GeniusLocusKitError.counterExhausted,
            expectedRefusal: DreamDutyRefusal(duty: .chestRebin), expectedExit: nil, expectedLogs: []),
        Row(name: "other duty error", label: "chest re-bin", duty: .chestRebin,
            error: ProbeError(), expectedRefusal: nil, expectedExit: nil,
            expectedLogs: ["mootx01 dream warning: chest re-bin error: probe failure — continuing"]),
        Row(name: "nested duty refusal", label: "dreaming cycle", duty: nil,
            error: DreamDutyRefusal(duty: .wingLexicon),
            expectedRefusal: DreamDutyRefusal(duty: .wingLexicon), expectedExit: nil, expectedLogs: []),
        Row(name: "nested exit passes up", label: "dreaming cycle", duty: nil,
            error: ExitCode.failure, expectedRefusal: nil, expectedExit: .failure, expectedLogs: []),
        Row(name: "cycle counter exhaustion", label: "dreaming cycle", duty: nil,
            error: GeniusLocusKitError.counterExhausted, expectedRefusal: nil, expectedExit: nil,
            expectedLogs: ["mootx01 dream warning: dreaming cycle error: HLC counter exhausted: the clock cannot mint a later stamp — continuing"]),
        Row(name: "closed estate", label: "chest re-bin", duty: .chestRebin,
            error: GeniusLocusKitError.estateNotOpen(
                estateUUID: UUID(uuidString: "00000000-0000-0000-0000-00000000002A")!),
            expectedRefusal: nil, expectedExit: .failure,
            expectedLogs: ["mootx01 dream: ✗ chest re-bin failed: estate 00000000-0000-0000-0000-00000000002A is not open in this kit — run `mootx01 dream` to retry"]),
    ])
    func stageHandlesErrors(_ row: Row) async {
        var logs: [String] = []
        var refusal: DreamDutyRefusal?
        var exit: ExitCode?
        do {
            try await DreamCommand.runDreamStage(row.label, refusing: row.duty, log: { logs.append($0) }) {
                throw row.error
            }
        } catch let error as DreamDutyRefusal {
            refusal = error
        } catch let error as ExitCode {
            exit = error
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
        #expect(refusal == row.expectedRefusal)
        #expect(exit == row.expectedExit)
        #expect(logs == row.expectedLogs)
    }
}
#endif
