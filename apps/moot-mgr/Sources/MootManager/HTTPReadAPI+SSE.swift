// HTTPReadAPI+SSE.swift
//
// The SSE live tail of `GET /api/events`.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    // MARK: - SSE live tail

    /// Stream recent events as Server-Sent Events. Holds the connection open and
    /// polls the store on a fixed cadence, emitting events newer than the last
    /// one sent. Metadata only — same projection as the snapshot path. Closes
    /// the fd when the stream ends.
    ///
    /// The poll cadence (not a push) is deliberate: the store has no
    /// change-notification hook, so the live tail is a bounded poll. 1s keeps
    /// the dashboard feeling live without hammering SQLite. The stream is bounded
    /// by a deadline so a forgotten client cannot run forever in a headless
    /// context; the browser reconnects automatically.
    func streamEvents(fd: Int32) async {
        // LoopbackHTTP owns the SSE wire framing (the text/event-stream head and
        // the `data: …` frame encoding); this method owns the stream's source
        // (the store poll), its cadence, and the connection lifetime.
        let sse = SSEStream(fd: fd)
        guard sse.writeHead() else { close(fd); return }

        var lastSent = Date(timeIntervalSince1970: 0)
        let deadline = clock().addingTimeInterval(3600)

        while clock() < deadline && running.get() {
            let snapshot: EventsPayload
            do { snapshot = try await manager.eventsPayload(limit: 200) }
            catch { break }
            // eventsPayload is newest-first; emit oldest-of-the-new first so the
            // client sees chronological order, and advance lastSent.
            let fresh = snapshot.events.reversed().filter { ev in
                guard let d = Self.parseISO(ev.ts) else { return false }
                return d > lastSent
            }
            var sendFailed = false
            for ev in fresh {
                if let d = Self.parseISO(ev.ts) { lastSent = max(lastSent, d) }
                if let data = try? APIJSON.encode(ev),
                   let json = String(data: data, encoding: .utf8) {
                    if !sse.send(json) {
                        sendFailed = true; break
                    }
                }
            }
            if sendFailed { break }   // peer hung up
            try? await Task.sleep(nanoseconds: 1_000_000_000)
        }
        close(fd)
    }

    /// Parse an ISO-8601 UTC timestamp produced by `MootManager.iso8601String`.
    static func parseISO(_ s: String) -> Date? {
        MootManager.iso8601Date(from: s)
    }
}
