import Foundation

public func mainFileBytes(_ url: URL) throws -> Data {
    try Data(contentsOf: url)
}
