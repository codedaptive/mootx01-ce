import FactExtractionKit
import Foundation
import LocusKit
import os
import PersistenceKit
import SubstrateTypes

extension FactDerivationAdapter {
    /// Runs `attempt` against the source, so the committed artifact is staged
    /// from the source row the publication transaction guarded. When the
    /// closure saw only the state field move, the drawer is re-read and the
    /// facts re-staged from it; when it saw an access or provenance change,
    /// the refusal surfaces as `FactPublicationRefusal`. Any other failure is
    /// rethrown unchanged.
    ///
    /// The re-read is checked against `source`, the snapshot inference ran
    /// on, never adopted as a new baseline: it may differ only in the state
    /// field. Edited content or content kind returns nil (the stale-source
    /// skip a predicate miss gives); a changed access half or provenance is
    /// the source-change refusal.
    ///
    /// Every attempt's staged result is then discarded
    /// (`DerivationStore.discardUnaccepted`) unless an acceptance or a filed
    /// fact names it, so a declined, refused, failed, stale or out-selected
    /// publication leaves no staged result behind; a published one is kept.
    /// A discard that fails is reported to `onDiscardFailure`, which the fact
    /// duty records so its next run retries it.
    static func publishingAgainstGuardedRow(store: DrawerStore, derivations: DerivationStore, source: Drawer,
        onDiscardFailure: (@Sendable (String) async -> Void)? = nil,
        _ attempt: (Drawer, GuardVerdictBox) async throws -> Int?) async throws -> Int? {
        var current = source
        // The cleanup must not mask the attempt's own outcome (a refusal
        // stays a per-source refusal, a skip stays a skip), so a failed
        // discard is reported, never thrown. Result identities include the
        // run's time, so only the reported id can ever discard this row.
        func discardStaged(_ verdict: GuardVerdictBox) async {
            guard let staged = verdict.stagedResultID else { return }
            do { _ = try await derivations.discardUnaccepted(resultID: staged) }
            catch { await onDiscardFailure?(staged) }
        }
        for _ in 0..<stateMoveAttempts {
            let verdict = GuardVerdictBox()
            do {
                let published = try await attempt(current, verdict)
                await discardStaged(verdict)
                return published
            } catch {
                await discardStaged(verdict)
                switch verdict.value {
                case .passed: throw error
                case .sourceChanged: throw FactPublicationRefusal.sourceChangedDuringExtraction
                case .stateMoved:
                    guard let fresh = try await store.getDrawer(id: source.id),
                          fresh.content == source.content, fresh.contentKind == source.contentKind else { return nil }
                    guard accessUnchanged(fresh, since: source) else {
                        throw FactPublicationRefusal.sourceChangedDuringExtraction
                    }
                    current = fresh
                }
            }
        }
        throw FactPublicationRefusal.sourceChangedDuringExtraction
    }
}
