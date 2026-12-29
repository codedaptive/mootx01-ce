// One function of 184 lines, kept whole under the small-files conversion's no-logic-change rule.

import Foundation
import AriaMCP
import ServingLib
#if canImport(Security)
import Security
#endif

extension DaemonShellMain {

    // MARK: - Owner-status mode (read-only, authenticated)

    /// Authenticated live-owner detection.
    ///
    /// Runs entirely inside the signed bundle subprocess, which holds the
    /// App Group and data-protection Keychain entitlements the CLI process
    /// does NOT have.  All MAC verification therefore happens here; the CLI
    /// only decodes the JSON result via `ProviderOwnershipProbe`.
    ///
    /// Outcome JSON keys (always sorted):
    /// - `mode`:          "owner-status"
    /// - `outcome`:       "healthy" | "absent" | "unauthenticated" | "incompatible"
    /// - `kind`:          ProviderKind.rawValue (present when outcome == "healthy" or "incompatible")
    /// - `preferredKind`: ProviderKind.rawValue (present when outcome == "healthy" and preference found)
    /// - `verdict`:       VersionCompatibilityVerdict.rawValue (present when outcome == "incompatible";
    ///                    also emitted alongside outcome == "unauthenticated" for legacy schema-2
    ///                    descriptors, but `ProviderOwnershipProbe.decode` intentionally drops the
    ///                    field in that case — `OwnershipProbeOutcome.unauthenticated` has no
    ///                    associated value, because both legacy-schema-2 and MAC-failed yield
    ///                    `normalInstallProceeds = true` and callers do not need the sub-reason)
    ///
    /// Fail-closed: every error path emits "absent" or "unauthenticated", never a false positive.
    static func runOwnerStatus() -> (code: Int32, output: String) {
        #if canImport(Security)
        // Step 1: Read the signed identity — the bundle has the required
        // App Group and Keychain entitlements; an ineligible shell exits here.
        let readback = SecCodeEntitlementReadback()
        let identity: SignedProcessIdentity
        do {
            identity = try readback.processIdentity()
        } catch {
            return ownerStatusReport(outcome: "unauthenticated")
        }
        let eligibility: ProviderEligibility
        do {
            eligibility = try ProviderEligibilityJudge.judge(identity)
        } catch {
            // Ineligible shell cannot read the Keychain group.
            return ownerStatusReport(outcome: "unauthenticated")
        }

        // Step 2: Resolve the App Group layout.
        let layout: ProviderRootLayout
        do {
            layout = try ProviderRootLayout.resolve(
                resolver: AppGroupRootResolver(),
                groupIdentifier: eligibility.appGroupIdentifier
            )
        } catch {
            // Unresolvable App Group — no authenticated owner can exist.
            return ownerStatusReport(outcome: "absent")
        }

        // Step 3: Read descriptor file.  Genuine absence → "absent".
        // We use Data(contentsOf:) rather than SecureFiles to avoid creating
        // the provider directory as a side effect — this is a READ-ONLY mode.
        guard let descriptorData = try? Data(contentsOf: layout.descriptorFile),
              !descriptorData.isEmpty else {
            return ownerStatusReport(outcome: "absent")
        }

        // Step 4: Legacy schema-2 detection.
        // A schema-2 descriptor pre-dates the authenticated coexistence contract;
        // treat it as "unauthenticated" so the caller knows SOMETHING is there
        // but cannot be authenticated, rather than silently claiming absence.
        // NEVER kills or replaces a process running behind this descriptor.
        if ProviderVersionVector.isLegacyDescriptor(descriptorData) {
            return ownerStatusReport(outcome: "unauthenticated", verdict: "legacyNotEligibleForAutomatedTakeover")
        }

        // Step 5: Decode as schema-3.  Failure → "unauthenticated" (fail-closed:
        // something is on disk that doesn't match the schema-3 field set).
        guard let (descriptor, vector) = DescriptorPublisher.decode(descriptorData) else {
            return ownerStatusReport(outcome: "unauthenticated")
        }

        // Step 6: Explicit schemaVersion == 3 check.
        // DescriptorPublisher.decode accepts the
        // exact 23-key schema-3 field set and constructs a FirstPartyDescriptor
        // with the decoded schemaVersion; we guard it explicitly here rather
        // than trusting the decode path alone.
        guard descriptor.schemaVersion == FirstPartyAuthProtocol.descriptorSchemaVersion else {
            return ownerStatusReport(outcome: "unauthenticated")
        }

        // Step 7: Read K_install from the data-protection Keychain.
        // The SIGNED BUNDLE has the Keychain access-group entitlement; the CLI
        // process does not — this is the architectural reason this mode must run
        // inside the bundle subprocess rather than in-process in MootInstallerCore.
        //
        // `readRoot` returns nil for genuine errSecItemNotFound (K_install never
        // minted = provider has never activated = no authenticated owner).
        // It throws DaemonProviderError.keychainFatal for every other Keychain
        // fault (entitlement missing, interaction required, corruption, etc.)
        // — all non-absence faults are treated as "unauthenticated" (fail-closed).
        let rootAuthority = InstallationRootAuthority(
            keychain: DataProtectionKeychainAuthority(),
            eligibility: eligibility,
            randomBytes: ProductionRandomness.secRandomBytes
        )
        let installationRoot: [UInt8]
        do {
            guard let root = try rootAuthority.readRoot() else {
                // Genuine absence: K_install was never minted — the provider has
                // never completed a successful activation on this installation.
                return ownerStatusReport(outcome: "absent")
            }
            installationRoot = root
        } catch {
            // Keychain fatal (entitlement, interaction, corruption): cannot
            // authenticate.  Treat as "unauthenticated" — something is on disk
            // but we cannot verify it.
            return ownerStatusReport(outcome: "unauthenticated")
        }

        guard ProviderVersionVector.verifySchema3MAC(
            descriptor: descriptor,
            vector: vector,
            installationRoot: installationRoot,
            profile: .mootx01
        ) else {
            return ownerStatusReport(outcome: "unauthenticated")
        }

        // Step 9: Version compatibility.
        // Evaluate whether this binary (the candidate) can coexist with the
        // authenticated running owner.  Use ProviderVersionVector.current —
        // the compile-time constants for this build — as the candidate vector.
        // The owner's vector is what was MAC-verified in step 8.
        //
        // The evaluator requires FirstPartyDescriptor for both sides; the owner
        // descriptor is already decoded.  For the candidate descriptor, we pass
        // the owner's descriptor as a stand-in: the evaluator's
        // VersionCompatibilityVerdict is computed purely from the vectors, so the
        // descriptor values in both arguments are not accessed in the verdict path.
        //
        // HAZARD: this stand-in invariant is implementation-derived from the
        // current VersionVectorEvaluator source and is NOT enforced by the type
        // system.  If a later change extends VersionVectorEvaluator.evaluate to
        // access candidateDescriptor.schemaVersion, candidateDescriptor.endpoint, or
        // any other descriptor field, this call site MUST be updated to supply the
        // actual candidate descriptor — passing the owner's descriptor for both sides
        // would silently produce wrong verdicts (e.g., comparing the owner's endpoint
        // against itself rather than the candidate's endpoint).  That change must
        // grep for uses of this candidateDescriptor stand-in pattern and fix them.
        //
        // For currentEstateSchema: the estate cannot be opened in this read-only
        // mode.  Use the owner's declared estateSchemaMinimum as a conservative
        // floor — correct for the single-schema estate.
        let candidateVector = ProviderVersionVector.current
        let verdict = VersionVectorEvaluator.evaluate(
            ownerDescriptor: descriptor,
            ownerVector: vector,
            candidateDescriptor: descriptor,
            candidateVector: candidateVector,
            currentEstateSchema: vector.estateSchemaMinimum
        )

        // Step 10: Read the preference (MAC-verified by ProviderPreferenceStore.load).
        // Fail-closed: a missing, malformed, or MAC-invalid preference is not an
        // error — it means no durable preference has been written yet.
        let prefStore = ProviderPreferenceStore(
            fileURL: layout.preferenceFile,
            installationRoot: installationRoot
        )
        let preferredKind: ProviderKind?
        switch prefStore.load() {
        case .verified(let kind, _):
            preferredKind = kind
        case .none, .invalid:
            preferredKind = nil
        }

        // owner-status is only invoked via DaemonBundle.runReadOnlyMode from the
        // bundle executable — the kind is always .bundled when this mode runs.
        let kind = ProviderKind.bundled

        switch verdict {
        case .compatible:
            return ownerStatusReport(outcome: "healthy", kind: kind, preferredKind: preferredKind)
        default:
            // Surface the verdict verbatim.  The probe decodes
            // this field and exposes it to the CLI for user-facing messaging.
            return ownerStatusReport(
                outcome: "incompatible",
                kind: kind,
                preferredKind: preferredKind,
                verdict: verdict.rawValue
            )
        }
        #else
        // Non-Darwin: no Security framework, no entitlements, no Keychain.
        // The bundled provider is a macOS-only artifact; on any other platform
        // there is no bundle, no descriptor, and no Keychain to consult.
        // Reporting "absent" is the CORRECT answer — not a security relaxation:
        // the bundled provider cannot exist on this platform, so absent IS the
        // ground truth.  Normal install proceeds.
        return ownerStatusReport(outcome: "absent")
        #endif
    }
}
