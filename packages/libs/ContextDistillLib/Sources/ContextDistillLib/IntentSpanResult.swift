// Intent-span selection layer (distill_plus_converter.py): the result of intentSpan.

import Foundation

// MARK: - IntentSpanResult

/// Result of ``intentSpan(_:trailer:peerDialogue:bounded:)``.
///
/// `@unchecked Sendable` because `selectedSpans` and `selectionDetails` use
/// Foundation's `[String: Any]` which is not natively Sendable.
public struct IntentSpanResult: @unchecked Sendable {
    /// The concatenated core text (exact source atoms, whitespace-preserved).
    /// Mirrors Python: core (return value index 0 of intent_span).
    public let core: String

    /// Per-span metadata, one dict per selected atom, in source order.
    /// Includes atom_id, start, end, kind, speaker, dependencies,
    /// hard_required, start_utf8_byte, end_utf8_byte.
    /// Mirrors Python: _portable_span_offsets(source, spans).
    public let selectedSpans: [[String: Any]]

    /// Selection metadata dict, including trailer_projection.
    /// Mirrors Python: details dict returned by intent_span.
    public let selectionDetails: [String: Any]

    /// The source-projected trailer string (may be empty).
    /// Mirrors Python: projected_trailer (return value index 3 of intent_span).
    /// Used by ContextDistiller to assemble ai_text and mining_body via _combine.
    public let projectedTrailer: String
}
