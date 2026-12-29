// GeniusLocusKit+setSubjectRepresentation.swift
//
// A handle-scoped write for consumers that own estate enrichment and
// metadata. GLK validates the mount and resolves the handle before invoking
// the named LocusKit operation; the method keeps the lower operation's
// semantics, and caller-specific sensitivity checks belong to the access
// surface.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Store a drawer's subject, producer version, and generation timestamp.
    /// Returns the number of updated rows (zero when absent), preserving
    /// `Estate.setSubjectRepresentation(drawerId:subject:pipelineVersion:at:)`
    /// semantics. Refuses stale, quiesced, or draining handles before writing.
    @discardableResult
    func setSubjectRepresentation(
        in handle: EstateHandle,
        drawerId: String,
        subject: String,
        pipelineVersion: String,
        at generatedAt: Date
    ) async throws -> Int {
        try requireMounted(handle, verb: "setSubjectRepresentation")
        let estate = try estate(for: handle)
        do {
            return try await estate.setSubjectRepresentation(
                drawerId: drawerId, subject: subject,
                pipelineVersion: pipelineVersion, at: generatedAt)
        } catch {
            throw remap(verb: "setSubjectRepresentation", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
