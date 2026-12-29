import Foundation

public func readReserveBytes(at url: URL) throws -> UInt8? {
    let data = try Data(contentsOf: url)
    guard data.count >= 100 else { return nil }
    return data[20]
}
