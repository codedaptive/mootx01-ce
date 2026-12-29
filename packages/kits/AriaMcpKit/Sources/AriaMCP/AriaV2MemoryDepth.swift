// The `depth` values of `moot_memory_get`.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

public enum AriaV2MemoryDepth: String, Sendable, Equatable, CaseIterable {
    case subject
    case distilled
    case skim
    case full
}
