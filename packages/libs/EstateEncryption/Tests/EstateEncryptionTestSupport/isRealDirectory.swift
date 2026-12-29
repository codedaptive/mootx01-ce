import Foundation

/// True when `path` is a real directory by lstat. A symbolic link to a directory is not one,
/// because the guard does not follow links.
public func isRealDirectory(_ path: String) -> Bool {
    var info = stat()
    guard lstat(path, &info) == 0 else { return false }
    return (info.st_mode & S_IFMT) == S_IFDIR
}
