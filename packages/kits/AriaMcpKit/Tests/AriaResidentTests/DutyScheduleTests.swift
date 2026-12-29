import Testing
@testable import AriaResident
import GeniusLocusKit

@Suite("Duty schedule")
struct DutyScheduleTests {
    static let cases: [(kind: DutyKind, fact: Int, fast: Int, seconds: Int64)] = [
        (.factExtraction, 3600, 30, 3600),
        (.factExtraction, 0, 30, 1),
        (.spanEncode, 3600, 30, 30),
        (.spanEncode, 3600, 0, 1),
        (.factsBackfill, 3600, 30, 30),
        (.retrainBasis, 3600, 30, 30),
        (.subjectBackfill, 3600, 30, 300),
        (.subjectBackfill, 1, 30, 300),
        (.latticeScore, 3600, 30, 300),
        (.latticeScore, 1, 30, 300),
        (.wingLexicon, 3600, 30, 300),
        (.wingLexicon, 1, 30, 300),
        (.roomTopics, 3600, 30, 300),
        (.roomTopics, 1, 30, 300),
        (.chestRebin, 3600, 30, 300),
        (.chestRebin, 1, 30, 300),
        (.rootRebuild, 3600, 30, 300),
        (.rootRebuild, 1, 30, 300),
        (.anomalySweep, 3600, 30, 86_400),
        (.anomalySweep, 1, 30, 86_400),
        (.anomalySweep, 1, 1, 86_400),
    ]

    @Test(arguments: cases)
    func periodForKind(row: (kind: DutyKind, fact: Int, fast: Int, seconds: Int64)) {
        let schedule = DutySchedule(factCadenceSeconds: row.fact, fastCadenceSeconds: row.fast)
        #expect(schedule.period(for: row.kind) == .seconds(row.seconds))
    }

    static let configuredCases: [(kind: DutyKind, slow: Int, anomaly: Int, seconds: Int64)] = [
        (.subjectBackfill, 1, 86_400, 1),
        (.latticeScore, 1, 86_400, 1),
        (.wingLexicon, 1, 86_400, 1),
        (.roomTopics, 1, 86_400, 1),
        (.chestRebin, 1, 86_400, 1),
        (.rootRebuild, 1, 86_400, 1),
        (.rootRebuild, 45, 86_400, 45),
        (.subjectBackfill, 0, 86_400, 1),
        (.chestRebin, 0, 86_400, 1),
        (.latticeScore, 45, 86_400, 45),
        (.anomalySweep, 300, 1, 1),
        (.anomalySweep, 300, 0, 1),
        (.anomalySweep, 300, 7, 7),
        (.factExtraction, 1, 1, 3600),
        (.spanEncode, 1, 1, 30),
    ]

    @Test(arguments: configuredCases)
    func periodForKindWithConfiguredSlowAndAnomaly(row: (kind: DutyKind, slow: Int, anomaly: Int, seconds: Int64)) {
        let schedule = DutySchedule(
            factCadenceSeconds: 3600, fastCadenceSeconds: 30,
            slowDutySeconds: row.slow, anomalySweepSeconds: row.anomaly)
        #expect(schedule.period(for: row.kind) == .seconds(row.seconds))
    }

    @Test func productPeriodsAreFiveMinutesAndOneDay() {
        #expect(DutySchedule.productSlowDutySeconds == 300)
        #expect(DutySchedule.productAnomalySweepSeconds == 86_400)
    }
}
