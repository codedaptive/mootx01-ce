#if os(macOS)
import Foundation

/// The child's frames: written one at a time on the serial write queue, read
/// on a thread of their own, in order.
extension MootAIProcess {
    /// How the reading of a child's frames went: a frame, or the end of the
    /// reading. `pipeEnded` is true when the pipe itself ended (an end of file
    /// or a failed read), which a crash causes; a frame that does not decode
    /// is the protocol fault of a child still running, and is false.
    enum ReadEvent: Sendable {
        case frame(MootAIProtocol.Response)
        case ended(String, pipeEnded: Bool)
    }

    /// Write `request` as one frame, after every frame written before it;
    /// `failed` is called when the write fails.
    func write(_ request: MootAIProtocol.Request, failed: @escaping @Sendable (String) -> Void) {
        writes.async { [stdin] in
            do { try MootAIProtocol.write(request, to: stdin) } catch { failed(String(describing: error)) }
        }
    }

    /// Read every frame on a thread of its own and hand each to `deliver`, in
    /// order, then the end of the pipe. The reading thread owns stdout's read
    /// end from this call on and closes it once its reading ends, on every path.
    func readFrames(_ deliver: @escaping @Sendable (ReadEvent) async -> Void) {
        let (events, sink) = AsyncStream.makeStream(of: ReadEvent.self)
        let stdout = stdout
        lock.lock()
        readerOwnsStdout = true
        lock.unlock()
        Thread.detachNewThread {
            do {
                while let response = try MootAIProtocol.read(
                    MootAIProtocol.Response.self, from: stdout, allowCleanEOF: true) {
                    sink.yield(.frame(response))
                }
                sink.yield(.ended("pipe ended: end of file", pipeEnded: true))
            } catch MootAIProtocol.ProtocolError.unexpectedEOF {
                sink.yield(.ended("pipe ended inside a frame", pipeEnded: true))
            } catch let fault as MootAIProtocol.ProtocolError {
                sink.yield(.ended("answered out of protocol: \(fault)", pipeEnded: false))
            } catch {
                sink.yield(.ended("pipe ended: \(error)", pipeEnded: true))
            }
            try? stdout.close()
            sink.finish()
        }
        Task { for await event in events { await deliver(event) } }
    }
}
#endif
