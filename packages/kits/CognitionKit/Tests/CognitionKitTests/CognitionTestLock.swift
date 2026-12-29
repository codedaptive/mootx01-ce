// CognitionTestLock.swift
//
// Intellectus has one process-wide sink and enabled flag. Telemetry tests
// hold withCognitionLock exclusively while changing them or inspecting a
// capture. Tests that only emit hold withSharedCognitionLock instead: they
// may run together, but never alongside an exclusive telemetry capture.
// This includes Bias's Bradley-Terry metrics and ShapedRecall/WalkRecall's
// session-hybrid metrics, not just CognitionKit's recipe-run metrics.
//
// Both modes suspend cooperatively without blocking a thread. Shared
// callers wait only for an active exclusive holder, not a queued one, so
// one long emitter cannot make every later emitter queue behind telemetry.
// Release admits all eligible shared waiters or one exclusive waiter when
// the lock is free. The finite test run drains shared holders before the
// remaining exclusive tests enter; this is not a FIFO mutex.
//
// The mutex, its instance and the shared mode are in
// Tests/CognitionKitTestSupport: CognitionTestMutex.swift,
// cognitionTestMutexInstance.swift and withSharedCognitionLock.swift.

import Foundation
import CognitionKitTestSupport

/// Exclusive: change global Intellectus state or inspect a capturing sink.
/// Releases on both return and throw.
func withCognitionLock<R>(
    _ body: () async throws -> R
) async throws -> R {
    await cognitionTestMutex.acquire()
    do {
        let result = try await body()
        await cognitionTestMutex.release()
        return result
    } catch {
        await cognitionTestMutex.release()
        throw error
    }
}
