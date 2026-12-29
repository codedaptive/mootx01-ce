import Foundation
import SubstrateTypes

extension MaintenanceDaemon {
    static func ageSeconds(now: Date, since stored: Date) -> Double {
        let storedMs = EpochMillis.from(stored)
        let (diff, overflow) = EpochMillis.from(now).subtractingReportingOverflow(storedMs)
        let saturated = overflow ? (storedMs < 0 ? Int64.max : Int64.min) : diff
        return Double(max(0, saturated)) / 1000.0
    }
}
