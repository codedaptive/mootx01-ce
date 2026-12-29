import Foundation
import Observation

@MainActor
@Observable
public final class CommunitySetupModel {
    public private(set) var state: CommunityEstateLifecycleState = .checking
    public var newEstateName = "My MOOT"
    public private(set) var pendingDestructiveChoice: CommunityRecoveryChoice?
    public private(set) var isWorking = false

    private let service: any CommunityEstateLifecycleServicing

    public init(service: any CommunityEstateLifecycleServicing) {
        self.service = service
    }

    public func refresh() async { await perform { await service.inspect() } }
    public func create() async { await perform { await service.createEstate(named: newEstateName) } }
    public func open(_ estate: CommunityEstateSummary) async {
        await perform { await service.openEstate(id: estate.id) }
    }
    public func migrate(_ plan: CommunityMigrationPlan) async {
        await perform { await service.beginMigration(planID: plan.id) }
    }

    public func chooseRecovery(_ choice: CommunityRecoveryChoice) async {
        if choice.isDestructive {
            pendingDestructiveChoice = choice
        } else {
            await recover(choice)
        }
    }

    public func confirmDestructiveRecovery() async {
        guard let choice = pendingDestructiveChoice else { return }
        pendingDestructiveChoice = nil
        await recover(choice)
    }

    public func dismissDestructiveRecovery() {
        pendingDestructiveChoice = nil
    }

    public func cancelMigration(_ progress: CommunityMigrationProgress) async {
        await perform { await service.cancel(operationID: progress.operationID) }
    }

    private func recover(_ choice: CommunityRecoveryChoice) async {
        await perform { await service.recover(choiceID: choice.id) }
    }

    private func perform(
        _ operation: () async -> CommunityEstateLifecycleState
    ) async {
        guard !isWorking else { return }
        isWorking = true
        let result = await operation()
        state = result
        isWorking = false
    }
}
