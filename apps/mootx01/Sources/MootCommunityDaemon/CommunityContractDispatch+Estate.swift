// CommunityContractDispatch+Estate.swift
// Estate-lifecycle routing to the lifecycle coordinator.

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Estate lifecycle routing

    /// Returns `blocked{daemon-blocked}` when no lifecycle coordinator is configured.
    private var lifecycleUnavailable: JSONValue {
        LifecycleMCPResponse.wrap(LifecycleStateBuilder.blocked(reason: "daemon-blocked"))
    }

    func estateInspect() async -> JSONValue {
        guard let lc = lifecycle else { return lifecycleUnavailable }
        return await lc.inspect()
    }

    func estateCreate(name: String) async -> JSONValue {
        guard let lc = lifecycle else { return lifecycleUnavailable }
        return await lc.create(name: name)
    }

    func estateOpen(estateID: UUID) async -> JSONValue {
        guard let lc = lifecycle else { return lifecycleUnavailable }
        return await lc.open(estateID: estateID)
    }

    func estateMigrate(planID: UUID) async -> JSONValue {
        guard let lc = lifecycle else { return lifecycleUnavailable }
        return await lc.migrate(planID: planID)
    }

    func estateRecover(choiceID: String) async -> JSONValue {
        guard let lc = lifecycle else { return lifecycleUnavailable }
        return await lc.recover(choiceID: choiceID)
    }

    func estateCancel(operationID: UUID) async -> JSONValue {
        guard let lc = lifecycle else { return lifecycleUnavailable }
        return await lc.cancel(operationID: operationID)
    }
}
