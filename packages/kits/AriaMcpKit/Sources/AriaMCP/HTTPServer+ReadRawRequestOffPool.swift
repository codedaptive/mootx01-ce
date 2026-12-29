// HTTPServer+ReadRawRequestOffPool.swift

import Foundation
import MootProductIdentity

extension HTTPServer {
    /// The thread carries the stable name `MootProductIdentity.Queues.ariaHTTPRawRead`,
    /// which the test gate asserts. Returning to a shared pool would break that
    /// assertion deterministically, even without pool saturation.
    static func readRawRequestOffPool(
        fd: Int32,
        maxBodyBytes: Int,
        timeoutNanoseconds: UInt64 = 30_000_000_000,
        afterRegistration: (@Sendable () -> Void)? = nil
    ) async -> Data? {
        let owner = HTTPReadSocketOwner()
        return await withTaskCancellationHandler {
            await withCheckedContinuation { (continuation: CheckedContinuation<Data?, Never>) in
                let thread = Thread {
                    guard owner.register(fd) else {
                        continuation.resume(returning: nil)
                        return
                    }
                    afterRegistration?()
                    let raw = Self.readRawRequest(
                        fd: fd,
                        maxBodyBytes: maxBodyBytes,
                        timeoutNanoseconds: timeoutNanoseconds
                    )
                    continuation.resume(returning: owner.complete(fd) ? raw : nil)
                }
                // Stable name so the test gate can assert the read is NOT running
                // on the shared pool. A pool worker does not carry this name.
                thread.name = MootProductIdentity.Queues.ariaHTTPRawRead
                thread.start()
            }
        } onCancel: {
            owner.shutdownNow()
        }
    }
}
