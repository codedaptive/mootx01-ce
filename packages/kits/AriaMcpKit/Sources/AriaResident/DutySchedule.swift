import Foundation
import GeniusLocusKit

struct DutySchedule: Equatable, Sendable {
    let factCadenceSeconds: Int
    let fastCadenceSeconds: Int
    let slowDutySeconds: Int
    let anomalySweepSeconds: Int

    static let productSlowDutySeconds = 300
    static let productAnomalySweepSeconds = 86_400

    init(
        factCadenceSeconds: Int,
        fastCadenceSeconds: Int,
        slowDutySeconds: Int = DutySchedule.productSlowDutySeconds,
        anomalySweepSeconds: Int = DutySchedule.productAnomalySweepSeconds
    ) {
        self.factCadenceSeconds = factCadenceSeconds
        self.fastCadenceSeconds = fastCadenceSeconds
        self.slowDutySeconds = slowDutySeconds
        self.anomalySweepSeconds = anomalySweepSeconds
    }

    func period(for kind: DutyKind) -> Duration {
        switch kind {
        case .factExtraction:
            .seconds(max(1, factCadenceSeconds))
        case .spanEncode, .factsBackfill, .retrainBasis:
            .seconds(max(1, fastCadenceSeconds))
        case .subjectBackfill, .latticeScore, .wingLexicon, .roomTopics, .chestRebin, .rootRebuild:
            .seconds(max(1, slowDutySeconds))
        case .anomalySweep:
            .seconds(max(1, anomalySweepSeconds))
        }
    }
}
