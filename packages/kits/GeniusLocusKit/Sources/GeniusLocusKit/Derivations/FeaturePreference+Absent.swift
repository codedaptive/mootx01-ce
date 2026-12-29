// What a task's `feature_preference.<taskId>` row reads as when the estate
// holds none.

public extension FeaturePreference {

    /// The preference for a task whose row is absent: disabled for fact
    /// extraction (`FactDerivationAdapter.taskID`), enabled for every other task.
    static func absent(taskID: String) -> FeaturePreference {
        FeaturePreference(taskID: taskID, enabled: taskID != FactDerivationAdapter.taskID)
    }
}
