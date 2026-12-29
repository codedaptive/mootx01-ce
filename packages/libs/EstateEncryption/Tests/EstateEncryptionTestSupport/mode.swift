import Foundation
import Testing

/// Permission bits of the entry at `url`, links not followed.
public func mode(_ url: URL) -> mode_t {
    var info = stat()
    #expect(lstat(url.path, &info) == 0)
    return info.st_mode & 0o7777
}
