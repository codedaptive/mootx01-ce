import Foundation

public protocol ConformanceVectorFolder: Sendable {
    func vectorFiles() throws -> [String: Data]
}
