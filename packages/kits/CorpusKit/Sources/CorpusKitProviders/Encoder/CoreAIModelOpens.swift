// CoreAIModelOpens.swift
//
// CoreAISpanLeakLiveTests compares model open attempts with the process's
// mapped Core AI payloads to detect a payload retained per attempt.

import Synchronization

/// Counts Core AI model open attempts across all entrypoint actors in the process.
enum CoreAIModelOpens {
    // Relaxed ordering suffices because the count publishes no model state.
    private static let opened = Atomic<Int>(0)

    /// The open attempts made so far in this process, failed ones included.
    static var attempts: Int { opened.load(ordering: .relaxed) }

    /// Counts one attempt; `CoreAIEntrypointActor.open` calls it before `AIModel(contentsOf:options:)`.
    static func noteAttempt() { opened.add(1, ordering: .relaxed) }
}
