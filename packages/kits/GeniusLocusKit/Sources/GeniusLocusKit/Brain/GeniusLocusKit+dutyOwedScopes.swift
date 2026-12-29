
import Foundation
import LocusKit
import SubstrateTypes

// The census writers below write nothing for a handle not in the registry, so
// no census is created for a closed estate. A caller that awaited before writing
// checks the open itself (`isStillOpen`): a close and reopen passes this check.
extension GeniusLocusKit {
    /// Keep `scopes` as the work list behind a fresh count of `kind` and
    /// clear its refusals: the estate may have changed what a refused scope
    /// holds. Called by the count itself.
    func retainOwedScopes(_ kind: DutyKind, _ scopes: [String], in handle: EstateHandle) {
        guard registry[handle] != nil else { return }
        var census = dutyCensusByHandle[handle] ?? DutyCensus()
        census.owedScopes[kind] = scopes
        census.refusedScopes[kind] = nil
        dutyCensusByHandle[handle] = census
    }

    /// The owed scopes of `kind` a batch may build, in work order: the list
    /// behind the current count (counted fresh first when anything that can
    /// change it was written), less the scopes refused since that count.
    func dutyOwedScopes(_ kind: DutyKind, in handle: EstateHandle, now: Date) async throws -> [String] {
        _ = try await dutyDebt(kind, in: handle, now: now)
        guard let census = dutyCensusByHandle[handle] else { return [] }
        let refused = census.refusedScopes[kind] ?? []
        return (census.owedScopes[kind] ?? []).filter { !refused.contains($0) }
    }

    /// `scope` no longer owes `kind` (its batch built it, or it was found
    /// settled): it leaves the work list and the count drops with it, so the
    /// drain's "remaining" needs no recount of every other scope.
    func dutyScopePaid(_ kind: DutyKind, scope: String, in handle: EstateHandle) {
        guard registry[handle] != nil else { return }
        var census = dutyCensusByHandle[handle] ?? DutyCensus()
        guard var scopes = census.owedScopes[kind] else { return }
        scopes.removeAll { $0 == scope }
        census.owedScopes[kind] = scopes
        census.counts[kind] = scopes.count
        if kind == .wingLexicon { census.wingLexiconHolds[scope] = nil }
        dutyCensusByHandle[handle] = census
    }

    func holdWingLexiconRefusal(_ wingID: String, _ hold: WingLexiconHold, in handle: EstateHandle) {
        guard registry[handle] != nil else { return }
        dutyCensusByHandle[handle, default: DutyCensus()].wingLexiconHolds[wingID] = hold
    }

    /// `scope`'s build of `kind` was refused: it stays owed and counted, and
    /// the batch does not attempt it again until the duty is counted fresh.
    func dutyScopeRefused(_ kind: DutyKind, scope: String, in handle: EstateHandle) {
        guard registry[handle] != nil else { return }
        dutyCensusByHandle[handle, default: DutyCensus()].refusedScopes[kind, default: []].insert(scope)
    }
}
