import Foundation

/// True when `path` is a real directory by lstat whose `inner` file still holds `innerBytes`. A
/// symbolic link to a directory does not count: the guard never follows a link.
public func directoryIsIntact(_ path: String) -> Bool {
    guard isRealDirectory(path) else { return false }
    let inner = URL(fileURLWithPath: path).appendingPathComponent("inner")
    return (try? Data(contentsOf: inner)) == innerBytes
}
