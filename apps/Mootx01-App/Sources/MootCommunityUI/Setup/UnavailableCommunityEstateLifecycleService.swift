import Foundation

public actor UnavailableCommunityEstateLifecycleService: CommunityEstateLifecycleServicing {
    public init() {}
    public func inspect() async -> CommunityEstateLifecycleState { .blocked(reason: "daemon-unavailable") }
    public func createEstate(named name: String) async -> CommunityEstateLifecycleState { await inspect() }
    public func openEstate(id: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    public func beginMigration(planID: UUID) async -> CommunityEstateLifecycleState { await inspect() }
    public func recover(choiceID: String) async -> CommunityEstateLifecycleState { await inspect() }
    public func cancel(operationID: UUID) async -> CommunityEstateLifecycleState { .cancelled(resumable: true) }
}
