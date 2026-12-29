// GeniusLocusKit+setSSCFacts.swift
//
// A handle-scoped write for consumers that own estate enrichment and
// metadata. GLK validates the mount and resolves the handle before invoking
// the named LocusKit operation; the method keeps the lower operation's
// semantics, and caller-specific sensitivity checks belong to the access
// surface.

import Foundation
import LocusKit

public extension GeniusLocusKit {
    /// Write or clear one drawer's SSC facts and return the number of rows
    /// updated (zero when absent). Delegates to
    /// `Estate.setSSCFacts(_:for:now:)`; `now` is the write's instant, and
    /// callers that hold one pass it. Refuses a stale, quiesced, or draining
    /// handle before writing.
    @discardableResult
    func setSSCFacts(
        in handle: EstateHandle, _ facts: String?, for drawerId: String, now: Date
    ) async throws -> Int {
        try requireMounted(handle, verb: "setSSCFacts")
        let estate = try estate(for: handle)
        do {
            return try await estate.setSSCFacts(facts, for: drawerId, now: now)
        } catch {
            throw remap(verb: "setSSCFacts", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
