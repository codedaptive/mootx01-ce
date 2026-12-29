import Foundation

public func estateBytes(at url: URL) -> [String: Data?] {
    var bytes: [String: Data?] = [:]
    for suffix in ["", "-wal"] {
        bytes[suffix] = FileManager.default.contents(atPath: url.path + suffix)
    }
    return bytes
}
