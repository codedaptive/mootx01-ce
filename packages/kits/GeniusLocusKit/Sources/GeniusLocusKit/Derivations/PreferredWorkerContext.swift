import Foundation

public struct PreferredWorkerContext: Sendable {
    let configuration: PreferredWorkerConfiguration
    let store: PreferredWorkerStore
    let feature: FeaturePreference
    let device: DeviceExecutionPreference
    let localExecutionInput: LocalExecutionInputProvider?

    /// Called before QueueKit's source CAS and before any extractor invocation.
    /// The queue retains ownership of local exclusion. Claims are renewable
    /// metadata and cannot promise exactly-once execution across partitions.
    public func admit(work: WorkKey, shapeIDs: Set<String>, firstOwedAt: Int64, now: Int64, packageID: String? = nil, recipeID: String? = nil, executionRequest: LocalExecutionRequest = .backgroundBatch) async throws -> PreferredWorkerDecision {
        let decision = try await status(work: work, shapeIDs: shapeIDs, firstOwedAt: firstOwedAt, now: now, executionRequest: executionRequest)
        guard decision.execution == .local else { return decision }
        if let packageID, let recipeID {
            let records = try await store.registrations(taskID: work.taskID)
            guard records.contains(where: { $0.id == decision.registrationID && $0.packageID == packageID && $0.providerRecipeID == recipeID }) else {
                return PreferredWorkerDecision(execution: .unavailable, selectedDeviceID: decision.selectedDeviceID,
                    registrationID: decision.registrationID, reason: "activeProviderMismatch", reconsiderAt: nil)
            }
        }
        guard try await store.claim(workKey: work, decision: decision,
            localDeviceID: configuration.localDeviceID, now: now, policy: configuration.policy) != nil else {
            return PreferredWorkerDecision(execution: .deferred, selectedDeviceID: nil,
                registrationID: nil, reason: "claimChanged", reconsiderAt: now + configuration.policy.claimDurationMillis)
        }
        return decision
    }

    public func status(work: WorkKey, shapeIDs: Set<String>, firstOwedAt: Int64, now: Int64, executionRequest: LocalExecutionRequest = .backgroundBatch) async throws -> PreferredWorkerDecision {
        let registrations = try await store.registrations(taskID: work.taskID)
        let claims = try await store.claims(workKey: work)
        let selection = PreferredWorkerSelector.select(work: work, language: configuration.language,
            shapeIDs: shapeIDs, scopeRef: configuration.authorizedScopeRef,
            localDeviceID: configuration.localDeviceID, feature: feature, device: device,
            registrations: registrations, claims: claims, catalog: configuration.catalog,
            firstOwedAt: firstOwedAt, now: now, policy: configuration.policy)
        guard selection.execution == .local else { return selection }
        let snapshot = await localExecutionInput?()
        let eligibility = LocalExecutionAdmission.evaluate(snapshot, request: executionRequest, mode: device.mode)
        guard eligibility.runnable else {
            return PreferredWorkerDecision(execution: .waitingResource, selectedDeviceID: selection.selectedDeviceID,
                registrationID: selection.registrationID, reason: eligibility.reason, reconsiderAt: nil)
        }
        return selection
    }
}
