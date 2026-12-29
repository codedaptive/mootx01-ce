// CommunityLANCoordinator+Stop.swift
// The lan_stop endpoint.
//
// STOP SEMANTICS
// ────────────────────────────────────────────────────────────────────────────
// Only the accept thread uses the listening fd, so only that thread closes it, on
// its way out of the loop. stop() never touches the listener: once an fd number
// is closed, any socket the process opens next can reuse it, and a thread still
// on its way to poll() or accept() would then serve that unrelated socket.
//
// The loop blocks in poll() on the non-blocking listener and on the read end of
// a wake pipe. A stop of an active listener raises the loop's stop flag, writes
// one byte to the pipe, and awaits the thread's exit. The loop exits at its next
// stop-flag check or when poll() reports the pipe readable. The thread closes the
// listener, waits for its in-flight connections to finish (each within its read
// and write deadlines, ioDeadlineSeconds each, plus the time its route takes),
// and then resumes the continuation stop() awaits, so no pool thread is blocked while stop() waits,
// and the listener is closed when stop() returns. stop() then closes both pipe
// ends. The thread never closes them, so the pipe always has a reader when stop()
// writes and the write cannot raise SIGPIPE.
//
// Actor reentrancy lets a concurrent start() or stop() run while the first stop()
// awaits. stop() records its loop's exit as pending, and start() waits for every
// pending exit before it binds: with a fixed port (a nonzero lanPort) the old
// listener holds it until its thread closes it, so an earlier bind would fail
// with EADDRINUSE; port 0 would not collide. A concurrent stop() returns stopped.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import LoopbackHTTP
import Synchronization
import ServingLib

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.LAN")

extension CommunityLANCoordinator {
    // MARK: - Endpoint: moot_community_lan_stop

    /// Stop LAN serving.
    ///
    /// When serving is active, raises the loop's stop flag, writes to its wake
    /// pipe, sets state to .stopped and awaits that accept loop's exit, including
    /// its in-flight connections. The accept thread closes the listening socket,
    /// then waits for those connections, before it signals, so the listener is
    /// closed when stop() returns. Each connection's wait is bounded by its read and
    /// write deadlines (`ioDeadlineSeconds` each) plus the time its route takes. The await
    /// suspends on a continuation resumed by the thread's `defer`, without blocking
    /// a pool thread. Other actor calls can run during the await: a concurrent
    /// stop() finds .stopped and returns stopped at once, and a concurrent start()
    /// waits for the same exit before it binds.
    ///
    /// Idempotent: stopping an already-stopped coordinator returns stopped.
    public func stop() async -> JSONValue {
        switch servingState {
        case let .active(_, _, _, stopFlag, loopExit, wakePipe):
            // 1. Raise the stop flag, then wake the loop. A loop blocked in poll() sees the
            //    pipe readable; a loop handing off a connection or announcing an accept
            //    attempt meets the flag or the readable pipe before it accepts again. stop() never
            //    touches the listening fd: the accept thread is its only user and closes it.
            stopFlag.raised.store(true, ordering: .releasing)
            wakePipe.wake()
            // 2. Publish stopped before awaiting, and record the exit as pending. Another
            //    actor call can run during the await: a stop() sees .stopped, and a
            //    start() waits on the pending exit before it binds.
            servingState = .stopped
            pendingExits.append(loopExit)
            // 3. Await this loop's exit before returning; then it is no longer pending.
            //    Neither a sequential nor a concurrent start() binds before this exit.
            await loopExit.wait()
            pendingExits.removeAll { $0 === loopExit }
            // 4. The loop has exited, so nothing polls the pipe any more.
            wakePipe.closeBothEnds()
            log.info("lan_stop: accept loop exited and closed its listener, serving stopped")
            return LANStopOutcome.stopped.toJSONValue()

        case .stopped:
            // Already stopped — idempotent.
            log.debug("lan_stop: already stopped")
            return LANStopOutcome.stopped.toJSONValue()

        case .interrupted(_):
            // Was interrupted — reset to stopped, return success.
            servingState = .stopped
            log.debug("lan_stop: transitioning from interrupted to stopped")
            return LANStopOutcome.stopped.toJSONValue()

        case .failed(_):
            // Was in failed state — reset to stopped, return success.
            servingState = .stopped
            log.debug("lan_stop: transitioning from failed to stopped")
            return LANStopOutcome.stopped.toJSONValue()
        }
    }
}
