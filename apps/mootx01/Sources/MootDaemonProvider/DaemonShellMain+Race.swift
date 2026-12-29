import Foundation
#if canImport(Security)
import Security
#endif

extension DaemonShellMain {

    // MARK: - Race mode (proof only, never production)

    /// The proof race: real eligibility, real resolver, fake authorities.
    static func runRace(
        _ options: RaceOptions,
        extraCapabilities: [String] = []
    ) async -> (code: Int32, output: String) {
        #if canImport(Security)
        let readback: any EntitlementReadback = SecCodeEntitlementReadback()
        #else
        // Non-Darwin builds of this module have no signature to read back;
        // the race mode honestly reports itself unsupported.
        return (ExitCode.failure.rawValue, #"{"mode":"race","outcome":"unsupported-platform"}"#)
        #endif

        // Honest eligibility first: proof mode never overrides the judgment.
        let identity: SignedProcessIdentity
        do {
            identity = try readback.processIdentity()
        } catch {
            return (ExitCode.failure.rawValue, raceReport(outcome: "readback-failed", identity: nil, recorder: nil))
        }
        let eligibility: ProviderEligibility
        do {
            eligibility = try ProviderEligibilityJudge.judge(identity)
        } catch let DaemonProviderError.ineligible(reason) {
            return (
                ExitCode.ineligible.rawValue,
                raceReport(outcome: "ineligible-\(reason.rawValue)", identity: identity, recorder: nil)
            )
        } catch {
            return (ExitCode.failure.rawValue, raceReport(outcome: "judgment-failed", identity: identity, recorder: nil))
        }

        // Eligible: race inside the proof context with journaling fakes.
        let recorder = ProofCallRecorder()
        let provider = DaemonProvider(
            configuration: DaemonProviderConfiguration(
                instanceIdentifier: UUID(),
                binaryVersion: "0.0.0-proof",
                // Base capabilities + any EE extras injected by the composition
                // root (the SHARED module never hard-codes EE
                // tokens; the EE composition root passes them via extraCapabilities).
                capabilities: [
                    DescriptorPublisher.authenticatedFirstPartyCapability,
                    "resident-estate", "tool-surface",
                ] + extraCapabilities,
                proofContext: options.context
            ),
            readback: readback,
            resolver: AppGroupRootResolver(),
            keychain: ProofFileKeychain(
                recorder: recorder, context: options.context,
                // The SAME signed group spelling the provider will resolve
                // with, so both racing shells' fake "keychain" is one file.
                appGroupIdentifier: eligibility.appGroupIdentifier
            ),
            estate: ProofEstate(recorder: recorder),
            bind: ProofBind(recorder: recorder),
            sessions: ProofSessions(recorder: recorder),
            // The shell is the COMPOSITION ROOT: this is the one place the
            // real wall clock and real randomness are allowed to be read,
            // because this is where they are injected FROM. Engines below
            // only ever see the closures.
            clock: { UInt64(Date().timeIntervalSince1970) },
            randomBytes: { count in
                var bytes = [UInt8](repeating: 0, count: count)
                for index in bytes.indices { bytes[index] = UInt8.random(in: 0...255) }
                return bytes
            }
        )
        do {
            _ = try await provider.activate()
            if options.holdMilliseconds > 0 {
                try? await Task.sleep(nanoseconds: options.holdMilliseconds * 1_000_000)
            }
            _ = try? await provider.shutdown()
            return (ExitCode.success.rawValue, raceReport(outcome: "lock-owner", identity: identity, recorder: recorder))
        } catch DaemonProviderError.lockUnavailable {
            return (ExitCode.lockLost.rawValue, raceReport(outcome: "lock-lost", identity: identity, recorder: recorder))
        } catch {
            return (ExitCode.failure.rawValue, raceReport(outcome: "activation-failed", identity: identity, recorder: recorder))
        }
    }

    /// One-line JSON race report. Counts, classifications, and the module
    /// digest — never a path, key, or account value.
    private static func raceReport(
        outcome: String, identity: SignedProcessIdentity?, recorder: ProofCallRecorder?
    ) -> String {
        var object: [String: Any] = [
            "mode": "race",
            "moduleDigest": ProviderSelfReport.moduleDigest(),
            "outcome": outcome,
        ]
        if let identity {
            object["signingClass"] = identity.signingClass.rawValue
            object["team"] = identity.teamIdentifier ?? ""
        }
        object["callbacks"] = [
            "bind": recorder?.count(prefix: "bind") ?? 0,
            "estate": recorder?.count(prefix: "estate") ?? 0,
            "keychain": recorder?.count(prefix: "keychain") ?? 0,
            "sessions": recorder?.count(prefix: "sessions") ?? 0,
        ]
        guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes]) else {
            return #"{"mode":"race","outcome":"report-encoding-failed"}"#
        }
        return String(decoding: data, as: UTF8.self)
    }
}
