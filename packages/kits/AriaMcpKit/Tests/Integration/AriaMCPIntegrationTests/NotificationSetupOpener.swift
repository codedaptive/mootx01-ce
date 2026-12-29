// NotificationSetupOpener.swift: the setup-window opener the notification suites' route harness injects; it counts its calls.

@testable import AriaMCP

actor NotificationSetupOpener: ManagerSetupWindowOpener {
    private(set) var calls = 0
    func openManagerSetupWindow() async throws -> ManagerSetupCode {
        calls += 1
        return ManagerSetupCode("setup-code-123")
    }
}
