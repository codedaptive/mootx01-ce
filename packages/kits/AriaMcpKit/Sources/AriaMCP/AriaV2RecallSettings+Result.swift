// The result of a recall setting call.

import AriaMCPWire
import Foundation
import GeniusLocusKit

extension AriaV2RecallSettings {
    /// The value in force after the call, whether it is set or the default,
    /// and, when the estate's preferences table now holds something else (a
    /// command ran since serve start, or a row is refused), what the table
    /// holds (`refused` for a refused row); a server takes the table at its
    /// next start.
    public enum Result: Sendable, Equatable {
        case shown(value: String, origin: String, persisted: String?)
        case refusal(AriaV2OperationalRefusal)
    }
}
