// FirstPartyRecallExportability.swift

public enum FirstPartyRecallExportability: Sendable, Equatable {
    /// No exportability restriction. This preserves the existing no-grant behavior.
    case any
    /// Recall may include only material explicitly marked exportable.
    case exportableOnly
}
