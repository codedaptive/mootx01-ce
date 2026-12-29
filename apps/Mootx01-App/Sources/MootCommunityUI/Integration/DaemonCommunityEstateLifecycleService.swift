import Foundation
import MootCommunityGateway
import ServingLib

public actor DaemonCommunityEstateLifecycleService: CommunityEstateLifecycleServicing {
    private let callerBox: CommunityFeatureCallerBox

    public init(callerBox: CommunityFeatureCallerBox) {
        self.callerBox = callerBox
    }

    public func inspect() async -> CommunityEstateLifecycleState {
        await state("moot_community_estate_inspect")
    }

    public func createEstate(named name: String) async -> CommunityEstateLifecycleState {
        await state("moot_community_estate_create", arguments: ["name": .string(name)])
    }

    public func openEstate(id: UUID) async -> CommunityEstateLifecycleState {
        await state("moot_community_estate_open", arguments: ["estateID": .string(id.uuidString)])
    }

    public func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState {
        await state("moot_community_estate_migrate", arguments: ["planID": .string(planID.uuidString)])
    }

    public func recover(choiceID: String) async -> CommunityEstateLifecycleState {
        await state("moot_community_estate_recover", arguments: ["choiceID": .string(choiceID)])
    }

    public func cancel(operationID: UUID) async -> CommunityEstateLifecycleState {
        await state("moot_community_estate_cancel", arguments: [
            "operationID": .string(operationID.uuidString),
        ])
    }

    private func state(
        _ method: String,
        arguments: [String: JSONValue] = [:]
    ) async -> CommunityEstateLifecycleState {
        guard let object = await callerBox.call(method, arguments: arguments)?.objectValue else {
            return .blocked(reason: "daemon-unavailable-or-malformed")
        }
        return Self.decode(object) ?? .blocked(reason: "malformed-daemon-response")
    }
}
