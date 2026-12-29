// ControlChannel+Connection.swift
//
// Reading one request line and dispatching its verb.

import Dispatch
import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension ControlChannel {
    // MARK: - Connection handling

    /// Await a deadline-bounded request read off the actor, then dispatch the verb
    /// on the actor and write the JSON result. Failed reads close without a reply.
    func serve(_ fd: Int32) async {
        defer {
            close(fd)
            serveCompletionHook?()
        }
        guard let line = await Self.readLineOffPool(fd) else { return }
        // Split on the first tab: path before, optional JSON body after.
        let (path, body): (String, Data) = {
            if let tab = line.firstIndex(of: "\t") {
                let p = String(line[line.startIndex..<tab])
                let b = String(line[line.index(after: tab)...])
                return (p.trimmingCharacters(in: .whitespacesAndNewlines), Data(b.utf8))
            }
            return (line.trimmingCharacters(in: .whitespacesAndNewlines), Data())
        }()

        let response = await api.applyControl(path: path, body: body)
        var out = response.json
        out.append(Data("\n".utf8))
        POSIXSocket.sendAll(fd, out)
    }

    /// Suspend the task while a GCD worker reads, leaving both the actor and the
    /// Swift cooperative pool available to other connections and stop().
    private nonisolated static func readLineOffPool(_ fd: Int32) async -> String? {
        await withCheckedContinuation { (continuation: CheckedContinuation<String?, Never>) in
            DispatchQueue.global(qos: .userInitiated).async {
                let deadline = DispatchTime.now() + Self.controlReadDeadline
                continuation.resume(returning: Self.readLine(fd, deadline: deadline))
            }
        }
    }

    /// Read until the first newline (the request terminator), returning the line
    /// without the newline. Cap the request and bound every wait by the remaining
    /// total deadline so trickling bytes cannot renew the read window. Each recv
    /// follows a poll() readiness report; a timeout or error returns nil and
    /// nothing is dispatched.
    private nonisolated static func readLine(_ fd: Int32, deadline: DispatchTime) -> String? {
        var buffer = Data()
        let cap = 64 * 1024
        while true {
            if let nl = buffer.firstIndex(of: 0x0A) {
                // Validate bytes without Foundation's BOM-stripping text decoding.
                return String(validating: buffer[buffer.startIndex..<nl], as: UTF8.self)
            }
            if buffer.count > cap { return nil }
            guard waitReadable(fd, deadline: deadline) else { return nil }
            // Timeout/error must not dispatch a partially received command.
            guard let chunk = POSIXSocket.recv(fd, max: 16 * 1024) else {
                if errno == EINTR { continue }
                return nil
            }
            if chunk.isEmpty {
                // Connection closed; return whatever line we have, if any.
                return buffer.isEmpty ? nil : String(validating: buffer, as: UTF8.self)
            }
            buffer.append(chunk)
        }
    }

    /// Wait in poll() until `fd` is readable or hung up, or the deadline passes.
    /// Returns false on timeout or a poll error; an interrupted poll retries with
    /// the recomputed remaining time.
    private nonisolated static func waitReadable(_ fd: Int32, deadline: DispatchTime) -> Bool {
        while true {
            let now = DispatchTime.now().uptimeNanoseconds
            guard now < deadline.uptimeNanoseconds else { return false }
            // Round up to whole milliseconds so a sub-millisecond remainder still
            // waits at least 1 ms instead of polling with a zero (immediate) timeout.
            let remainingMilliseconds = Int32(clamping: (deadline.uptimeNanoseconds - now - 1) / 1_000_000 + 1)
            var readiness = pollfd(fd: fd, events: Int16(POLLIN), revents: 0)
            let ready = poll(&readiness, 1, remainingMilliseconds)
            if ready > 0 { return true }
            guard ready < 0, errno == EINTR else { return false }
        }
    }
}
