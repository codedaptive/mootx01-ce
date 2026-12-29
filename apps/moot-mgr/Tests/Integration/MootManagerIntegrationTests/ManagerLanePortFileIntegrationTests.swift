// Joins ManagerLanePortFile.read(at:) with real filesystem bytes, not its parse seam.
// MOOT_MGR_SPEC §14/§17.1 and INTERFACE: at most 16 bytes, optional newline;
// read one extra byte to refuse a longer file rather than accepting its prefix.
import Foundation
import Testing
@testable import MootManager

@Suite("ManagerLanePortFile joins the filesystem with the 16-byte port contract")
struct ManagerLanePortFileIntegrationTests {
    @Test func realFileAcceptsSixteenBytesAndRefusesSeventeenOrMore() throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("mgr-lane-port-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer {
            do { try FileManager.default.removeItem(at: root) }
            catch { Issue.record("Could not remove owned port-file fixture: \(error)") }
        }
        let path = root.appendingPathComponent("manager-lane.port")
        // This literal is exactly 16 bytes; adding a newline makes a valid numeric
        // spelling exceed the contract, so trimming before the size check is wrong.
        try Data("0000000000008080".utf8).write(to: path)
        #expect(ManagerLanePortFile.read(at: path) == 8080)
        try Data("0000000000008080\n".utf8).write(to: path)
        #expect(ManagerLanePortFile.read(at: path) == nil)

        // A long file with an acceptable 16-byte prefix must not be cut to 16 and
        // accepted. No elapsed-time or allocation measurement is an acceptance rule.
        var longFile = Data("0000000000008080".utf8)
        longFile.append(Data(repeating: 0x30, count: 65_536))
        try longFile.write(to: path)
        #expect(ManagerLanePortFile.read(at: path) == nil)
        try Data("8080\n".utf8).write(to: path)
        #expect(ManagerLanePortFile.read(at: path) == 8080)
    }
}
