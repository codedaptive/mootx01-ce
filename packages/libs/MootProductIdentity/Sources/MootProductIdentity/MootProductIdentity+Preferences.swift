// MootProductIdentity+Preferences.swift — the UserDefaults keys.

extension MootProductIdentity {

    // MARK: Preferences

    /// UserDefaults keys, all under the product root.
    public enum Preferences {
        public static let residency = product("residency")
        public static let gatewayHasCompletedOnboarding = product("gateway.hasCompletedOnboarding")
        public static let gatewayIsAdvancedMode = product("gateway.isAdvancedMode")
        public static let gatewayShowQuickCapture = product("gateway.showQuickCapture")
        public static let portableOnPowerOnly = product("portable.onPowerOnly")
        public static let portableServiceName = product("portable.serviceName")
    }
}
