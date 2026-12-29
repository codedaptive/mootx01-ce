// ManagerLaneConnection.swift
//
// One connection the listener serves: its descriptor, its admission slot, and the lock
// its two deadline timers and serving path share.

import Synchronization
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// One served connection: its descriptor, its serving phase, and its admission slot.
///
/// The request-deadline timer, the response-write timer and the serving path share the
/// phase under one lock. The serving path moves it reading -> routing -> writing ->
/// closed, and closes the descriptor under that lock. The read timer shuts the socket
/// down only while reading, so it never cuts an answer; the write timer only while
/// writing, so it cuts only an answer still being written. Neither timer touches a
/// descriptor the serving path has closed (the OS may reuse the number); only the
/// serving path closes it.
final class ManagerLaneConnection: Sendable {
    private enum Phase {
        case reading, routing, writing, closed
    }

    let fd: Int32
    private let admission: ManagerLaneAdmission
    private let phase = Mutex(Phase.reading)

    init(fd: Int32, admission: ManagerLaneAdmission) {
        self.fd = fd
        self.admission = admission
    }

    /// Records that the request read has returned; the read timer does nothing after this.
    func markReadDone() {
        phase.withLock { $0 = .routing }
    }

    /// Records that the answer's write is starting; the write timer may cut it from here.
    func beginWriting() {
        phase.withLock { $0 = .writing }
    }

    /// The request-deadline timer's action: `shutdown(SHUT_RDWR)` while reading, so the
    /// blocked read sees EOF.
    func shutDownIfReading() {
        shutDown(during: .reading)
    }

    /// The response-write timer's action: `shutdown(SHUT_RDWR)` while writing, so the
    /// blocked send fails and the serving path closes the connection.
    func shutDownIfWriting() {
        shutDown(during: .writing)
    }

    private func shutDown(during wanted: Phase) {
        phase.withLock { current in
            guard current == wanted else { return }
            _ = shutdown(fd, SHUT_RDWR)
        }
    }

    /// Marks the connection closed and closes the descriptor under the lock, then frees
    /// the admission slot. The serving path calls it exactly once.
    func close() {
        phase.withLock { current in
            current = .closed
            #if canImport(Glibc)
            _ = Glibc.close(fd)
            #else
            _ = Darwin.close(fd)
            #endif
        }
        admission.release()
    }
}
