import Foundation
import GeniusLocusKit

/// Headless Apple services sample ProcessInfo at each bounded model boundary.
/// There is no battery inference: the service does not claim external power.
public enum ProcessLocalExecutionEligibility {
    public static func snapshot() -> LocalExecutionInput {
        #if os(macOS) || os(iOS)
        let process = ProcessInfo.processInfo
        let thermal: LocalThermalState
        switch process.thermalState {
        case .nominal: thermal = .nominal
        case .fair: thermal = .fair
        case .serious: thermal = .serious
        case .critical: thermal = .critical
        @unknown default: thermal = .unknown
        }
        #if os(iOS)
        let resourceClass: WorkerResourceClass = .mobile
        #else
        let resourceClass: WorkerResourceClass = .desktop
        #endif
        return .init(resourceClass: resourceClass, thermal: thermal, power: .unknown,
            lifecycle: .service, lowPowerMode: process.isLowPowerModeEnabled)
        #else
        return .init(resourceClass: .desktop, thermal: .unknown, power: .unknown,
            lifecycle: .service, lowPowerMode: false)
        #endif
    }
}
