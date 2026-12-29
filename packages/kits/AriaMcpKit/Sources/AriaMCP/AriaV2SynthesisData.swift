// AriaV2SynthesisData.swift — the typed synthesis result.

import AriaMCPWire
import Foundation

public struct AriaV2SynthesisData: Sendable, Equatable {
    public let summary: String
    public let cues: [String]?
    public let results: [AriaV2CompactMemory]
}
