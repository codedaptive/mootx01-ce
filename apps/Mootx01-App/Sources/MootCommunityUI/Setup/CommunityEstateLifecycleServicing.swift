import Foundation

public protocol CommunityEstateLifecycleServicing: Actor, Sendable {
    func inspect() async -> CommunityEstateLifecycleState
    func createEstate(named name: String) async -> CommunityEstateLifecycleState
    func openEstate(id: UUID) async -> CommunityEstateLifecycleState
    func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState
    func recover(choiceID: String) async -> CommunityEstateLifecycleState
    func cancel(operationID: UUID) async -> CommunityEstateLifecycleState
}
