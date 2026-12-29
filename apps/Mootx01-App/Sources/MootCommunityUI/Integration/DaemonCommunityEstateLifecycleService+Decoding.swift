import Foundation
import MootCommunityGateway
import ServingLib

extension DaemonCommunityEstateLifecycleService {
    static func decode(_ object: [String: JSONValue]) -> CommunityEstateLifecycleState? {
        switch object["state"]?.stringValue {
        case "checking": return .checking
        case "needsCreation": return .needsCreation
        case "chooseExisting":
            guard let values = object["estates"]?.arrayValue,
                  let estates = all(values, transform: estate) else { return nil }
            return .chooseExisting(estates)
        case "missingKey":
            guard let estateValue = object["estate"],
                  let estate = estate(estateValue),
                  let choiceValues = object["choices"]?.arrayValue,
                  let choices = all(choiceValues, transform: recoveryChoice) else { return nil }
            return .missingKey(estate: estate, choices: choices)
        case "corrupt":
            guard let estateValue = object["estate"],
                  let estate = estate(estateValue),
                  let diagnosis = object["diagnosis"]?.stringValue,
                  let choiceValues = object["choices"]?.arrayValue,
                  let choices = all(choiceValues, transform: recoveryChoice) else { return nil }
            return .corrupt(estate: estate, diagnosis: diagnosis, choices: choices)
        case "incompatible":
            guard let estateValue = object["estate"],
                  let estate = estate(estateValue),
                  let reason = object["reason"]?.stringValue else { return nil }
            return .incompatible(estate: estate, reason: reason)
        case "migrationRequired":
            guard let value = object["plan"], let plan = migrationPlan(value) else { return nil }
            return .migrationRequired(plan)
        case "migrating":
            guard let value = object["progress"], let progress = migrationProgress(value) else { return nil }
            return .migrating(progress)
        case "ready":
            guard let value = object["receipt"], let receipt = estateReceipt(value) else { return nil }
            return .ready(receipt)
        case "cancelled":
            guard let resumable = object["resumable"]?.boolValue else { return nil }
            return .cancelled(resumable: resumable)
        case "blocked":
            guard let reason = object["reason"]?.stringValue else { return nil }
            return .blocked(reason: reason)
        default: return nil
        }
    }

    static func estate(_ value: JSONValue) -> CommunityEstateSummary? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let name = object["name"]?.stringValue,
              let schemaVersion = object["schemaVersion"]?.stringValue else { return nil }
        return CommunityEstateSummary(id: id, name: name, schemaVersion: schemaVersion)
    }

    static func estateReceipt(_ value: JSONValue) -> CommunityEstateReceipt? {
        guard let object = value.objectValue,
              let estateValue = object["estate"],
              let estate = estate(estateValue),
              let receiptID = uuid(object["receiptID"]) else { return nil }
        return CommunityEstateReceipt(estate: estate, receiptID: receiptID)
    }

    static func migrationPlan(_ value: JSONValue) -> CommunityMigrationPlan? {
        guard let object = value.objectValue,
              let id = uuid(object["id"]),
              let estateValue = object["estate"],
              let estate = estate(estateValue),
              let sourceVersion = object["sourceVersion"]?.stringValue,
              let targetVersion = object["targetVersion"]?.stringValue,
              let expectedEffect = object["expectedEffect"]?.stringValue else { return nil }
        return CommunityMigrationPlan(
            id: id,
            estate: estate,
            sourceVersion: sourceVersion,
            targetVersion: targetVersion,
            expectedEffect: expectedEffect
        )
    }

    static func migrationProgress(_ value: JSONValue) -> CommunityMigrationProgress? {
        guard let object = value.objectValue,
              let operationID = uuid(object["operationID"]),
              let planValue = object["plan"],
              let plan = migrationPlan(planValue),
              let completedUnits = int(object["completedUnits"]),
              let totalUnits = int(object["totalUnits"]) else { return nil }
        return CommunityMigrationProgress(
            operationID: operationID,
            plan: plan,
            completedUnits: completedUnits,
            totalUnits: totalUnits
        )
    }

    static func recoveryChoice(_ value: JSONValue) -> CommunityRecoveryChoice? {
        guard let object = value.objectValue,
              let id = object["id"]?.stringValue,
              let title = object["title"]?.stringValue,
              let consequence = object["consequence"]?.stringValue,
              let destructive = object["isDestructive"]?.boolValue else { return nil }
        return CommunityRecoveryChoice(
            id: id,
            title: title,
            consequence: consequence,
            isDestructive: destructive
        )
    }
}
