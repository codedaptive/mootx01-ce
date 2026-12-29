#if os(macOS)
import GeniusLocusKit
import Testing
@testable import mootx01

/// Rust twin of the refusal and no-error rows: AriaMcpKit's pay_dream_duties_refusal_tests.rs (dream_refusal_pass,
/// dream_refusal_lattice, dream_refusal_cycle). The other-error row is Swift-only: Rust's pass logs other errors and goes on.
@Suite("mootx01 dream duty refusal pass-up")
struct DreamDutyRefusalPassUpTests {
    struct ProbeError: Error, Equatable {
        let tag: String
    }

    enum Outcome: Equatable {
        case returned
        case refusal(DreamDutyRefusal)
        case probe(ProbeError)
    }

    struct Row: CustomStringConvertible {
        let name: String
        let duty: DutyKind
        let error: (any Error)?
        let expected: Outcome
        var description: String { name }
    }

    @Test(arguments: [
        Row(name: "lattice counter exhaustion", duty: .latticeScore,
            error: GeniusLocusKitError.counterExhausted,
            expected: .refusal(DreamDutyRefusal(duty: .latticeScore))),
        Row(name: "fact extraction other error", duty: .factExtraction,
            error: ProbeError(tag: "probe-7"), expected: .probe(ProbeError(tag: "probe-7"))),
        Row(name: "lattice no error", duty: .latticeScore, error: nil, expected: .returned),
    ])
    func passUpHandlesErrors(_ row: Row) async {
        var bodyRan = false
        var outcome: Outcome?
        do {
            try await DreamDutyRefusal.passUp(row.duty) {
                bodyRan = true
                if let error = row.error { throw error }
            }
            outcome = .returned
        } catch let refusal as DreamDutyRefusal {
            outcome = .refusal(refusal)
        } catch let probe as ProbeError {
            outcome = .probe(probe)
        } catch {
            Issue.record("Unexpected error: \(error)")
        }
        #expect(bodyRan)
        #expect(outcome == row.expected)
    }
}
#endif
