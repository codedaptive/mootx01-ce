// The memory-list cursor failures.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit

public enum AriaV2MemoryListCursorError: Error, Sendable, Equatable {
    case expired
    case mismatch
    case stale
    case retainedStateLimit
}
