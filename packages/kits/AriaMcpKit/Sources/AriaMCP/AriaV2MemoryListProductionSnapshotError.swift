// The production memory-list snapshot failures.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

public enum AriaV2MemoryListProductionSnapshotError: Error, Sendable, Equatable {
    case authorizationMismatch
    case authorizationChanged
    case handleEstateMismatch
    case invalidMemoryID
}
