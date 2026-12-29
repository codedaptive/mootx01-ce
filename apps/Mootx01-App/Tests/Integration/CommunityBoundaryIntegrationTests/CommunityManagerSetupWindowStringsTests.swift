import Foundation
import Testing

@Suite("Community manager setup window strings")
struct CommunityManagerSetupWindowStringsTests {
    @Test func shippedCommunityStringsMatchContract() throws {
        let root = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        let data = try Data(contentsOf: root.appendingPathComponent("CommunityApp/en.lproj/Localizable.strings"))
        let plist = try PropertyListSerialization.propertyList(from: data, options: [], format: nil)
        let table = try #require(plist as? [String: String])
        let expected: [String: String] = [
            "manager.setup.section": "moot-mgr setup",
            "manager.setup.explanation": "Open a one-time setup window to set or reset moot-mgr's password. Type the code shown here into moot-mgr when it first connects.",
            "manager.setup.action": "Open Setup Window",
            "manager.setup.opening": "Opening a setup window…",
            "manager.setup.code.label": "Setup code",
            "manager.setup.code.instructions": "Type this code into moot-mgr. It works once and expires soon.",
            "manager.setup.refused": "The daemon declined to open a setup window.",
            "manager.setup.unavailable": "The daemon could not be reached, so no setup code was received. Make sure the daemon is running, then try again.",
            "manager.setup.dismiss": "Done",
        ]
        for (key, value) in expected {
            #expect(table[key] == value, "Incorrect or missing localization for \(key)")
        }
    }
}
