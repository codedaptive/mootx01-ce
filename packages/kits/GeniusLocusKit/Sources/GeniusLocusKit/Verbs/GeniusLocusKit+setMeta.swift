// GeniusLocusKit+setMeta.swift
//
// A handle-scoped write for consumers that own estate enrichment and
// metadata. GLK validates the mount and resolves the handle before invoking
// the named LocusKit operation; the method keeps the lower operation's
// semantics, and caller-specific sensitivity checks belong to the access
// surface.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Persist one manifest key/value pair through `Estate.setMeta(key:value:)`.
    /// Refuses a stale, quiesced, or draining handle before writing. The owning
    /// consumer supplies its metadata namespace and serialization format.
    ///
    /// - Throws: `GeniusLocusKitError.invalidManifest` for an estate setting
    ///   key (`EstateSettingKeys`): those are preferences-table rows written by
    ///   their own verbs, and no reader reads them from the manifest.
    func setMeta(in handle: EstateHandle, key: String, value: String) async throws {
        try requireMounted(handle, verb: "setMeta")
        guard !EstateSettingKeys.contains(key) else {
            throw GeniusLocusKitError.invalidManifest(
                key: key, detail: "'\(key)' is an estate setting; write it through its own verb")
        }
        let estate = try estate(for: handle)
        do {
            try await estate.setMeta(key: key, value: value)
        } catch {
            throw remap(verb: "setMeta", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
