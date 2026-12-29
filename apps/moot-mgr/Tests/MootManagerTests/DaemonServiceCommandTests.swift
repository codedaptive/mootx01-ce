import Testing
@testable import MootManager

@Suite struct DaemonServiceCommandTests {
    @Test func exactArguments() {
        let target = DaemonServiceTarget(uid: 501, label: "test.service.label", homePath: "/Users/someone")
        #expect(DaemonServiceCommand.print(target) == ["print", "gui/501/test.service.label"])
        #expect(DaemonServiceCommand.kickstart(target) == ["kickstart", "gui/501/test.service.label"])
        #expect(DaemonServiceCommand.bootstrap(target) == ["bootstrap", "gui/501", "/Users/someone/Library/LaunchAgents/test.service.label.plist"])
        #expect(DaemonServiceCommand.bootout(target) == ["bootout", "gui/501/test.service.label"])
    }
}
