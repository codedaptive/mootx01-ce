// CommunityLANCoordinator+Serve.swift
//
// Serves one accepted LAN connection under the I/O deadlines: reads its request,
// sends the response `lanResponse(to:credential:ledgerURL:now:)` gives, and closes
// the connection.
//
// TRANSPORT DESIGN
// ────────────────────────────────────────────────────────────────────────────
// The LAN transport reuses LoopbackHTTP (POSIXSocket, HTTPRequest and
// HTTPResponse) with one
// addition: `listenAnyTCP(port:bindAddress:)` accepts a configurable bind
// address. The bind address is the caller's choice (0.0.0.0 would serve the
// LAN); the shipped daemon builds the coordinator with no authority at
// 127.0.0.1:0 (CommunityResidentMain+MakeCommunityDispatch.swift), as tests do, so it never binds a
// LAN address.
//
// HTTP routes served:
//   GET /records          — list eligible record IDs as JSON array
//   GET /records/{id}     — fetch one record if eligible; 404 otherwise
//   Any other path        — 404
//
// Authentication: every request must carry a valid Bearer token in the
// Authorization header. Wrong or missing token → HTTP 401 (distinguishable
// error). Expired token → HTTP 401 with body {"error":"lan-credential-expired"}.
//
// An ineligible recordID requested directly returns HTTP 404 (not-found-equivalent).
// This applies whether the ID is found but ineligible, or simply unknown — both
// return the same 404 so no information about the existence of ineligible records
// leaks through the LAN surface.

import Dispatch
import Foundation
import LoopbackHTTP
import MootProductIdentity

extension CommunityLANCoordinator {

    /// Reads one request, routes it and answers it, then closes `connection`, which
    /// frees its admission slot. Runs on the connection's own thread; the read and the
    /// send block it, and nothing else.
    ///
    /// The request deadline is `ioDeadlineSeconds` from `acceptedAt`: a timer on a
    /// thread of its own shuts the socket down if the read has not returned by then, so
    /// the read sees EOF and the connection is closed unanswered. The read wakes the
    /// timer when it returns, so on a normal read the timer thread ends at once.
    ///
    /// The answer goes out through `ManagerLaneListener.sendAnswer` with a write deadline
    /// of `ioDeadlineSeconds` from the route returning: a client that stops reading has
    /// its connection shut down and loses only that connection. If the send timeout
    /// cannot be set, the connection is closed unanswered.
    static func serveConnection(
        _ connection: ManagerLaneConnection,
        acceptedAt: DispatchTime,
        credential: LANCredential,
        ledgerURL: URL,
        ioDeadlineSeconds: Int
    ) {
        let readReturned = DispatchSemaphore(value: 0)
        // Its own thread, not a dispatch queue: a global queue's timer can fire seconds
        // late when the pool is busy, and the deadline is what frees the connection.
        let timer = Thread {
            if readReturned.wait(timeout: acceptedAt + .seconds(ioDeadlineSeconds)) == .timedOut {
                connection.shutDownIfReading()
            }
        }
        timer.name = "\(MootProductIdentity.productRoot).community.lan.request-deadline"
        timer.start()
        // LAN requests are GETs with no body; 8 KB is ample for their headers.
        let request = HTTPRequest.read(fd: connection.fd, maxHeaderBytes: 8 * 1024, maxBodyBytes: 0)
        connection.markReadDone()
        readReturned.signal()
        guard let request else {
            connection.close()
            return
        }
        let answer = lanResponse(to: request, credential: credential, ledgerURL: ledgerURL, now: Date())
        ManagerLaneListener.sendAnswer(answer, on: connection, routedAt: DispatchTime.now(),
                                       writeDeadlineSeconds: ioDeadlineSeconds)
    }
}
