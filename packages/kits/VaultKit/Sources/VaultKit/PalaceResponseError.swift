import Foundation

/// Errors raised while parsing MemPalace tool responses.
public enum PalaceResponseError: Error, Sendable, Equatable {
    /// No text block carried parseable JSON with the expected key.
    case missingField(String)
    /// A text block was present but its bytes were not valid JSON.
    case malformedJSON(String)
}
