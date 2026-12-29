import Foundation
import LoopbackHTTP
import ServingLib

struct SSEStreamEventSink: ServingEventStreamSink {
    let stream: SSEStream

    func writeHead() -> Bool {
        stream.writeHead()
    }

    func writeRaw(_ bytes: Data) -> Bool {
        POSIXSocket.sendAll(stream.fd, bytes)
    }
}
