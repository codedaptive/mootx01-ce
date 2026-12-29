// CorpusProviderCountsStore+ModelRegistry.swift
// The model-to-integer registry for the v4 term pair.

extension CorpusProviderCountsStore {

    /// The model → integer registry for the v4 pair.
    ///
    /// In-code and deterministic (both ports carry the identical table): the
    /// provider set is code-defined, so its integer assignment is too — the
    /// ruled storage shape is two tables, and a mapping table for four rows
    /// would be a third. The integer doubles as the dictionary bitmask's bit
    /// index (`models & (1 << id)`). An unknown modelID throws rather than
    /// auto-assigning: extending the registry is a deliberate, reviewed act,
    /// and every derived row is rebuildable via the reindex latch if an
    /// assignment ever has to change.
    static let modelRegistry: [String: Int] = [
        "random-indexing-v1": 0,
        "ppmi-v1": 1,   // retired family; the bit stays reserved
        "lsa-v1": 2,
        "nmf-v1": 3,    // retired family; the bit stays reserved
        "random-indexing-int8-2048-v1": 4,
        "random-indexing-int8-512-v1": 5
    ]

    /// Registry lookup that fails loudly on an unregistered model.
    static func modelInt(for modelID: String) throws -> Int {
        guard let id = modelRegistry[modelID] else {
            throw CorpusKitError.modelUnavailable(
                "modelID '\(modelID)' is not in CorpusProviderCountsStore.modelRegistry — "
                + "add it (both ports) before persisting term payloads for it")
        }
        return id
    }
}
