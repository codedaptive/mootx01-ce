// QueueBackend+NewestSubmittedAt.swift
//
// Default body of QueueBackend's newestSubmittedAt requirement.

import Foundation
import SubstrateTypes

public extension QueueBackend {
    /// Throw `backendUnavailable`: the operation is unsupported by the mounted
    /// backend (QUEUEKIT_SPEC §6). The protocol can list in-flight jobs
    /// through `inFlight()` but can only count pending ones, so no exact
    /// answer exists without claiming them; and a nil would read as "the
    /// stream holds nothing".
    func newestSubmittedAt(stream: StreamID) async throws -> HLC? {
        throw QueueError.backendUnavailable(
            detail: "newestSubmittedAt unsupported by the mounted backend")
    }
}
