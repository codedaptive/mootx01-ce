// The authority that authorizes a caller's memory-list state.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// Read and authorize the selected caller's current memory-list state.
/// Implementations must return a new state on every invocation so the caller
/// can detect authorization changes around immutable snapshot acquisition.
public protocol AriaV2MemoryListAuthorizationAuthority: Sendable {
    func authorizeMemoryList(
        estateID: UUID,
        authorization: AriaV2MemoryListAuthorization
    ) async throws -> AriaV2MemoryListAuthorizationState
}
