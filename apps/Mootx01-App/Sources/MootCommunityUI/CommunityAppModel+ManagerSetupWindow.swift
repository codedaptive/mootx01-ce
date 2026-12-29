import MootCommunityGateway

@MainActor
extension CommunityAppModel {
    /// Ask the daemon, through the admitted caller, to open the moot-mgr setup
    /// window. Without a ready estate nothing is sent and the outcome is
    /// `.daemonUnavailable(.noConnection)`.
    public func openManagerSetupWindow() async {
        managerSetupGeneration += 1
        let generation = managerSetupGeneration
        let attempt = connectionAttempt
        isOpeningManagerSetupWindow = true
        managerSetupWindow = nil
        let outcome = await ManagerSetupWindowClient.open(from: isEstateReady ? bridge : nil)
        // Only the latest request on the current connection may publish.
        guard connectionAttempt == attempt, managerSetupGeneration == generation else { return }
        managerSetupWindow = outcome
        isOpeningManagerSetupWindow = false
        managerSetupLog(ManagerSetupWindowClient.logLine(for: outcome))
    }

    /// Clear the shown setup code; a request still in flight no longer publishes.
    public func dismissManagerSetupWindow() {
        managerSetupGeneration += 1
        managerSetupWindow = nil
        isOpeningManagerSetupWindow = false
    }
}
