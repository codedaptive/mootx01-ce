import Foundation
import GeniusLocusKit

extension AriaMCPMain {
    /// Seed default wing charters into a writable registered estate.
    /// Called by `run()` after the estate is open and semantic recall is wired.
    /// `CharterSeedingTests` exercises it without the full `run()` stack. The
    /// transient, frozen and failure tests pass a handle whose estate was never
    /// opened in the kit, so an attempted seed emits one `estateNotOpen` warning:
    /// removing the `registered` term makes `transientOpeningSeedsNoCharterDrawers`
    /// red, removing `!frozen` makes `frozenRegisteredOpeningSeedsNoCharterDrawers`
    /// red. `registeredOpeningSeedsSevenCharterDrawers` opens an in-memory estate and
    /// counts seven `AI_Charter_Hint` drawers; dropping `seedDefaultWings` makes it red.
    ///
    /// `warn` receives the one warning line a failed seeding emits; `run()`
    /// passes `Logging.stderr.log`. It is a parameter so that
    /// `seedingFailureWarningRedactsThePassword` can read the emitted line and
    /// prove it is redacted: logging the raw error in the delegated catch, or
    /// dropping `redactedSecret`, turns that test red.
    static func seedChartersIfRegistered(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        registered: Bool,
        frozen: Bool,
        redactedSecret: String?,
        now: Date,
        warn: (String) -> Void
    ) async {
        await seedChartersIfRegistered(
            registered: registered, frozen: frozen, redactedSecret: redactedSecret,
            warn: warn, seed: { try await kit.seedDefaultWings(for: handle, now: now) })
    }

    /// Apply the registered, non-frozen gate and warn on a seeding failure.
    /// `seed` supplies the seeding work: the kit's `seedDefaultWings` on `run()`'s
    /// path. It is a parameter so `successfulSeedingEmitsNoWarning` can drive a
    /// successful seed without opening an estate.
    static func seedChartersIfRegistered(
        registered: Bool,
        frozen: Bool,
        redactedSecret: String?,
        warn: (String) -> Void,
        seed: () async throws -> Void
    ) async {
        guard registered && !frozen else { return }
        do {
            try await seed()
        } catch {
            // Seeding failure does not abort serving; warn and continue.
            warn(AriaMCPMain.charterSeedingWarning(for: error, redactedSecret: redactedSecret))
        }
    }
}
