import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

// MARK: - Error

public enum SensitivityRetractionError: Error, Sendable, Equatable {
    case missingRowIdentifier(table: String)
    case streamTerminated(table: String, rowKey: UUID)
    case streamDropped(table: String, rowKey: UUID)
}
