import Testing
import MootInstallerCore

@Suite("Sweep step")
struct SweepStepTests {
    static let rows: [(name: String, carriedAll: Bool, line: String, step: SweepStep, next: Bool, prompted: Bool)] = [
        ("carried all", true, "n", .ingest, true, false),
        ("all", false, "all", .ingest, true, true),
        ("y", false, "y", .ingest, false, true),
        ("n", false, "n", .skip, false, true),
        ("EOF", false, "", .skip, false, true),
    ]

    @Test("decide gives the step and the next carry", arguments: rows)
    func decide(row: (name: String, carriedAll: Bool, line: String, step: SweepStep, next: Bool, prompted: Bool)) {
        var prompted = false
        let (step, next) = SweepStep.decide(carriedAll: row.carriedAll) {
            prompted = true
            return PromptAnswer(sweep: row.line)
        }
        #expect(step == row.step, "\(row.name)")
        #expect(next == row.next, "\(row.name)")
        #expect(prompted == row.prompted, "\(row.name)")
    }
}
