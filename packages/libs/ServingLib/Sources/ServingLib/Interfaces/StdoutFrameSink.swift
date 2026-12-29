import Foundation

public protocol StdoutFrameSink: Sendable {
    func write(_ bytes: Data) async
}
