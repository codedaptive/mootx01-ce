// ResidentMarkerLivenessTests.swift
//
// A process's start token names that one process, and a resident marker names a
// live resident only for a live mootx01 process, other than this one, whose start
// token matches. An integration test: it spawns real child processes (one under a
// copied `mootx01-lookalike` image), reads their live start tokens from the
// operating system, and writes and reads a marker file on disk.

import Foundation
import Testing
@testable import MootInstallerCore

private extension Process {
    func waitForExitByPollingIsRunning() {
        while isRunning { usleep(10_000) }
    }
}

@Suite("Resident marker liveness")
struct ResidentMarkerLivenessTests {

    @Test("the start token names one process: stable for this one, different for a child")
    func startTokenDiscriminates() throws {
        let own = ProcessInfo.processInfo.processIdentifier
        let first = try #require(ProcessIdentity.startToken(of: own))
        #expect(ProcessIdentity.startToken(of: own) == first)

        let child = Process()
        child.executableURL = URL(fileURLWithPath: "/bin/sleep")
        child.arguments = ["30"]
        try child.run()
        defer { child.terminate(); child.waitForExitByPollingIsRunning() }
        let childToken = try #require(ProcessIdentity.startToken(of: child.processIdentifier))
        #expect(childToken != first)
        #expect(ProcessIdentity.startToken(of: 2_147_000_000) == nil, "a pid nobody holds has no token")
    }

    @Test("a marker names a live resident only for a live mootx01 process other than us with a matching token")
    func liveness() throws {
        let own = ProcessInfo.processInfo.processIdentifier
        let ownToken = try #require(ProcessIdentity.startToken(of: own))
        #expect(!ResidentMarker(pid: own, startToken: ownToken, port: 4242).namesLiveResident,
                "our own pid is never a resident")
        #expect(!ResidentMarker(pid: 2_147_000_000, startToken: nil, port: nil).namesLiveResident,
                "a pid nobody holds is stale")

        // A live process that is not mootx01 fails the image gate whatever
        // the token says.
        let child = Process()
        child.executableURL = URL(fileURLWithPath: "/bin/sleep")
        child.arguments = ["30"]
        try child.run()
        defer { child.terminate(); child.waitForExitByPollingIsRunning() }
        let childToken = try #require(ProcessIdentity.startToken(of: child.processIdentifier))
        #expect(!ResidentMarker(pid: child.processIdentifier, startToken: childToken, port: 1).namesLiveResident)

        // A live process whose image passes the gate is a resident only
        // through its token: the same pid with a pid-only marker is stale
        // (a reused pid cannot be told from the writer), and a wrong token
        // is stale.
        let lookalikeDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("resident-marker-image-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: lookalikeDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: lookalikeDir) }
        let lookalike = lookalikeDir.appendingPathComponent("mootx01-lookalike")
        try FileManager.default.copyItem(at: URL(fileURLWithPath: "/bin/sleep"), to: lookalike)
        let resident = Process()
        resident.executableURL = lookalike
        resident.arguments = ["30"]
        try resident.run()
        defer { resident.terminate(); resident.waitForExitByPollingIsRunning() }
        let residentToken = try #require(ProcessIdentity.startToken(of: resident.processIdentifier))
        #expect(ResidentMarker(pid: resident.processIdentifier, startToken: residentToken, port: 1).namesLiveResident,
                "a live mootx01 image with its own token is the resident")
        #expect(!ResidentMarker(pid: resident.processIdentifier, startToken: nil, port: nil).namesLiveResident,
                "a pid-only marker never proves its writer")
        #expect(!ResidentMarker(pid: resident.processIdentifier, startToken: residentToken &+ 1, port: 1).namesLiveResident,
                "a token from another instant is stale")

        // The current marker written and read back is the one we would trust
        // for another process: same pid, same token, the port.
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("resident-marker-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("estate.pid")
        try ResidentMarker.current(port: 4321).write(to: url)
        let read = try #require(ResidentMarker.read(at: url))
        #expect(read == ResidentMarker(pid: own, startToken: ownToken, port: 4321))
    }
}
