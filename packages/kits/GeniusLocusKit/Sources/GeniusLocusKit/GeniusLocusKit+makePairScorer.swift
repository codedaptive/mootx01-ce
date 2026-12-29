#if MOOTX01_CROSS_ENCODER
import Foundation
import CorpusKit
import CorpusKitProviders

extension GeniusLocusKit {

    static func makePairScorer(
        profile: CrossEncoderProfile, unit: ComputePlacement.Unit, directory: URL,
        maker: PairScorerMaker?, runtimeAccounting: RuntimeModelAccountingContext?
    ) async throws -> any PairScorer {
        if let maker { return try await maker(profile, unit, directory) }
        return try await PairScorerFactory.make(
            profile: profile, modelDirectory: directory, runtimeAccounting: runtimeAccounting, computeUnit: unit)
    }
}
#endif
