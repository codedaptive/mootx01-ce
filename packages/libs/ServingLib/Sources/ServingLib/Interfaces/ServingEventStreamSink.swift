import Foundation

public protocol ServingEventStreamSink: Sendable {
    func writeHead() -> Bool
    func writeRaw(_ bytes: Data) -> Bool
}
