import Foundation

/// True when an entry exists at `path` by lstat. A dangling symbolic link counts as present.
public func entryExists(_ path: String) -> Bool {
    var info = stat()
    return lstat(path, &info) == 0
}
