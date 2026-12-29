// CommunityContractDispatch+Transfer.swift
// Transfer-family routing to the transfer coordinator (CORE-07).

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    // MARK: - Transfer routing (CORE-07)

    /// Returns `failed{daemon-blocked}` as TransferExecutionOutcome when no transfer coordinator.
    ///
    /// Used as the fallback for all nine transfer endpoints when the coordinator
    /// has not been injected. The tool list is already gated (transfer tools
    /// absent when coordinator is nil), but a direct dispatch call may still
    /// arrive (e.g. from a test or a misconfigured client).
    private var transferUnavailable: JSONValue {
        TransferExecutionOutcome.failed(reason: "daemon-blocked").toJSONValue()
    }

    func transferImportSource(bookmark: Data, displayName: String) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.importSource(bookmark: bookmark, displayName: displayName)
    }

    func transferImportPlan(bookmark: Data) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.importPlan(bookmark: bookmark, now: Date())
    }

    func transferImportExecute(planToken: String) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.importExecute(planToken: planToken, now: Date())
    }

    func transferExportDestination(bookmark: Data, fileName: String) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.exportDestination(bookmark: bookmark, fileName: fileName)
    }

    func transferExportScopes() async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.exportScopes(now: Date())
    }

    func transferExportPlan(bookmark: Data, fileName: String, scopeToken: String) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.exportPlan(bookmark: bookmark, fileName: fileName, scopeToken: scopeToken, now: Date())
    }

    func transferExportExecute(planToken: String) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.exportExecute(planToken: planToken, now: Date())
    }

    func transferJobStatus(jobID: String) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.jobStatus(jobID: jobID)
    }

    func transferJobCancel(jobID: String) async -> JSONValue {
        guard let t = transfer else { return transferUnavailable }
        return await t.jobCancel(jobID: jobID)
    }
}
