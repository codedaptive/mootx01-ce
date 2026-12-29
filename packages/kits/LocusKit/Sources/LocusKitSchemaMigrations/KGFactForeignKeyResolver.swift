import Foundation

public protocol KGFactForeignKeyResolver: Sendable {
    func lineageID(forStableSourceKey key: String) -> UUID
}
