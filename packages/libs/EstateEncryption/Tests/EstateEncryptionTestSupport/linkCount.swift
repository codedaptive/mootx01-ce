import Foundation
import Testing

/// Hard-link count (`st_nlink`) of the entry at `url`, links not followed.
public func linkCount(_ url: URL) -> nlink_t {
    var info = stat()
    #expect(lstat(url.path, &info) == 0)
    return info.st_nlink
}
