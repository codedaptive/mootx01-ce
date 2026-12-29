import Foundation

/// The target stored by the symbolic link at `url`, or nil when `url` is not a
/// symbolic link. The link is read without being followed.
public func symbolicLinkTarget(at url: URL) -> String? {
    try? FileManager.default.destinationOfSymbolicLink(atPath: url.path)
}
