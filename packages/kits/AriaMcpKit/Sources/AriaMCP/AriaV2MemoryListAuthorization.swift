// The caller/policy binding a memory-list cursor may never cross.

import AriaMCPWire
import CryptoKit
import Foundation
import PersistenceKit

/// The caller/policy binding that a cursor may never cross.
public struct AriaV2MemoryListAuthorization: Sendable, Equatable {
    public let callerID: String
    public let contextID: String
    public let policyVersion: String

    public init(callerID: String, contextID: String, policyVersion: String) {
        self.callerID = callerID
        self.contextID = contextID
        self.policyVersion = policyVersion
    }
}
