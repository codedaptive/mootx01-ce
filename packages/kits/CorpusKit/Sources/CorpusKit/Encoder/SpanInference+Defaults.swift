// SpanInference+Defaults.swift

import Foundation

public extension SpanInference {
    var deadReason: String? { nil }
    func computePlacement() async -> ComputePlacement? { nil }
    func reattemptEngine() async {}
}
