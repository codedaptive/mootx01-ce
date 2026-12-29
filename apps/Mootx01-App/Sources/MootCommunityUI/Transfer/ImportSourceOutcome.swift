import Foundation

/// CONTRACT-06: Outcome of import source selection.
///
/// Requirement 1: import begins with source selection before any plan or
/// execute call. Cancelled and denied are preserved verbatim; neither
/// triggers a plan call automatically — the caller drives the sequence.
public enum ImportSourceOutcome: Sendable, Equatable {
    /// The user selected a source and the daemon recognised its format.
    case selected(sourceURL: URL, format: TransferFormatDescriptor)
    /// The user dismissed the source picker without selecting.
    case cancelled
    /// Selection was denied (path invalid, authorization refused, etc.).
    case denied(reason: String)
}
