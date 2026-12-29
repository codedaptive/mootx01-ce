import Foundation
import CorpusKit

public typealias PairScorerMaker =
    @Sendable (CrossEncoderProfile, ComputePlacement.Unit, URL) async throws -> any PairScorer
