// ListenUnixTests.swift
//
// Contract V6.1: listenUnix removes a stale file, binds, chmods it to 0600, and accepts a client.
// This test is in the integration group because it binds a real UDS file under /tmp
// and sets the process-wide umask(0). Its random path fits sun_path on Darwin and Linux.

import Testing
import Foundation
@testable import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

@Suite("V6 listenUnix: stale-file removal, 0600 mode, and accept")
struct ListenUnixTests {

    @Test("V6.1 listenUnix removes a stale file, binds at 0600, and accepts a client")
    func removesStaleFileBindsOwnerOnlyAndAccepts() throws {
        // Eight hex digits from a UUID keep the path short and unlikely to repeat across runs.
        let token = String(UUID().uuidString.lowercased().prefix(8))
        let path = "/tmp/lbh-\(token).sock"
        try #require(path.utf8.count < 104, "the socket path must fit sun_path")
        // Registered before listenUnix, so the file is removed even when the bind fails.
        defer { unlink(path) }

        // A regular file at the path. listenUnix must remove it, or bind fails with EADDRINUSE.
        try #require(FileManager.default.createFile(atPath: path, contents: Data("stale".utf8)))
        var before = stat()
        try #require(stat(path, &before) == 0)
        #expect(before.st_mode & mode_t(S_IFMT) == mode_t(S_IFREG), "the fixture must be a regular file")

        // umask(0) for the bind: a restrictive runner umask (e.g. 077) would make bind(2) create the
        // file 0600 by itself, so the mode check below could not tell whether listenUnix's own chmod ran.
        let savedUmask = umask(0)
        defer { umask(savedUmask) }
        let listenFD = try POSIXSocket.listenUnix(path: path)
        umask(savedUmask)
        defer { close(listenFD) }

        // The mode is checked on the socket file itself. The 0600 chmod is the access gate for the
        // privileged control channel, so a wider mode would be a security regression.
        var after = stat()
        try #require(stat(path, &after) == 0)
        #expect(after.st_mode & mode_t(S_IFMT) == mode_t(S_IFSOCK), "listenUnix must leave a socket at path")
        #expect(after.st_mode & 0o777 == 0o600, "the socket file must be owner-only (0600)")

        let client = socket(AF_UNIX, SOCK_STREAM, 0)
        try #require(client >= 0)
        defer { close(client) }
        var addr = sockaddr_un()
        addr.sun_family = sa_family_t(AF_UNIX)
        // Copy the path into sun_path, leaving the final byte for the NUL terminator.
        let pathBytes = Array(path.utf8)
        withUnsafeMutableBytes(of: &addr.sun_path) { raw in
            for (i, byte) in pathBytes.prefix(raw.count - 1).enumerated() {
                raw[i] = byte
            }
        }
        let connectResult = withUnsafePointer(to: &addr) { p in
            p.withMemoryRebound(to: sockaddr.self, capacity: 1) { sa in
                connect(client, sa, socklen_t(MemoryLayout<sockaddr_un>.size))
            }
        }
        // acceptOne blocks while no connection is pending. Connecting first means the accept
        // cannot hang, even if the listen is wrong.
        try #require(connectResult == 0, "a client must reach \(path)")

        let accepted = try #require(POSIXSocket.acceptOne(listenFD))
        defer { close(accepted) }
    }
}
