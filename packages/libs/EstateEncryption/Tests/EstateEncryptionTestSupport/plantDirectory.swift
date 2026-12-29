import Foundation

/// Creates a real directory at `url` holding one file, `inner`, with `innerBytes`.
public func plantDirectory(at url: URL) throws {
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: false)
    try innerBytes.write(to: url.appendingPathComponent("inner"))
}
