// ManagerLaneListener+Serve.swift
//
// How the listener answers one accepted connection: each is read on a dispatch queue,
// routed in a Task, and answered on a thread of its own, so no blocking socket call runs on
// Swift's cooperative thread pool; at most `maximumConnections` are served at once, each
// request must arrive within `requestDeadlineSeconds`, and each admitted answer must be
// written within the listener's write deadline (`responseWriteDeadlineSeconds` by default).
// Nothing here logs a request, a token or a body.

import Foundation
import LoopbackHTTP
#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension ManagerLaneListener {
    /// Answers 503 `{"error":"busy"}` with `Retry-After: 1` and closes the connection
    /// without reading any of it. The send waits at most `busySendTimeoutSeconds`.
    static func refuseBusy(_ fd: Int32) {
        var timeout = timeval(tv_sec: busySendTimeoutSeconds, tv_usec: 0)
        if setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0 {
            var busy = HTTPResponse.json(status: 503, body: Data(#"{"error":"busy"}"#.utf8))
            busy.headers["Retry-After"] = "1"
            busy.send(fd: fd)
        }
        close(fd)
    }

    /// Reads one request off a dispatch queue, routes it in a Task, answers once on a
    /// thread of its own and closes the connection. The read and the send block, so neither
    /// runs on the cooperative thread pool: sixteen stalled sends there would hold up
    /// to sixteen of its threads for the whole write deadline. A request that is
    /// unreadable, or whose headers stop for `receiveTimeoutSeconds`, is closed
    /// unanswered; a body that stops that long is cut short and answered 413 by the router.
    ///
    /// The read deadline bounds the request: a timer `requestDeadlineSeconds` after the
    /// accept shuts the socket down if the read has not returned, so the read sees EOF.
    /// Headers cut off that way close the connection unanswered. A body cut off that
    /// way comes back truncated, and the router's 413 goes to a shut socket, so the
    /// client sees no answer either way.
    ///
    /// The write deadline bounds the answer, counted from the route returning: each send
    /// waits at most `writeDeadlineSeconds`, the listener's write deadline
    /// (`responseWriteDeadlineSeconds` by default), and a timer that long after the route
    /// returns shuts the socket down if the answer is still being written. The send and
    /// the timer each run on a thread of their own, so neither waits for a dispatch pool
    /// thread to start. A client that stops reading loses its connection and its slot.
    /// If the send timeout cannot be set, the connection is closed unanswered. The time
    /// the route takes is bounded by neither.
    static func serve(_ connection: ManagerLaneConnection, router: ManagerLaneRouter, writeDeadlineSeconds: Int) {
        let fd = connection.fd
        var timeout = timeval(tv_sec: receiveTimeoutSeconds, tv_usec: 0)
        guard setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0 else {
            connection.markReadDone()
            connection.close()
            return
        }
        let deadline = DispatchWorkItem { connection.shutDownIfReading() }
        DispatchQueue.global(qos: .utility).asyncAfter(
            deadline: .now() + .seconds(requestDeadlineSeconds), execute: deadline)
        DispatchQueue.global(qos: .userInitiated).async {
            let request = HTTPRequest.read(fd: fd, maxBodyBytes: maxBodyBytes)
            connection.markReadDone()
            deadline.cancel()
            guard let request else {
                connection.close()
                return
            }
            Task {
                let answer = await router.route(request)
                let routedAt = DispatchTime.now()
                startThread(named: "manager-lane-write") {
                    sendAnswer(answer, on: connection, routedAt: routedAt,
                               writeDeadlineSeconds: writeDeadlineSeconds)
                }
            }
        }
    }

    /// Sends `answer` under the write deadline counted from `routedAt`, then closes the
    /// connection. The timer waits on its own thread for the deadline or for the send to
    /// finish, whichever comes first; if the deadline has already passed it fires at once.
    /// The manager lane and the community LAN listener both answer through it.
    static func sendAnswer(_ answer: HTTPResponse, on connection: ManagerLaneConnection,
                           routedAt: DispatchTime, writeDeadlineSeconds: Int) {
        let fd = connection.fd
        var timeout = timeval(tv_sec: writeDeadlineSeconds, tv_usec: 0)
        guard setsockopt(fd, SOL_SOCKET, SO_SNDTIMEO, &timeout, socklen_t(MemoryLayout<timeval>.size)) == 0 else {
            connection.close()
            return
        }
        connection.beginWriting()
        let sent = DispatchSemaphore(value: 0)
        startThread(named: "manager-lane-write-deadline") {
            if sent.wait(timeout: routedAt + .seconds(writeDeadlineSeconds)) == .timedOut {
                connection.shutDownIfWriting()
            }
        }
        answer.send(fd: fd)
        sent.signal()
        connection.close()
    }

    /// Runs `body` on a new thread of its own, so a blocking send or a deadline wait never
    /// waits for, or holds, a dispatch pool thread. The thread ends when `body` returns.
    private static func startThread(named name: String, _ body: @escaping @Sendable () -> Void) {
        let thread = Thread(block: body)
        thread.name = name
        thread.start()
    }
}
