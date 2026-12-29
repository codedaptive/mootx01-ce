import Foundation
import GeniusLocusKit
import MootCommunityDaemon

/// Per-test scratch directory, with the shared estate host over it. A test
/// opens its estate on it with `openEstate(at:)`.
public struct ReviewScratch {
    public let url: URL
    public var layoutURL: URL { url }
    public var estateURL: URL { url.appendingPathComponent("estate.sqlite") }
    /// The shared estate host over a transient record on this directory:
    /// plaintext, identity in memory, never written to any catalog file. Every
    /// coordinator a test builds over this scratch shares it, as the daemon's do.
    public let host: CommunityEstateHost

    public init() throws {
        url = FileManager.default.temporaryDirectory
            .appendingPathComponent("b1-review-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(
            at: url, withIntermediateDirectories: true,
            attributes: [.posixPermissions: 0o700]
        )
        host = CommunityEstateHost(
            record: EstateRecord(name: url.lastPathComponent, directory: url, kind: .transient),
            kit: GeniusLocusKit(), ownerIdentifier: "com.mootx01.daemon.test")
    }

    public func remove() { try? FileManager.default.removeItem(at: url) }
}
