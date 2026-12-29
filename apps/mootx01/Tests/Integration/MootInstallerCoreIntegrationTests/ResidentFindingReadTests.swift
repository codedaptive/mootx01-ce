import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Resident finding file reads")
struct ResidentFindingReadTests {
    @Test func readsAbsentGarbagePidOnlyAndDeadMarker() throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("estate.pid")
        #expect(ResidentFinding.read(pidURL: url) == .markerAbsent)
        try "garbage".write(to: url, atomically: true, encoding: .utf8)
        #expect(ResidentFinding.read(pidURL: url) == .markerUnreadable)
        try "57574\n".write(to: url, atomically: true, encoding: .utf8)
        #expect(ResidentFinding.read(pidURL: url) == .markerWithoutToken(pid: 57574))
        try "999999\n123\n4242\n".write(to: url, atomically: true, encoding: .utf8)
        #expect(ResidentFinding.read(pidURL: url) == .notLive(pid: 999999))
    }
}
