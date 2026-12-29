// Core and trailer concatenation; mirrors _combine in distill_plus_converter.py.

import Foundation

// MARK: - combine

/// Concatenates core text and a trailer with a single space separator.
///
/// Mirrors Python's ``_combine``. Returns `core + " " + trailer` when both are
/// non-empty, otherwise whichever is non-empty (or an empty string when both are empty).
public func combine(_ core: String, trailer: String) -> String {
    if !core.isEmpty && !trailer.isEmpty {
        return "\(core) \(trailer)"
    }
    return core.isEmpty ? trailer : core
}
