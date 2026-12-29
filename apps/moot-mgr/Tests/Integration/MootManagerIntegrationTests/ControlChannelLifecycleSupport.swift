// ControlChannelLifecycleSupport.swift
//
// The accept thread's observation, a bounded stop, and the
// rescue connection for the control channel lifecycle tests.

import Testing
import Foundation
import ObserverSink
@testable import MootManager
@testable import MootManagerTestSupport

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Only the Foundation thread's synchronized completion status crosses isolation.
/// The immutable reference is never used to start, cancel, or mutate the thread.
struct AcceptThreadObservation: @unchecked Sendable {
    let thread: Thread
    var isFinished: Bool { thread.isFinished }
}

/// Observe an unstructured stop task without making a hung checked continuation
/// part of the test's structured lifetime. Every wait runs off the cooperative pool
/// and returns at its own deadline, including when the rescue connection fails.
final class BoundedControlStop: @unchecked Sendable {
    private let group = DispatchGroup()
    private let lock = NSLock()
    private var completion: Bool?

    init(channel: ControlChannel, thread: AcceptThreadObservation?) {
        group.enter()
        Task {
            await channel.stop()
            lock.withLock { completion = thread?.isFinished == true }
            group.leave()
        }
    }

    var threadFinishedAtReturn: Bool? { lock.withLock { completion } }

    func wait(seconds: Int) async -> Bool {
        await withCheckedContinuation { continuation in
            DispatchQueue.global(qos: .userInitiated).async { [self] in
                continuation.resume(returning: group.wait(timeout: .now() + .seconds(seconds)) == .success)
            }
        }
    }
}

/// All paths are short, generated test paths. Use a nonblocking connection for
/// rescue so even a full listen backlog cannot strand the test's cleanup worker.
func lifecycleSocketAddress(_ path: String) -> sockaddr_un {
    var address = sockaddr_un()
    address.sun_family = sa_family_t(AF_UNIX)
    let capacity = MemoryLayout.size(ofValue: address.sun_path)
    precondition(path.utf8.count < capacity)
    _ = path.withCString { source in
        withUnsafeMutablePointer(to: &address.sun_path) { destination in
            destination.withMemoryRebound(to: CChar.self, capacity: capacity) {
                strncpy($0, source, capacity - 1)
            }
        }
    }
    return address
}

func connectLifecycleRescue(_ path: String) async -> Bool {
    await withCheckedContinuation { continuation in
        DispatchQueue.global(qos: .userInitiated).async {
            let fd = socket(AF_UNIX, SOCK_STREAM, 0)
            guard fd >= 0 else { continuation.resume(returning: false); return }
            defer { close(fd) }
            guard fcntl(fd, F_SETFL, O_NONBLOCK) == 0 else {
                continuation.resume(returning: false)
                return
            }
            var address = lifecycleSocketAddress(path)
            let result = withUnsafePointer(to: &address) { pointer in
                pointer.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                    connect(fd, $0, socklen_t(MemoryLayout<sockaddr_un>.size))
                }
            }
            continuation.resume(returning: result == 0)
        }
    }
}
