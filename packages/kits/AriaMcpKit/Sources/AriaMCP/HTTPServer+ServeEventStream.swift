import LoopbackHTTP
import ServingLib

extension HTTPServer {
    static func serveEventStream(_ fd: Int32, sseGate: ConcurrencyGate) async {
        guard sseGate.tryEnqueue() else {
            capacityResponse().send(fd: fd)
            return
        }
        await sseGate.waitForSlot()
        defer { sseGate.release() }

        await driveSSEHeartbeat(sink: SSEStreamEventSink(stream: SSEStream(fd: fd)), sleeper: TaskServingSleeper())
    }
}
