#if os(macOS)
import Foundation
import Testing
import GeniusLocusKit
@testable import mootx01

struct ServeCreationNoticeTests {
    @Test(arguments: [
        (EstateOpenPosture.Posture.newPlaintextDeclared, EstateOpenPosture.FileState.absent, "plaintext"),
        (.off, .absent, "off"), (.off, .empty, "off"),
        (.off, .plaintext, "none"), (.off, .ciphertext, "none"),
        (.newEncrypted, .absent, "none"), (.existingEncrypted, .ciphertext, "none"),
        (.existingPlaintext, .plaintext, "none")
    ])
    func creationNotice(posture: EstateOpenPosture.Posture, state: EstateOpenPosture.FileState,
                        expected: String) throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("serve-notice-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let estate = EstateRecord(name: "work", directory: directory, kind: .transient)
        switch state {
        case .absent: break
        case .empty: try Data().write(to: estate.databaseURL)
        case .plaintext: try Data("SQLite format 3\0".utf8).write(to: estate.databaseURL)
        case .ciphertext: try Data("ciphertext fixture".utf8).write(to: estate.databaseURL)
        }
        let notice = ServeCommand.creationNotice(for: estate, posture: posture)
        switch expected {
        case "plaintext":
            #expect(notice == "mootx01 serve: creating estate UNENCRYPTED — its manifest \(estate.manifestURL.path) declares plaintext. Run `mootx01 upgrade` to encrypt.")
        case "off":
            #expect(notice == "mootx01 serve: created estate 'work' UNENCRYPTED at \(directory.path).")
        default:
            #expect(notice == nil)
        }
    }
}
#endif
