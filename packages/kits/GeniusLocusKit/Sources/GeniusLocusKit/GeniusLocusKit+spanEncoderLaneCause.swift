// GeniusLocusKit+spanEncoderLaneCause.swift
//
// The text a dead lane carries as its cause; the lane-off log line and the
// drain detail show it.

import CorpusKit

extension GeniusLocusKit {

    /// The lane-off cause for a lane-fatal `error` met at `step`: the step,
    /// the error's case and CorpusKit's text for it.
    static func spanEncoderLaneCause(step: String, _ error: EncoderError) -> String {
        switch error {
        case .deadlineExceeded(let text): "\(step) deadline exceeded (\(text))"
        case .modelDead(let text): "\(step) model dead (\(text))"
        default: "\(step) failed (\(String(describing: error)))"
        }
    }
}
