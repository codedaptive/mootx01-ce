#if canImport(Darwin)
import Foundation
import Synchronization

final class Deletions: Sendable {
    private let urls = Mutex<[URL]>([])
    private let fails: Bool
    init(fails: Bool) { self.fails = fails }
    var paths: [URL] { urls.withLock { $0 } }
    func delete(_ url: URL) throws {
        urls.withLock { $0.append(url.standardizedFileURL) }
        if fails { throw CocoaError(.fileWriteNoPermission) }
    }
}
#endif
