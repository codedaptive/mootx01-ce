// The v2 wire exportability values and their LocusKit values.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

public enum AriaV2MemoryExportability: String, Sendable, Equatable, CaseIterable {
    case `private`
    case `public`

    var locusValue: AdjectiveExportability {
        switch self {
        case .private: .private_
        case .public: .public_
        }
    }
}
