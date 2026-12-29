// SpanEncoder+Defaults.swift

import Foundation

public extension SpanEncoder {
    var deadReason: String? { nil }
    func computePlacement() async -> ComputePlacement? { nil }
    func reattemptEngine() async {}
}
