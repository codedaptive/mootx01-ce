import Foundation
import MootCommunityGateway
import ServingLib

extension DaemonTransferPort {
    static func format(_ value: JSONValue) -> TransferFormatDescriptor? {
        guard let object = value.objectValue,
              let name = object["name"]?.stringValue,
              let recognized = object["recognized"]?.boolValue else { return nil }
        return TransferFormatDescriptor(name: name, recognized: recognized)
    }

    static func plan(_ value: JSONValue) -> TransferPlan? {
        guard let object = value.objectValue,
              let formatValue = object["format"],
              let format = format(formatValue),
              let candidateCount = int(object["candidateCount"]),
              let conflictCount = int(object["conflictCount"]),
              let invalidCount = int(object["invalidCount"]),
              let exclusionCount = int(object["policyExclusionCount"]),
              let estimatedCount = int(object["estimatedTransferCount"]),
              let permitted = object["executionPermitted"]?.boolValue,
              let token = object["planToken"]?.stringValue,
              !token.isEmpty else { return nil }
        return TransferPlan(
            format: format,
            candidateCount: candidateCount,
            conflictCount: conflictCount,
            invalidCount: invalidCount,
            policyExclusionCount: exclusionCount,
            estimatedTransferCount: estimatedCount,
            executionPermitted: permitted,
            planToken: token
        )
    }

    static func scope(_ value: JSONValue) -> ScopeChoice? {
        guard let object = value.objectValue,
              let token = object["scopeToken"]?.stringValue,
              !token.isEmpty,
              let count = int(object["candidateCount"]),
              let description = object["description"]?.stringValue else { return nil }
        return ScopeChoice(token: token, candidateCount: count, description: description)
    }

    static func counts(_ value: JSONValue) -> TransferCounts? {
        guard let object = value.objectValue,
              let transferred = int(object["transferred"]),
              let skipped = int(object["skipped"]),
              let conflicted = int(object["conflicted"]),
              let excluded = int(object["excluded"]),
              let failed = int(object["failed"]) else { return nil }
        return TransferCounts(
            transferred: transferred,
            skipped: skipped,
            conflicted: conflicted,
            excluded: excluded,
            failed: failed
        )
    }

    static func jobState(_ value: JSONValue) -> TransferJobState? {
        guard let object = value.objectValue else { return nil }
        switch object["state"]?.stringValue {
        case "queued": return .queued
        case "running":
            if let processed = int(object["processed"]), let total = int(object["total"]) {
                return .running(progress: TransferProgress(processed: processed, total: total))
            }
            return .running(progress: nil)
        case "waiting":
            guard let reason = object["reason"]?.stringValue else { return nil }
            return .waiting(reason: reason)
        case "completed":
            guard let value = object["counts"], let counts = counts(value),
                  let receipt = object["receipt"]?.stringValue, !receipt.isEmpty else { return nil }
            return .completed(counts: counts, receipt: receipt)
        case "failed":
            guard let reason = object["reason"]?.stringValue else { return nil }
            let partial = object["partial"].flatMap(counts)
            return .failed(reason: reason, partial: partial)
        case "cancelled":
            guard let value = object["stage"], let stage = cancellationStage(value) else { return nil }
            return .cancelled(stage: stage)
        default: return nil
        }
    }

    static func cancellationStage(_ value: JSONValue) -> CancellationStage? {
        guard let object = value.objectValue else { return nil }
        switch object["stage"]?.stringValue {
        case "beforeCommit": return .beforeCommit
        case "duringCommit":
            guard let value = object["counts"], let counts = counts(value) else { return nil }
            return .duringCommit(partial: counts)
        case "afterCommit":
            guard let value = object["counts"], let counts = counts(value) else { return nil }
            return .afterCommit(counts: counts)
        default: return nil
        }
    }
}
