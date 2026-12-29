// EngineLoadPolicy+DeadOrOverrun.swift
//
// The typed check the load policy's classifiers (`isTransient`, `isRefusal`)
// and the entrypoint model make before any text match.

import CorpusKit

extension EngineLoadPolicy {
    /// Whether `error` is a bound's overrun or a dead model
    /// (`EncoderError.deadlineExceeded`, `.modelDead`): never transient and
    /// never a refusal, whatever its text says.
    static func isDeadOrOverrun(_ error: any Error) -> Bool {
        switch error as? EncoderError {
        case .deadlineExceeded?, .modelDead?: true
        default: false
        }
    }
}
