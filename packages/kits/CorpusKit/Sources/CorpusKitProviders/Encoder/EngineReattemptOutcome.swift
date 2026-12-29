// EngineReattemptOutcome.swift
//
// What one engine re-attempt from a fallback came to
// (`EngineLoadPolicy.reattempt`).

import CorpusKit

/// What one re-attempt from a fallback came to.
enum EngineReattemptOutcome<T> {
    /// The engine loaded: the value and its placement, the engine.
    case moved(T, ComputePlacement)
    /// The engine did not load; the model stays and its reason is this placement's.
    case stayed(ComputePlacement)
}
