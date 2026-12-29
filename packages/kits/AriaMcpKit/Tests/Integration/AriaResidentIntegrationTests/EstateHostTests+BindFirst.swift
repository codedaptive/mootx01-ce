import Darwin
import Foundation
import Testing
import AriaMCP
import AriaResidentTestSupport
import GeniusLocusKit
@testable import AriaResident

private actor BindStartGate {
    var entered = false
    var returned = false
    var released = false

    func wait() async {
        entered = true
        let deadline = ContinuousClock.now + .seconds(12)
        while !released && ContinuousClock.now < deadline {
            try? await Task.sleep(for: .milliseconds(10))
        }
        returned = true
    }

    func release() { released = true }
}

private func loopbackAddress(_ port: UInt16) -> sockaddr_in {
    var address = sockaddr_in()
    address.sin_family = sa_family_t(AF_INET)
    address.sin_port = port.bigEndian
    address.sin_addr.s_addr = UInt32(0x7f00_0001).bigEndian
    return address
}

private func availableLoopbackPort() throws -> UInt16 {
    let fd = socket(AF_INET, SOCK_STREAM, 0)
    try #require(fd >= 0)
    defer { close(fd) }
    var address = loopbackAddress(0)
    let bound = withUnsafePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            bind(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size))
        }
    }
    try #require(bound == 0)
    var length = socklen_t(MemoryLayout<sockaddr_in>.size)
    let named = withUnsafeMutablePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            getsockname(fd, $0, &length)
        }
    }
    try #require(named == 0)
    return UInt16(bigEndian: address.sin_port)
}

private func connectsToLoopback(_ port: UInt16) -> Bool {
    let fd = socket(AF_INET, SOCK_STREAM, 0)
    guard fd >= 0 else { return false }
    defer { close(fd) }
    var address = loopbackAddress(port)
    return withUnsafePointer(to: &address) {
        $0.withMemoryRebound(to: sockaddr.self, capacity: 1) {
            connect(fd, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) == 0
        }
    }
}

extension EstateHostTests {
    @Test("Built-in HTTP binds while host start is in flight", .timeLimit(.minutes(1)))
    func httpBindsBeforeHostStartFinishes() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let port = try availableLoopbackPort()
        let gate = BindStartGate()
        var config = AriaResident.ResidentConfig(
            port: port, maxBodyBytes: 1 << 20, brainTickMs: 60_000,
            monitoringPollMs: 60_000, statsStorePath: nil)
        config.poolDirectory = nil
        config.poolTableArtifactURL = nil
        config.factExtractorFactory = {
            await gate.wait()
            return nil
        }
        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "estate-host-tests", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle, buildSerial: "test",
                                    serverIdentity: "estate-host-tests", environment: [:]))
        let launchConfig = config
        let daemon = Task {
            try await AriaResident.runResidentDaemon(
                dispatcher: dispatcher, kit: kit, handle: handle, config: launchConfig,
                now: Date(timeIntervalSince1970: 1_700_000_000),
                connectionSecret: nil)
        }

        let deadline = ContinuousClock.now + .seconds(9)
        while !(await gate.entered) && ContinuousClock.now < deadline {
            try? await Task.sleep(for: .milliseconds(10))
        }
        var connected = false
        while !connected && ContinuousClock.now < deadline {
            connected = connectsToLoopback(port)
            if !connected { try? await Task.sleep(for: .milliseconds(10)) }
        }
        let entered = await gate.entered
        let returned = await gate.returned
        await gate.release()
        daemon.cancel()
        try await daemon.value
        #expect(entered)
        #expect(connected && !returned)
    }
}
