// Which recall setting a call addresses.

import AriaMCPWire
import Foundation
import GeniusLocusKit

extension AriaV2RecallSettings {
    /// Which setting a call addresses.
    public enum Setting: Sendable, Equatable {
        case effort
        case candidatePick

        var statusToolName: String { self == .effort ? effortStatusToolName : candidatePickStatusToolName }
        var setToolName: String { self == .effort ? effortSetToolName : candidatePickSetToolName }
        var key: String { self == .effort ? effortKey : candidatePickKey }
        var allowed: [String] { self == .effort ? RecallSettings.effortValues : RecallSettings.candidatePickValues }
    }
}
