import Foundation

/// True when an entry exists at `url` by lstat, as `entryExists(_:)` on its path.
public func entryExists(_ url: URL) -> Bool {
    entryExists(url.path)
}
