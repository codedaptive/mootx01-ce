// TelemetryCapture.swift
//
// Task-scoped capture of IntellectusLib telemetry for SynapseKit tests.
//
// Intellectus holds one process-wide sink and one enabled flag. If each test
// installed its own capturing sink, a sample emitted by a concurrent test
// would land in whichever sink was installed last, and exact-count assertions
// would race. This capture avoids that: one routing sink is installed for the
// process, and it forwards each sample only to the capture bound to the task
// that emitted it. A sample from a task with no binding is dropped.
//
// Why a task-local is enough. Intellectus.report calls sink.receive on the
// emitting task, before it returns, so a @TaskLocal read inside receive sees
// the emitter's binding. Task.detached does not inherit task-locals, so an
// emission from a detached task is dropped. Task {} does inherit them, so an
// emission from a Task {} started inside a body is captured by that body.
//
// What this does not isolate. The enabled flag is still process-wide. Bodies
// that toggle it hold GlobalTestLock (see GlobalTestLock.swift).
//
// The capturing sink is in CapturingSink.swift, the routing sink in
// TaskRoutingSink.swift.

import Foundation
import IntellectusLib

/// Runs `body` with a fresh capture bound to the current task. Samples the
/// body's own task emits (directly or through a `Task {}`) reach the capture;
/// samples from unbound tasks, such as `Task.detached`, do not.
func withTelemetryCapture<R>(_ body: (CapturingSink) async throws -> R) async rethrows -> R {
    _ = TaskRoutingSink.installed
    let capture = CapturingSink()
    return try await TaskRoutingSink.$current.withValue(capture) {
        try await body(capture)
    }
}
