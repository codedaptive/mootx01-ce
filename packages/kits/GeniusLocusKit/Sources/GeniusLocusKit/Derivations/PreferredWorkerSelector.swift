import Foundation

/// A deterministic selector over *approved* ranks. No runtime activation or
/// download occurs here. Eventual claims reduce duplicate invocation; local queue leases fence local concurrency, while
/// accepted results remain the authority for final visibility.
public enum PreferredWorkerSelector {
    public static func select(work: WorkKey, language: String, shapeIDs: Set<String>, scopeRef: String,
        localDeviceID: String, feature: FeaturePreference, device: DeviceExecutionPreference,
        registrations: [ProviderRegistration], claims: [WorkClaim], catalog: [QualifiedWorkerProfile],
        firstOwedAt: Int64, now: Int64, policy: CoordinationPolicy = .init()) -> PreferredWorkerDecision {
        func result(_ execution: WorkerExecution, _ selected: ProviderRegistration?, _ reason: String,
                    _ reconsider: Int64? = nil) -> PreferredWorkerDecision {
            PreferredWorkerDecision(execution: execution, selectedDeviceID: selected?.deviceID,
                registrationID: selected?.id, reason: reason, reconsiderAt: reconsider)
        }
        guard policy.isValid, now >= 0, now <= Int64.max - 31 * 86_400_000,
              firstOwedAt >= 0, firstOwedAt <= now + policy.futureSkewMillis else {
            return result(.unavailable, nil, "invalidCoordinationClockOrPolicy")
        }
        let qualityRanks = Dictionary(registrations.compactMap { registration -> (String, Int)? in
            guard let rank = catalog.filter({ $0.approves(registration, language: language, shapes: shapeIDs) })
                .map(\.rank).min() else { return nil }
            return (registration.id, rank)
        }, uniquingKeysWith: min)
        guard feature.taskID == work.taskID, device.taskID == work.taskID,
              device.deviceID == localDeviceID else { return result(.unavailable, nil, "policyIdentityMismatch") }
        guard feature.enabled else { return result(.disabled, nil, "featureDisabled") }
        let eligible = registrations.filter { registration in
            registration.taskID == work.taskID && registration.contractVersion > 0
            && registration.authorizedScopeRef == scopeRef
            && registration.issuedAt <= now + policy.futureSkewMillis
            && registration.expiresAt > now && registration.issuedAt >= now - policy.registrationMaxAgeMillis
            && (registration.readiness == .ready || registration.readiness == .lazyReady)
            && registration.languageSet.contains(language)
            && shapeIDs.isSubset(of: Set(registration.shapeIDs))
            && qualityRanks[registration.id] != nil
            && (feature.desiredQualityProfile == nil || feature.desiredQualityProfile == registration.qualityProfileID)
        }
        let activeClaims = claims.filter { $0.sourceID == work.sourceRevision.sourceID && $0.workKeyDigest == (try? work.digest())
            && $0.issuedAt <= now + policy.futureSkewMillis && $0.expiresAt > now
            && $0.expiresAt <= now + policy.claimDurationMillis + policy.futureSkewMillis
            && $0.selectionPolicyRevision == policy.revision }
        let owner = activeClaims.sorted { a, b in
            if a.issuedAt != b.issuedAt { return a.issuedAt < b.issuedAt }
            return a.id < b.id
        }.first
        let stickyClaim = owner ?? claims.filter { $0.sourceID == work.sourceRevision.sourceID && $0.workKeyDigest == (try? work.digest())
            && $0.issuedAt <= now + policy.futureSkewMillis }.sorted { $0.issuedAt > $1.issuedAt }.first
        let owned = stickyClaim.flatMap { claim in eligible.first { $0.id == claim.registrationID && $0.deviceID == claim.deviceID } }
        if let owner, owner.deviceID == localDeviceID, let owned, owned.resourceClass <= device.localBudget {
            return result(.local, owned, "activeLocalClaim", owner.expiresAt)
        }
        let local = eligible.filter { $0.deviceID == localDeviceID && $0.resourceClass <= device.localBudget }
        let candidate: ProviderRegistration?
        if device.mode == .local { candidate = best(local, qualityRanks, owned) }
        else if device.mode == .deferToPartner {
            candidate = best(eligible.filter { $0.deviceID != localDeviceID }, qualityRanks, owned)
        } else { candidate = best(eligible.filter { $0.deviceID != localDeviceID || $0.resourceClass <= device.localBudget }, qualityRanks, owned) }
        if let owner, owner.deviceID != localDeviceID {
            return result(.deferred, owned, "activeRemoteClaim", owner.expiresAt)
        }
        if device.mode == .local {
            guard let candidate else { return result(.unavailable, nil, "noQualifiedLocalProvider") }
            return result(.local, candidate, "localOverride")
        }
        if let candidate, candidate.deviceID == localDeviceID {
            return result(.local, candidate, owned?.id == candidate.id ? "stickyOwner" : "qualifiedLocal")
        }
        if let candidate {
            let waitEnd = firstOwedAt + device.remoteWaitMillis
            if now >= waitEnd && device.fallback == .localAfterWait,
               let fallback = best(local, qualityRanks, owned) {
                return result(.local, fallback, "remoteWaitExpiredLocalFallback")
            }
            return result(.deferred, candidate, "preferredRemote", device.fallback == .localAfterWait ? waitEnd : nil)
        }
        if device.mode == .deferToPartner && (device.fallback == .remainDeferred || now < firstOwedAt + device.remoteWaitMillis) {
            return result(.deferred, nil, "explicitDeferNoPartner")
        }
        if let fallback = best(local, qualityRanks, owned) {
            return result(.local, fallback, "mobileOnlyOrNoPartner")
        }
        return result(.unavailable, nil, "noEligibleProvider")
    }

    private static func best(_ items: [ProviderRegistration], _ ranks: [String: Int],
                             _ owner: ProviderRegistration?) -> ProviderRegistration? {
        items.sorted { a, b in
            let left = ranks[a.id]!, right = ranks[b.id]!
            if left != right { return left > right }
            if let owner { if a.id == owner.id { return true }; if b.id == owner.id { return false } }
            if a.resourceClass != b.resourceClass { return a.resourceClass > b.resourceClass }
            if a.deviceID != b.deviceID { return a.deviceID < b.deviceID }
            return a.id < b.id
        }.first
    }
}
