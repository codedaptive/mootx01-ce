// UnifiedAuditEntryKey.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
import SubstrateTypes

// MARK: - Entry key

/// Hashable wrapper around the 32-byte content hash. `[UInt8]` is
/// `Hashable` in Swift but the wrapper makes intent explicit and lets
/// the dictionary type signature read cleanly at call sites.
public struct UnifiedAuditEntryKey: Hashable, Sendable, Codable {
    public let id: [UInt8]
    public init(id: [UInt8]) {
        precondition(id.count == 32, "entry key must be 32-byte SHA-256")
        self.id = id
    }
}
