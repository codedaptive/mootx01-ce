import Foundation

extension CommunityDaemonReason {
    /// The closed slug-to-sentence mapping. Every sentence states what the
    /// condition MEANS for the user, grounded in the daemon implementation —
    /// nothing here speculates beyond what the contract enforces.
    static func mappedExplanation(forCode code: String) -> String? {
        switch code {
        // Capture refusals (contract reasonCodes; semantics per
        // CommunityCaptureCoordinator's validation order).
        case "capture-content-invalid":
            String(localized: "The capture's content or privacy settings are not valid, so nothing was saved.")
        case "destination-stale":
            String(localized: "The chosen destination is no longer available in your estate. Choose another destination.")
        // Also the Transfer export's refusal of a file name per
        // CommunityTransferCoordinator's file-name validation.
        case "destination-forbidden":
            String(localized: "The chosen destination or file name is not one the resident daemon accepts.")
        case "privacy-escalation":
            String(localized: "The requested sharing eligibility would expose this capture more widely than its sensitivity allows.")
        case "request-conflict":
            String(localized: "A different capture already used this request's identity, so this one was refused to prevent a duplicate.")
        // LAN serving (semantics per CommunityLANCoordinator).
        case "lan-authority-missing":
            String(localized: "LAN sharing requires an authorization the resident daemon does not currently hold.")
        case "lan-network-unavailable":
            String(localized: "No usable network connection is available for LAN sharing.")
        case "lan-policy-forbidden":
            String(localized: "The estate's sharing policy does not allow this LAN operation.")
        case "lan-credential-expired":
            String(localized: "The LAN sharing credential has expired and must be renewed before serving continues.")
        // Obsidian synchronization (semantics per CommunityObsidianCoordinator:
        // vault selection/enable refuse without persisted authorization, access
        // revocation marks renewal-needed and interrupts sync, and retry is
        // refused when the current state is not retryable).
        case "vault-authorization-missing":
            String(localized: "No Obsidian vault is currently authorized. Select a vault to grant access.")
        case "vault-access-revoked":
            String(localized: "Access to the Obsidian vault has been revoked. Authorize the vault again to continue.")
        case "sync-not-retryable":
            String(localized: "The current synchronization state does not allow a retry.")
        // Transfer, semantics per CommunityTransferCoordinator: source and
        // destination selections are denied when scoped file access is no
        // longer held, execution is denied when the plan token no longer
        // matches the current plan, `policy-refused` comes from the estate's
        // sharing policy or, on export, from a scope token the daemon does
        // not know, and `destination-exists` marks an export whose
        // folder and name already hold an entry; the daemon refuses it and
        // never replaces that entry; `input-malformed` marks an export file
        // name the daemon rejects as malformed (empty, containing a path
        // separator, or "." / ".."), and the daemon then does nothing;
        // `job-interrupted` marks a job that was running when the daemon
        // stopped: on restart the daemon keeps it waiting with no progress
        // and never runs it again, cancelling leaves it waiting, and
        // executing the same plan again answers with that same job, so only
        // a new plan starts it again.
        case "permission-revoked":
            String(localized: "Permission to use the selected file or folder is no longer held. Choose it again to renew access.")
        case "plan-stale":
            String(localized: "The transfer plan no longer matches the current data. Create a new plan before executing.")
        case "policy-refused":
            String(localized: "The estate's sharing policy does not allow this transfer operation.")
        case "destination-exists":
            String(localized: "A file with that name is already in the chosen folder. Nothing was replaced. Choose another name.")
        case "input-malformed":
            String(localized: "The request was not in a form the resident daemon accepts, so nothing was done.")
        case "job-interrupted":
            String(localized: "The transfer stopped when the resident daemon stopped, before it finished, and part of it may already be done. The daemon will not run it again. Make a new plan to start the transfer again.")
        // App-side adapter conditions for the Obsidian and Transfer surfaces
        // (DaemonObsidianSyncPort, DaemonTransferPort: bookmark creation failed, the
        // system file picker is unavailable on this platform, or a job-status
        // response did not match the job it was requested for).
        case "vault-authorization-unavailable":
            String(localized: "This app could not keep authorized access to the selected vault. Select it again.")
        case "vault-selection-unavailable":
            String(localized: "Selecting a vault is not available on this device.")
        case "source-authorization-unavailable":
            String(localized: "This app could not keep authorized access to the selected import source. Choose it again.")
        case "source-selection-unavailable":
            String(localized: "Choosing an import source is not available on this device.")
        case "destination-authorization-unavailable":
            String(localized: "This app could not keep authorized access to the selected export destination. Choose it again.")
        case "destination-selection-unavailable":
            String(localized: "Choosing an export destination is not available on this device.")
        case "job-identity-or-payload-mismatch":
            String(localized: "The resident daemon's answer did not match this transfer job, so the result was not trusted.")
        // Estate lifecycle (contract reasonCodes; semantics per
        // CommunityEstateLifecycleCoordinator's endpoint guards and
        // its refusalState mapping for errors when opening an estate).
        case "estate-missing":
            String(localized: "No estate exists where the resident daemon expected one.")
        case "estate-corrupt":
            String(localized: "The estate's data failed an integrity check and needs recovery before it can open.")
        case "estate-incompatible":
            String(localized: "The estate's version is not compatible with this app.")
        case "estate-key-missing":
            String(localized: "The estate's encryption key is missing, so the estate cannot be opened.")
        case "posture-mismatch":
            String(localized: "The estate's settings and its file disagree about encryption, so the resident daemon did not open it. Nothing was changed.")
        case "format-unsupported":
            String(localized: "The resident daemon cannot open the estate's format: it was written by a newer version of mootx01, or in a format older than this version can upgrade.")
        case "migration-required":
            String(localized: "The estate must be migrated before it can open.")
        case "migration-interrupted":
            String(localized: "The estate migration was interrupted and cannot continue right now.")
        case "operation-cancelled":
            String(localized: "The operation was cancelled before it finished.")
        case "authority-insufficient":
            String(localized: "This operation requires an authority the resident daemon does not currently hold.")
        case "action-refused":
            String(localized: "The resident daemon refused this request because it is not valid for the estate's current state.")
        // App-synthesized condition: the setup receipt names a different
        // estate than the authenticated daemon connection
        // (CommunityAppModel.start's identity check).
        case "estate-identity-mismatch":
            String(localized: "This app and the resident daemon are showing different estates. Reconnect to verify the estate again.")
        // Review duplicate resolution refusals (semantics per
        // CommunityReviewCoordinator.resolveDuplicate: no older copy was
        // removed; any copy kept as ever accepted (S-3) reports the first
        // code, otherwise every older copy was outside the caller's unlock).
        case "ever-accepted":
            String(localized: "Nothing was removed. At least one older copy was kept because it was accepted before, and an accepted record is kept rather than erased.")
        case "above-unlock":
            String(localized: "Nothing was removed. The older copies are outside what the current unlock lets this review change.")
        // App-side review wire-adapter conditions (DaemonReviewCenterPort:
        // a structurally valid response missing required fields, or a
        // session for a different review kind than requested).
        case "incomplete-daemon-response":
            String(localized: "The resident daemon's response was missing required information.")
        case "session-kind-mismatch":
            String(localized: "The resident daemon returned a different review session than the one requested.")
        // Cross-surface daemon conditions.
        case "unexpected-failure":
            String(localized: "The resident daemon encountered an unexpected internal failure.")
        case "daemon-blocked":
            String(localized: "The resident daemon is blocked and cannot complete this operation.")
        case "daemon-refused":
            String(localized: "The resident daemon refused the request without giving a specific reason.")
        case "daemon-result-ambiguous":
            String(localized: "The connection ended before the app received the result. The operation may already be complete; check your estate before trying again.")
        // App-side wire-adapter conditions (unreachable daemon or a response
        // that failed strict parsing — the adapters never guess a cause).
        case "daemon-unavailable", "daemon-unavailable-or-malformed",
             "daemon-call-failed", "malformed-daemon-response":
            String(localized: "The resident daemon could not be reached, or its response could not be understood.")
        default:
            nil
        }
    }
}
