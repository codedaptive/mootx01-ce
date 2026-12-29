import Foundation

/// The bytes of the file at `url`, or nil when nothing readable is there.
public func bytes(at url: URL) -> Data? {
    try? Data(contentsOf: url)
}
