import Foundation

extension Estate {

    // MARK: - Estate metadata (consumer key-value surface)

    /// Read a per-estate metadata value by key, or `nil` on miss.
    ///
    /// This is the public, lowest-level key-value surface over the estate
    /// manifest table (spec §5.9). The substrate OWNS this durable storage;
    /// upper layers (e.g. NeuronKit's dreaming/maintenance daemons) persist
    /// their own state here THROUGH the estate's public interface rather than
    /// reaching around the substrate to a host-owned store (Interface Rules:
    /// features are owned at the lowest level; data flows through
    /// public interfaces).
    ///
    /// Consumers MUST namespace their keys (e.g. `"neuronkit.dreaming.policy"`)
    /// to avoid collision with the typed v1 manifest keys in `ManifestKey`.
    /// The value round-trips verbatim and survives restarts (the manifest
    /// table is durable).
    public func meta(key: String) async throws -> String? {
        try await store.getMeta(key: key)
    }

    public func metadata(prefix: String) async throws -> [String: String] {
        try await store.metadata(prefix: prefix)
    }

    /// Write a per-estate metadata value (upsert on `key`).
    ///
    /// See `meta(key:)` for the ownership rationale and the key-namespacing
    /// requirement. The write is durable and visible to a subsequent
    /// `meta(key:)` read (including across a restart).
    public func setMeta(key: String, value: String) async throws {
        try await store.setMeta(key: key, value: value)
    }
}
