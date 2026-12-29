// PairInference+Defaults.swift

import Foundation

public extension PairInference {
    var fixedLength: Int? { nil }
    var deadReason: String? { nil }
    func computePlacement() async -> ComputePlacement? { nil }
    func reattemptEngine() async {}
}
