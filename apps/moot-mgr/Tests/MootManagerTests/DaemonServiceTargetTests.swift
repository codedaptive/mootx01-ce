import Testing
@testable import MootManager

@Suite struct DaemonServiceTargetTests {
    @Test func paths() {
        let target = DaemonServiceTarget(uid: 501, label: "test.service.label", homePath: "/Users/someone")
        #expect(target.domain == "gui/501")
        #expect(target.service == "gui/501/test.service.label")
        #expect(target.plistPath == "/Users/someone/Library/LaunchAgents/test.service.label.plist")
    }
}
