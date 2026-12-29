import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    @Test("placeMootAIBinary: absent source, first place, replace on second call")
    func placeMootAIBinaryPlacesAndReplaces() throws {
        let fm = FileManager.default
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let expectedPath = home.path + "/.mootx01/bin/mootai"

        let missing = NSTemporaryDirectory() + "absent-mootai-\(UUID().uuidString)"
        #expect(try Installer.placeMootAIBinary(sourcePath: missing, homeDirectory: home) == nil)
        #expect(!fm.fileExists(atPath: home.path + "/.mootx01"))

        let v1 = try makeFakeBinary(contents: "mootai-v1")
        defer { try? fm.removeItem(at: v1) }
        let placed = try Installer.placeMootAIBinary(sourcePath: v1.path, homeDirectory: home)
        #expect(placed.map { URL(fileURLWithPath: $0).standardizedFileURL.path }
                == URL(fileURLWithPath: expectedPath).standardizedFileURL.path)
        #expect(try String(contentsOfFile: expectedPath, encoding: .utf8) == "mootai-v1")
        let perms = try fm.attributesOfItem(atPath: expectedPath)[.posixPermissions] as? NSNumber
        #expect(perms?.intValue == 0o755)

        let v2 = try makeFakeBinary(contents: "mootai-v2")
        defer { try? fm.removeItem(at: v2) }
        try Installer.placeMootAIBinary(sourcePath: v2.path, homeDirectory: home)
        #expect(try String(contentsOfFile: expectedPath, encoding: .utf8) == "mootai-v2")
    }
}
