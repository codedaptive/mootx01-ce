import Foundation

public func driveSSEHeartbeat(
    sink: any ServingEventStreamSink,
    sleeper: any ServingSleeper,
    interval: Duration = .seconds(15)
) async {
    guard sink.writeHead() else { return }
    while !Task.isCancelled {
        do {
            try await sleeper.sleep(for: interval)
        } catch {
            return
        }
        guard sink.writeRaw(Data(": heartbeat\n\n".utf8)) else { return }
    }
}
