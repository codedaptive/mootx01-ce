
import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    /// The drain-status form of the census's latest answer for `kind`: the
    /// pending count it reported and `detail` followed by its age in whole
    /// seconds (`, census 12s ago`), or 0 and `, census pending` when the
    /// duty queue has not counted `kind` on this open yet. Reads only the
    /// kit's memory; never counts. A reading stamped after `now` reads 0s.
    func dutyCensusLane(_ kind: DutyKind, in handle: EstateHandle, detail: String, now: Date) -> (pending: Int, detail: String) {
        guard let reading = dutyCensusByHandle[handle]?.readings[kind] else {
            return (0, detail + ", census pending")
        }
        // Whole seconds, floored; clamped so a reading from a caller's
        // future `now` (a test clock) never prints a negative age, and so
        // the Double-to-Int conversion cannot trap on any interval.
        let elapsed = min(max(now.timeIntervalSince(reading.at), 0), Double(Int32.max))
        return (reading.count, detail + ", census \(Int(elapsed.rounded(.down)))s ago")
    }
}
