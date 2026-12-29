// GSetAuditLogError.swift

import Foundation

/// Errors from attempts to change a log's content for an existing entry id.
public enum GSetAuditLogError: Error, Equatable, Sendable {
    /// The supplied id already identifies an entry with different content.
    case idCollision(id: [UInt8])
}
