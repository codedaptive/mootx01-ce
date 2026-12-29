import Foundation

/// True when `path` names an existing regular file. `stat` follows symbolic links, so a link to a
/// regular file counts. A dangling link does not: `stat` fails on it, so nothing is opened through
/// it.
func isExistingRegularFile(_ path: String) -> Bool {
    var info = stat()
    guard stat(path, &info) == 0 else { return false }
    return (info.st_mode & S_IFMT) == S_IFREG
}
