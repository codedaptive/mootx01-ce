// PairScorer+Defaults.swift

import Foundation

public extension PairScorer {
    var deadReason: String? { nil }
    func computePlacement() async -> ComputePlacement? { nil }
    func reattemptEngine() async {}
}
