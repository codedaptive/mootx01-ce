import Foundation

/// `lstat(2)` on `path`, which does not follow a final symbolic link. Returns the call's result,
/// and the `errno` read straight after the call when it failed (zero when it succeeded).
public func lstatOutcome(_ path: String) -> (result: Int32, error: Int32) {
    var info = stat()
    let result = lstat(path, &info)
    return (result: result, error: result == 0 ? 0 : errno)
}
