import Testing
@testable import MootManager

@Suite struct DaemonServiceFailureTests {
    @Test(arguments: [
        (DaemonServiceFailure.busy, "service_busy", 409),
        (.notInstalled, "service_not_installed", 409),
        (.launchctlFailed, "launchctl_failed", 502),
        (.launchctlTimeout, "launchctl_timeout", 502),
        (.launchctlUnreadable, "launchctl_unreadable", 502)
    ])
    func codeAndStatus(_ failure: DaemonServiceFailure, _ code: String, _ status: Int) {
        #expect(failure.code == code)
        #expect(failure.httpStatus == status)
    }
}
