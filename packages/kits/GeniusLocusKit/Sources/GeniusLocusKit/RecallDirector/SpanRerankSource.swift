// SpanRerankSource.swift
//
// Part of the span column of the unionBest recall; SpanRerankStage.swift's
// header describes the stage and its seams.

import Foundation

/// The per-estate registration the director reads: the encoder, the span rows,
/// and the head size (`encoder_head`, sheet §7).
struct SpanRerankSource: Sendable {
    let encoder: any SpanRerankEncoding
    let store: any SpanVectorReading
    let head: Int
}
