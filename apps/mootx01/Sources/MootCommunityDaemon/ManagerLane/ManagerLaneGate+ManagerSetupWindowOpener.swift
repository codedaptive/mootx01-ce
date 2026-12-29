// ManagerLaneGate+ManagerSetupWindowOpener.swift
//
// The gate as the 4242 first-party lane's setup-window seam.

import AriaMCP

extension ManagerLaneGate: ManagerSetupWindowOpener {
    /// Opens a setup window (`openSetupWindow`) and wraps its code. The code goes
    /// only into the returned value; nothing here logs or stores it.
    public func openManagerSetupWindow() async throws -> ManagerSetupCode {
        ManagerSetupCode(try openSetupWindow())
    }
}
