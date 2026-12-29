import Foundation

public protocol CoreAIEngineCompileGuard: Sendable {
    func compile<T>(_ asset: URL, _ load: () async throws -> T) async throws -> T
}
