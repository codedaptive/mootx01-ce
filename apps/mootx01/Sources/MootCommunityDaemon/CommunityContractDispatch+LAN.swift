// CommunityContractDispatch+LAN.swift
// LAN-family routing to the LAN coordinator (CORE-08).

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - LAN routing (CORE-08)

    /// Returns `failed{daemon-blocked}` as LANStatus when no LAN coordinator is configured.
    private var lanUnavailableStatus: JSONValue {
        LANStatus.failed(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `failed{daemon-blocked}` as LANStartOutcome when no coordinator.
    private var lanUnavailableStart: JSONValue {
        LANStartOutcome.failed(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `failed{daemon-blocked}` as LANStopOutcome when no coordinator.
    private var lanUnavailableStop: JSONValue {
        LANStopOutcome.failed(reason: "daemon-blocked").toJSONValue()
    }

    /// Returns `failed{daemon-blocked}` as LANEligibilityOutcome when no coordinator.
    private var lanUnavailableEligibility: JSONValue {
        LANEligibilityOutcome.failed(reason: "daemon-blocked").toJSONValue()
    }

    func lanStatus() async -> JSONValue {
        guard let l = lan else { return lanUnavailableStatus }
        return await l.status()
    }

    func lanPolicy() async -> JSONValue {
        guard let l = lan else {
            // No coordinator — return zero counts (cannot compute without layout).
            return LANPolicy(
                eligibleCount: 0,
                ineligibleCount: 0,
                policyDescription: CommunityLANCoordinator.policyDescription
            ).toJSONValue()
        }
        return await l.policy()
    }

    func lanStart() async -> JSONValue {
        guard let l = lan else { return lanUnavailableStart }
        return await l.start()
    }

    func lanStop() async -> JSONValue {
        guard let l = lan else { return lanUnavailableStop }
        return await l.stop()
    }

    func lanRefreshEligibility() async -> JSONValue {
        guard let l = lan else { return lanUnavailableEligibility }
        return await l.refreshEligibility()
    }
}
