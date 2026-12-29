// The v2 wire sensitivity tiers and their LocusKit values.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

public enum AriaV2MemorySensitivity: String, Sendable, Equatable, CaseIterable {
    case normal
    case elevated
    case restricted
    case secret

    var locusValue: AdjectiveSensitivity {
        switch self {
        case .normal: .normal
        case .elevated: .elevated
        case .restricted: .restricted
        case .secret: .secret
        }
    }
}
