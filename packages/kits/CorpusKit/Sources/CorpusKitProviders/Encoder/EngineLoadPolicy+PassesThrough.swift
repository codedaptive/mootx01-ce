// EngineLoadPolicy+PassesThrough.swift
//
// The rule the entrypoint model's Core AI seam calls (a prediction and an
// entrypoint lookup) share for which errors reach their caller unchanged.

import CorpusKit

extension EngineLoadPolicy {
    /// Whether a Core AI seam call passes `error` to its caller unchanged: a
    /// bound's overrun or a dead model (`isDeadOrOverrun`), or a
    /// `CancellationError` while the calling task is cancelled (the caller's
    /// own cancellation). A `CancellationError` in a task that is not
    /// cancelled came from Core AI, not the caller; it and every other error
    /// the caller maps to `EncoderError.inferenceFailed`.
    static func passesThrough(_ error: any Error) -> Bool {
        isDeadOrOverrun(error) || (error is CancellationError && Task.isCancelled)
    }
}
