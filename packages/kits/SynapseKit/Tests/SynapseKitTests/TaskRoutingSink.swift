// TaskRoutingSink.swift: the process sink of TelemetryCapture.swift.

import Foundation
import IntellectusLib

/// The process-wide sink. Forwards each sample to the capture bound to the
/// emitting task, and drops a sample when that task has no binding.
final class TaskRoutingSink: StatsSink {

    /// The capture bound to the current task by `withTelemetryCapture`.
    @TaskLocal static var current: CapturingSink?

    /// Installs `TaskRoutingSink` as the process sink. A static initializer
    /// runs once per process and its first access is thread-safe, so every
    /// `withTelemetryCapture` call can touch this without coordinating.
    static let installed: Void = Intellectus.install(sink: TaskRoutingSink())

    func receive(_ sample: StatSample) {
        TaskRoutingSink.current?.receive(sample)
    }
}
