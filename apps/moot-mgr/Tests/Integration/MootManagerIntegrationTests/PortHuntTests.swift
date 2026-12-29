// PortHuntTests.swift — spec §12 port selection for the moot-mgr resident host.
//
// Default (non-explicit) port hunts upward by retrying the bind on the next
// candidate; an explicitly requested port is exact — busy fails. The §12
// mgr.port file is maintained only by hosts whose config names a `portFileURL`,
// recorded with the BOUND port, and removed on clean stop only when this host
// wrote it.

import Foundation
import LoopbackHTTP
import Testing

@testable import MootManager
@testable import MootManagerTestSupport

@Suite("ResidentHost — §12 port selection")
struct PortHuntTests {

    private let token = "0123456789abcdef0123456789abcdef"

    private func freshConfig(
        httpPort: UInt16,
        httpPortExplicit: Bool = true,
        portFileURL: URL? = nil
    ) -> ResidentHostConfig {
        let estates = integrationTempEstatesDir(tag: "mm-hunt-est")
        return ResidentHostConfig(
            manager: ManagerConfig(
                storeURL: integrationTempStoreURL(tag: "mm-hunt"),
                retentionWindow: 1000
            ),
            httpPort: httpPort,
            controlToken: token,
            controlSocketPath: integrationTempSocketPath(tag: "mm-h"),
            estatesDirectory: estates,
            httpPortExplicit: httpPortExplicit,
            portFileURL: portFileURL,
            estateKeyService: testEstateKeyService(for: estates),
            postureSource: .defaultEstate
        )
    }

    /// Occupy an OS-assigned port ON 127.0.0.1 with a plain BSD socket (no
    /// reuse flags) so the host's LoopbackHTTP bind — which targets
    /// 127.0.0.1 specifically — genuinely conflicts. (An NWListener occupier
    /// binds the wildcard address, which does NOT conflict with a specific
    /// 127.0.0.1 bind.) Returns (fd, port); caller closes the fd.
    private func occupyPort() throws -> (Int32, UInt16) {
        let fd = socket(AF_INET, SOCK_STREAM, 0)
        #expect(fd >= 0)
        var addr = sockaddr_in()
        addr.sin_family = sa_family_t(AF_INET)
        addr.sin_port = 0 // OS-assigned
        addr.sin_addr.s_addr = inet_addr("127.0.0.1")
        let bindResult = withUnsafePointer(to: &addr) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                Darwin.bind(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
            }
        }
        #expect(bindResult == 0)
        #expect(listen(fd, 1) == 0)
        var bound = sockaddr_in()
        var len = socklen_t(MemoryLayout<sockaddr_in>.size)
        let nameResult = withUnsafeMutablePointer(to: &bound) {
            $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
                getsockname(fd, $0, &len)
            }
        }
        #expect(nameResult == 0)
        return (fd, UInt16(bigEndian: bound.sin_port))
    }

    @Test("Default (non-explicit) port hunts past a busy port")
    func defaultPortHunts() async throws {
        let (holder, busy) = try occupyPort()
        defer { close(holder) }

        let host = makeTestHost(config: freshConfig(httpPort: busy, httpPortExplicit: false))
        try await startTestHost(host)
        let bound = await host.boundHTTPPort()
        #expect(bound != busy, "must not claim the occupied port")
        #expect(bound > busy, "hunting goes upward")
        await host.stop()
    }

    /// An explicit busy port throws the HTTP bind's SocketError.syscall("bind", EADDRINUSE),
    /// so start() stops before any control socket is made.
    @Test("Explicit port does not hunt — busy fails")
    func explicitPortFails() async throws {
        let (holder, busy) = try occupyPort()
        defer { close(holder) }

        let config = freshConfig(httpPort: busy, httpPortExplicit: true)
        let host = makeTestHost(config: config)
        await #expect(throws: SocketError.syscall("bind", EADDRINUSE), "explicit busy port must fail at the HTTP bind, never hunt") { try await startTestHost(host) }
        #expect(!FileManager.default.fileExists(atPath: config.controlSocketPath), "an HTTP bind refusal stops start() before the control socket is made")
    }

    @Test("Port file records the BOUND port and is removed on stop")
    func portFileLifecycle() async throws {
        // Route the §12 port file into a scratch dir through the config.
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("mm-portfile-\(UUID().uuidString.prefix(8))", isDirectory: true)
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)

        let host = makeTestHost(config: freshConfig(
            httpPort: 0, portFileURL: scratch.appendingPathComponent("mgr.port", isDirectory: false)))
        try await startTestHost(host)
        let bound = await host.boundHTTPPort()

        let portFile = scratch.appendingPathComponent("mgr.port", isDirectory: false)
        let recorded = UInt16(
            (try String(contentsOf: portFile, encoding: .utf8))
                .trimmingCharacters(in: .whitespacesAndNewlines)
        )
        #expect(recorded == bound, "port file records the BOUND port")

        await host.stop()
        #expect(!FileManager.default.fileExists(atPath: portFile.path),
                "mgr.port removed on clean stop")
    }

    @Test("Stop leaves a port file it did not write")
    func stopLeavesForeignPortFile() async throws {
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("mm-foreign-portfile-\(UUID().uuidString.prefix(8))", isDirectory: true)
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        let portFile = scratch.appendingPathComponent("mgr.port", isDirectory: false)

        // A directory at the port-file path makes this host's atomic write fail.
        // start() logs that failure and carries on, so this host never writes
        // the file and must not remove one at stop().
        try FileManager.default.createDirectory(at: portFile, withIntermediateDirectories: true)

        let host = makeTestHost(config: freshConfig(httpPort: 0, portFileURL: portFile))
        try await startTestHost(host)

        // Another instance takes the path: replace the directory with its own
        // regular-file port file.
        try FileManager.default.removeItem(at: portFile)
        try "sentinel\n".write(to: portFile, atomically: true, encoding: .utf8)

        await host.stop()

        #expect(FileManager.default.fileExists(atPath: portFile.path),
                "stop() must not remove a port file this host did not write")
        #expect((try? String(contentsOf: portFile, encoding: .utf8)) == "sentinel\n",
                "the other instance's port file content is untouched")
    }
}
