// CloudKitStateActor test hook: replaces the drain debouncer's sleep.

@testable import ConvergenceKitCloudKit

extension CloudKitStateActor {
    func setTestDrainSleep(_ sleep: @escaping SchedulerSleepFn) {
        _drainSleep = sleep
    }
}
