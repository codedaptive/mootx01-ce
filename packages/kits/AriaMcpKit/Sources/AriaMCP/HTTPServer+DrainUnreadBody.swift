import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPServer {
    static func drainUnreadBody(fd: Int32) async {
        shutdown(fd, SHUT_WR)
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            DispatchQueue.global(qos: .userInitiated).async {
                let deadline = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW) + 1_000_000_000
                while receiveBeforeDeadline(fd: fd, max: 16 * 1024, deadline: deadline) != nil {}
                continuation.resume()
            }
        }
    }
}
