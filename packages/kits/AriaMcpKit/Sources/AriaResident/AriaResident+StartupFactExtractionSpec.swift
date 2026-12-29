import Foundation
import GeniusLocusKit

extension AriaResident {
    static func startupFactExtractionSpec(
        cycle: (@Sendable (Date) async throws -> Int)?,
        cadenceSeconds: TimeInterval
    ) -> SignalSpec? {
        cycle.map { FactExtractionSignal.spec(cadenceSeconds: cadenceSeconds, factExtractionCycle: $0) }
    }
}
