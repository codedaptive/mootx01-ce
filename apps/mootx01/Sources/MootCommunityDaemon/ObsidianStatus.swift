// ObsidianStatus.swift
// Status of the Obsidian continuous-sync service (CORE-06), byte-shape-exact from Contracts/community-1.1/contract.json.

import Foundation

// STATUS INVARIANTS (from contract.json):
//   • checkpointAt and recordCount are common fields on ObsidianStatus.
//     They are BOTH present or BOTH absent — never one without the other.
//   • pendingCount and totalCount appear together; pendingCount <= totalCount.
//   • Error codes are from the contract's reasonCodes list — no ad-hoc strings.

/// Status of the Obsidian continuous-sync service.
///
/// Discriminator: "state" (contract spec ObsidianStatus).
/// Common fields: checkpointAt? and recordCount? — BOTH present or BOTH absent.
public enum ObsidianStatus: Sendable {
    // Running variants
    case starting
    case scanning
    case synchronizing(pendingCount: Int?, totalCount: Int?,
                       checkpointAt: Date?, recordCount: Int?)
    case idle(checkpointAt: Date?, recordCount: Int?)
    case waiting(until: Date?, checkpointAt: Date?, recordCount: Int?)
    // Stopped variants
    case paused(checkpointAt: Date?, recordCount: Int?)
    // Error variants (always carry reason)
    case interrupted(reason: String, retryable: Bool,
                     checkpointAt: Date?, recordCount: Int?)
    case blocked(reason: String, checkpointAt: Date?, recordCount: Int?)
    case failed(reason: String, retryable: Bool,
                checkpointAt: Date?, recordCount: Int?)
}
