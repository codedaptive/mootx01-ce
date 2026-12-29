// EstateMetadata.swift
// The estate-metadata.json sidecar the lifecycle coordinator persists (name, schemaVersion, receiptID; CORE-03).

/// Persisted alongside the estate file to carry user-visible metadata the
/// LocusKit manifest does not surface directly on the contract wire.
///
/// Written at `estate_create` time; read by every subsequent inspect.
/// Fields are chosen so the file is always a subset of what the contract
/// requires for `EstateSummary` — nothing extra (no paths, no keys).
public struct EstateMetadata: Codable, Sendable {
    /// The user-provided estate name, as supplied to `estate_create`.
    public var name: String

    /// The contract-level schema version string (e.g. "1.1") recorded when
    /// the estate was created. Not the raw integer from LocusKit — the
    /// contract wire uses string version labels.
    public var schemaVersion: String

    /// A stable UUID string for this estate's `EstateReceipt.receiptID`.
    /// Minted once at create time; never changes across opens.
    public var receiptID: String

    public init(name: String, schemaVersion: String, receiptID: String) {
        self.name = name
        self.schemaVersion = schemaVersion
        self.receiptID = receiptID
    }
}
