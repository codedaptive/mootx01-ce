import Foundation

public enum LocalExecutionAdmission {
    /// No telemetry provider preserves legacy hosts; production Apple hosts
    /// install a live source. Unknown observed mobile inputs never mean charged.
    public static func evaluate(_ input: LocalExecutionInput?, request: LocalExecutionRequest = .backgroundBatch,
                                mode: DeviceExecutionMode = .auto) -> LocalExecutionReport {
        func waiting(_ reason: String) -> LocalExecutionReport {
            .init(eligibility: .waitingResource, reason: reason, maximumSources: 0)
        }
        if request == .foregroundSingleSource && mode != .local {
            return waiting("explicitLocalPreferenceRequired")
        }
        guard let input else {
            if request == .foregroundSingleSource { return waiting("lifecycleUnknown") }
            return .init(eligibility: .runnable, reason: "legacyHostAdmission", maximumSources: request == .foregroundSingleSource ? 1 : 32)
        }
        guard input.thermal != .serious && input.thermal != .critical else { return waiting("thermalPressure") }
        guard input.thermal != .unknown else { return waiting("thermalUnknown") }
        guard !input.lowPowerMode else { return waiting("lowPowerMode") }
        if request == .foregroundSingleSource && input.lifecycle != .foreground { return waiting("foregroundRequired") }
        if input.resourceClass == .mobile {
            // The app owns no authorized model background task. Charging alone
            // cannot manufacture iOS background execution time.
            guard input.lifecycle == .foreground else { return waiting("mobileAppInactive") }
            guard input.power != .unknown else { return waiting("powerUnknown") }
            if request == .backgroundBatch && input.power != .external { return waiting("externalPowerRequired") }
        }
        return .init(eligibility: .runnable,
            reason: request == .foregroundSingleSource ? "explicitForegroundLocal" : "localResourcesAvailable",
            maximumSources: request == .foregroundSingleSource ? 1 : 32)
    }
}
