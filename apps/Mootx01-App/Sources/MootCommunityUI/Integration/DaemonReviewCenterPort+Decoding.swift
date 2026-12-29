import Foundation
import MootCommunityGateway
import ServingLib

extension DaemonReviewCenterPort {
    static func modeStatus(_ object: [String: JSONValue]) -> ReviewModeStatus? {
        switch object["status"]?.stringValue {
        case "available": return .available
        case "due": return .due
        case "inProgress":
            guard let id = uuid(object["sessionID"]) else { return nil }
            return .inProgress(sessionID: id)
        case "completed":
            guard let value = object["receipt"], let receipt = receipt(value) else { return nil }
            return .completed(receipt: receipt)
        case "blocked":
            guard let reason = object["reason"]?.stringValue else { return nil }
            return .blocked(reason: reason)
        default: return nil
        }
    }

    static func session(_ value: JSONValue, skippedCount: Int) -> ReviewSession? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let kindRaw = object["kind"]?.stringValue,
              let kind = ReviewSessionKind(rawValue: kindRaw),
              let generatedAt = date(object["generatedAt"]),
              let sourceEstateState = object["sourceEstateState"]?.stringValue,
              let sectionValues = object["sections"]?.arrayValue,
              let actionValues = object["actions"]?.arrayValue,
              let duplicateValues = object["duplicateGroups"]?.arrayValue,
              let sections = all(sectionValues, transform: section),
              let actions = all(actionValues, transform: action),
              let groups = all(duplicateValues, transform: duplicateGroup),
              let completion = completionStatus(object["completionStatus"]) else { return nil }
        return ReviewSession(
            id: id,
            kind: kind,
            generatedAt: generatedAt,
            sourceEstateState: sourceEstateState,
            orderedSections: sections,
            proposedActions: actions,
            duplicateGroups: groups,
            completionStatus: completion,
            skippedCount: skippedCount
        )
    }

    static func section(_ value: JSONValue) -> ReviewSessionSection? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let title = object["title"]?.stringValue,
              let values = object["items"]?.arrayValue,
              let items = all(values, transform: item) else { return nil }
        return ReviewSessionSection(id: id, title: title, items: items)
    }

    static func item(_ value: JSONValue) -> ReviewSessionItem? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let subject = object["subject"]?.stringValue,
              let detail = object["detail"]?.stringValue else { return nil }
        return ReviewSessionItem(id: id, subject: subject, detail: detail)
    }

    static func action(_ value: JSONValue) -> ReviewAction? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let expectedEffect = object["expectedEffect"]?.stringValue,
              let reversible = object["isReversible"]?.boolValue,
              let reversalAvailable = object["reversalAvailable"]?.boolValue else { return nil }
        return ReviewAction(
            id: id,
            expectedEffect: expectedEffect,
            isReversible: reversible,
            reversalAvailable: reversalAvailable
        )
    }

    static func duplicateGroup(_ value: JSONValue) -> DuplicateGroup? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let reason = object["reason"]?.stringValue,
              let recordValues = object["recordIDs"]?.arrayValue,
              let choiceValues = object["choices"]?.arrayValue,
              let recordIDs = all(recordValues, transform: uuid),
              let choices = all(choiceValues, transform: choice) else { return nil }
        return DuplicateGroup(
            id: id,
            reason: reason,
            involvedRecordIDs: recordIDs,
            resolutionChoices: choices
        )
    }

    static func choice(_ value: JSONValue) -> DuplicateResolutionChoice? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let description = object["description"]?.stringValue else { return nil }
        return DuplicateResolutionChoice(id: id, description: description)
    }

    static func completionStatus(_ value: JSONValue?) -> ReviewSessionCompletionStatus? {
        guard let object = value?.objectValue else { return nil }
        switch object["state"]?.stringValue {
        case "notStarted": return .notStarted
        case "inProgress": return .inProgress
        case "completed":
            guard let receiptValue = object["receipt"], let receipt = receipt(receiptValue) else { return nil }
            return .completed(receipt: receipt)
        default: return nil
        }
    }

    static func receipt(_ value: JSONValue) -> ReviewCompletionReceipt? {
        guard let object = value.objectValue,
              let sessionID = uuid(object["sessionID"]),
              let completedAt = date(object["completedAt"]),
              let summary = object["summary"]?.stringValue else { return nil }
        return ReviewCompletionReceipt(sessionID: sessionID, completedAt: completedAt, summary: summary)
    }

    static func actionOutcome(_ object: [String: JSONValue]) -> ReviewActionOutcome {
        switch object["outcome"]?.stringValue {
        case "applied": return .applied
        case "alreadyApplied": return .alreadyApplied
        case "partiallyApplied": return partialOutcome(object) ?? .failed("malformed-daemon-response")
        case "staleSession": return .staleSession
        case "conflict": return .conflict(object["reason"]?.stringValue ?? "daemon-conflict")
        case "refused": return .refused(object["reason"]?.stringValue ?? "daemon-refused")
        default: return .failed(object["reason"]?.stringValue ?? "malformed-daemon-response")
        }
    }
}
