// HTTPServer+ReadRawRequest.swift

import Foundation
import LoopbackHTTP
import ServingLib

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPServer {
    static func readRawRequest(
        fd: Int32,
        maxBodyBytes: Int,
        maxHeaderBytes: Int = 64 * 1024,
        timeoutNanoseconds: UInt64 = 30_000_000_000
    ) -> Data? {
        let terminator = Data([0x0D, 0x0A, 0x0D, 0x0A])
        let started = clock_gettime_nsec_np(CLOCK_MONOTONIC_RAW)
        let (deadline, overflow) = started.addingReportingOverflow(timeoutNanoseconds)
        guard !overflow else { return nil }
        var buffer = Data()
        var headerEnd: Range<Data.Index>?
        while headerEnd == nil {
            if let found = buffer.range(of: terminator) { headerEnd = found; break }
            if buffer.count >= maxHeaderBytes { return nil }
            // Read the head one byte at a time. Until CRLFCRLF arrives we do not
            // know whether the request is an unauthenticated handshake, whose
            // body cap is 8 KiB, or a regular authenticated RPC. A wide recv can
            // pull body bytes into memory before that decision and silently
            // defeat the smaller cap.
            guard let chunk = receiveBeforeDeadline(fd: fd, max: 1, deadline: deadline),
                  !chunk.isEmpty else { return nil }
            buffer.append(chunk)
        }
        guard let headerEnd else { return nil }

        let head = Data(buffer[buffer.startIndex..<headerEnd.upperBound])
        guard let parsed = Self.legacyCollapsedRequest(head, maxBodyBytes: 0),
              let headerText = String(data: head, encoding: .utf8) else { return nil }
        guard isLoopbackHost(parsed.headers["host"]) else { return head }
        let requestTarget = headerText.components(separatedBy: "\r\n").first?
            .split(separator: " ").dropFirst().first.map(String.init)
        let declared = parsed.contentLength

        var body = Data(buffer[headerEnd.upperBound...])
        if declared > 0 {
            // Challenge and establishment are unauthenticated inputs. Their
            // 8-KiB protocol cap is applied to the socket read itself, not only
            // later by strictJSONObject after a larger allocation has happened.
            let routeCap: Int
            if requestTarget == ServingProfile.mootx01.challengePath
                || requestTarget == ServingProfile.mootx01.establishPath {
                routeCap = min(maxBodyBytes, FirstPartyAuthProtocol.handshakeMaxBodyBytes)
            } else {
                routeCap = maxBodyBytes
            }
            let want = min(declared, routeCap)
            while body.count < want {
                guard let chunk = receiveBeforeDeadline(
                    fd: fd, max: min(16 * 1024, want - body.count), deadline: deadline
                ), !chunk.isEmpty else { break }
                body.append(chunk)
            }
            if body.count > want { body = body.prefix(want) }
        }
        // With no Content-Length, or 0, nothing further is read. Whatever already sat
        // in the buffer is handed on: the legacy view discards it, and the strict
        // view refuses it, which is the correct answer on the authenticated lane.
        return head + body
    }
}
