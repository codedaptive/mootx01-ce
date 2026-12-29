import FactExtractionKit
import Foundation
import Testing

/// Model-free package-member checks for the acceptance fixtures.
@Suite("KGFact acceptance harness")
struct KGFactAcceptanceTests {
    /// The install cases corrupt only a regular file inside the unpacked copy:
    /// a link member (here to a file outside the copy), an absolute path and a
    /// climbing path are refused. Model-free, so it runs in every lane.
    @Test("An install case's member path cannot lead out of the unpacked package")
    func packageMemberStaysInsideTheCopy() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("kgf-member-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let unpacked = root.appendingPathComponent("unpacked"), outside = root.appendingPathComponent("outside.bin")
        try FileManager.default.createDirectory(at: unpacked.appendingPathComponent("member"), withIntermediateDirectories: true)
        try Data("x".utf8).write(to: outside)
        try Data("x".utf8).write(to: unpacked.appendingPathComponent("member/model.bin"))
        try FileManager.default.createSymbolicLink(at: unpacked.appendingPathComponent("member/link.bin"), withDestinationURL: outside)
        #expect(try packageMember("member/model.bin", in: unpacked, case: 15).lastPathComponent == "model.bin")
        for member in ["member/link.bin", "/etc/hosts", "../outside.bin", "member"] {
            #expect(throws: FactExtractionError.self) { try packageMember(member, in: unpacked, case: 15) }
        }
    }
}
