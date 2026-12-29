// EstateSummaryData.swift
// Plain carrier of EstateSummary fields across actor boundaries, without JSONValue (CORE-03).

/// Summary data for one estate — the fields of `EstateSummary` in the contract.
/// Carrying plain strings avoids JSONValue import in coordinator internals.
public struct EstateSummaryData: Sendable {
    public let id: String          // lowercase hyphenated UUID
    public let name: String        // user-visible name
    public let schemaVersion: String  // "1.0", "1.1", …

    public init(id: String, name: String, schemaVersion: String) {
        self.id = id; self.name = name; self.schemaVersion = schemaVersion
    }
}
