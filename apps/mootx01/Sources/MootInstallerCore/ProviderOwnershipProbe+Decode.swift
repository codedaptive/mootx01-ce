// ProviderOwnershipProbe+Decode.swift
// MootInstallerCore: the probe's fail-closed JSON decode.
// Trust-boundary overview: ProviderOwnershipProbe.swift.

import Foundation
import MootDaemonProvider
import ServingLib

extension ProviderOwnershipProbe {

    /// Decode the raw subprocess result into an `OwnershipProbeOutcome`.
    ///
    /// **Exit-code semantics (fail-closed):**
    /// - `-1` : bundle binary absent → `.absent`.
    ///          The bundle executable does not exist at the expected path; there
    ///          can be no authenticated bundled owner.
    /// - `64` : shell mode unrecognised → `.absent`.
    ///          An older bundle that predates the `owner-status` mode returns exit
    ///          64 (the default case in `DaemonShellMain.runCollecting`).  This is
    ///          "mode absent", explicitly distinguished from "authentication failed"
    ///          (`.unauthenticated`): a bundle that cannot run the mode has no
    ///          authenticated owner to protect.
    /// - `0`  : success; decode the JSON outcome.
    /// - any other code: fail-closed → `.unauthenticated`.
    ///
    /// **JSON `outcome` field:**
    /// - `"absent"`:          no authenticated owner on disk → `.absent`.
    /// - `"healthy"`:         MAC-verified, schema-3, compatible owner → `.healthy`.
    /// - `"unauthenticated"`: MAC fails, schema-2 legacy, or Keychain error → `.unauthenticated`.
    ///                        Note: the subprocess emits a `verdict` field alongside
    ///                        `"unauthenticated"` for schema-2 legacy descriptors, but
    ///                        `OwnershipProbeOutcome.unauthenticated` carries no associated
    ///                        value — the field is intentionally dropped.  Both legacy-schema-2
    ///                        and MAC-failed correctly yield `normalInstallProceeds = true`;
    ///                        callers do not need the sub-reason.
    /// - `"incompatible"`:    authenticated owner, version mismatch → `.incompatible(verdict:)`.
    /// - unknown string:      fail-closed → `.unauthenticated`.
    internal func decode(_ result: (code: Int32, output: String?)) -> OwnershipProbeOutcome {
        switch result.code {
        case -1:
            // Bundle binary absent: no bundled owner can exist.
            return .absent
        case 64:
            // Shell mode unrecognised: the installed bundle is too old to run
            // owner-status.  Treat as absent — not authentication failure.
            // An old bundle with no owner-status support has no authenticated
            // owner state to protect; normal install proceeds.
            return .absent
        case 0:
            break
        default:
            // Any other non-zero exit: fail-closed — something went wrong.
            return .unauthenticated
        }

        // Parse the JSON outcome.
        guard let jsonString = result.output,
              let data = jsonString.data(using: .utf8),
              let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let outcomeRaw = object["outcome"] as? String else {
            // JSON parse failure: fail-closed.
            return .unauthenticated
        }

        switch outcomeRaw {
        case "absent":
            return .absent

        case "healthy":
            // `kind` is required for a healthy report; malformed → fail-closed.
            guard let kindRaw = object["kind"] as? String,
                  let kind = ProviderKind(rawValue: kindRaw) else {
                return .unauthenticated
            }
            // `preferredKind` is optional — nil when no preference has been written.
            let preferredKind = (object["preferredKind"] as? String)
                .flatMap { ProviderKind(rawValue: $0) }
            return .healthy(kind: kind, preferredKind: preferredKind)

        case "unauthenticated":
            // The `verdict` field is emitted by the subprocess for legacy-schema-2
            // descriptors but is NOT surfaced here: OwnershipProbeOutcome.unauthenticated
            // carries no associated value.  Both legacy-schema-2 and MAC-failed yield
            // normalInstallProceeds = true; callers do not need the sub-reason.
            return .unauthenticated

        case "incompatible":
            // `verdict` is required for an incompatible report.
            // Malformed verdict → fail-closed as unauthenticated (the running
            // provider's status is unclear; do not proceed with install).
            guard let verdictRaw = object["verdict"] as? String,
                  let verdict = VersionCompatibilityVerdict(rawValue: verdictRaw) else {
                return .unauthenticated
            }
            return .incompatible(verdict: verdict)

        default:
            // Unknown outcome string: fail-closed.
            return .unauthenticated
        }
    }
}
