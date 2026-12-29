import Foundation
import MootCommunityGateway
import ServingLib

extension DaemonObsidianSyncPort {
    static func status(_ object: [String: JSONValue]) -> ObsidianSyncStatus? {
        switch object["state"]?.stringValue {
        case "starting": return .starting
        case "scanning": return .scanning
        case "synchronizing":
            let progress: ObsidianSyncProgress?
            if let pending = int(object["pendingCount"]), let total = int(object["totalCount"]) {
                progress = ObsidianSyncProgress(pendingCount: pending, totalCount: total)
            } else { progress = nil }
            return .synchronizing(progress: progress)
        case "idle":
            let checkpoint = Self.checkpoint(object)
            return .idle(checkpoint: checkpoint)
        case "waiting": return .waiting(until: date(object["until"]))
        case "paused": return .paused
        case "interrupted":
            guard let reason = object["reason"]?.stringValue,
                  let retryable = object["retryable"]?.boolValue else { return nil }
            return .interrupted(reason: reason, retryable: retryable)
        case "blocked":
            guard let reason = object["reason"]?.stringValue else { return nil }
            return .blocked(reason: reason)
        case "failed":
            guard let reason = object["reason"]?.stringValue,
                  let retryable = object["retryable"]?.boolValue else { return nil }
            return .failed(reason: reason, retryable: retryable)
        default: return nil
        }
    }

    static func checkpoint(_ object: [String: JSONValue]) -> ObsidianCheckpoint? {
        guard let timestamp = date(object["checkpointAt"]),
              let count = int(object["recordCount"]) else { return nil }
        return ObsidianCheckpoint(timestamp: timestamp, recordCount: count)
    }
}
