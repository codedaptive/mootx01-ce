import Foundation
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPServer {
    static func receiveBeforeDeadline(
        fd: Int32, max maximumBytes: Int, deadline: UInt64
    ) -> Data? {
        let now = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)
        guard now < deadline, maximumBytes > 0 else { return nil }
        let remaining = deadline - now
        var tv = timeval(
            tv_sec: Int(remaining / 1_000_000_000),
            tv_usec: Int32(max(1, (remaining % 1_000_000_000) / 1_000))
        )
        guard setsockopt(
            fd, SOL_SOCKET, SO_RCVTIMEO, &tv, socklen_t(MemoryLayout<timeval>.size)
        ) == 0 else { return nil }
        guard let chunk = POSIXSocket.recv(fd, max: maximumBytes), !chunk.isEmpty else { return nil }
        guard clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) <= deadline else { return nil }
        return chunk
    }
}
