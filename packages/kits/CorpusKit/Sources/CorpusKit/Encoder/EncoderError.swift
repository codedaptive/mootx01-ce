// EncoderError.swift
//
// Failure classes of building or running a span encoder or a pair scorer.

import Foundation

/// Failure classes of building or running a span encoder.
public enum EncoderError: Error, Sendable, Equatable {
    /// No usable model at the resolved location: the directory, the vocab
    /// file or the compiled model is missing, or this build carries no
    /// inference runtime for the spec.
    case modelUnavailable(String)
    /// `sha256(vocab.txt)` in the model directory differs from
    /// `EncoderModelSpec.tokenizerHash`: the weights and the vocabulary the
    /// registry row describes would not agree, so nothing loads.
    case tokenizerMismatch(expected: String, actual: String)
    /// The assets are present and hash correctly but the runtime refused
    /// them (malformed weights, unsupported pooling, dimension disagreement).
    case loadFailed(String)
    /// The loaded model failed while encoding (runtime error, wrong output
    /// dimension, or a batch that came back with the wrong count).
    case inferenceFailed(String)
    case engineRefused(String)
    case deadlineExceeded(String)
    case modelDead(String)
}
