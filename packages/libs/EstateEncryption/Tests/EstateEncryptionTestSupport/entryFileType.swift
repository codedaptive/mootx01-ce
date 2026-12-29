import Foundation

/// File-type bits of the entry at `url`, links not followed; nil when nothing is there.
public func entryFileType(_ url: URL) -> mode_t? {
    var info = stat()
    guard lstat(url.path, &info) == 0 else { return nil }
    return info.st_mode & S_IFMT
}
