import Foundation
import MootCommunityGateway

@MainActor
extension CommunityAppModel {
    public var isEstateReady: Bool {
        guard case .ready(let identity) = connectionState,
              case .daemon(let connectedEstateID, _) = identity,
              case .ready(let receipt) = setupModel.state else { return false }
        return bridge != nil && receipt.estate.id == connectedEstateID
    }

    public var status: String {
        switch connectionState {
        case .unavailable:
            return String(localized: "Resident daemon unavailable")
        case .starting:
            return String(localized: "Connecting to resident daemon…")
        case .shuttingDown:
            return String(localized: "Resident daemon is shutting down")
        case .migrating:
            return String(localized: "Estate migration in progress")
        case .recovering:
            return String(localized: "Estate recovery in progress")
        case .blocked(let reason):
            // The machine reason code passes through the closed human
            // mapping; the slug itself never reaches the status line (R-C1).
            return CommunityDaemonReason(code: reason).explanation
        case .ready:
            switch setupModel.state {
            case .checking:
                return String(localized: "Checking estate readiness…")
            case .needsCreation:
                return String(localized: "Estate setup required")
            case .chooseExisting:
                return String(localized: "Choose an existing estate")
            case .missingKey:
                return String(localized: "Estate key recovery required")
            case .corrupt:
                return String(localized: "Estate recovery required")
            case .incompatible:
                return String(localized: "Estate version is incompatible")
            case .migrationRequired, .migrating:
                return String(localized: "Estate migration required")
            case .cancelled:
                return String(localized: "Estate setup paused")
            case .blocked:
                return String(localized: "Estate setup blocked")
            case .ready:
                return String(localized: "Connected")
            }
        case .incompatible:
            return String(localized: "Daemon contract incompatible")
        case .authenticationFailed:
            return String(localized: "Daemon authentication failed")
        case .handshakeFailed:
            return String(localized: "Daemon identity check failed")
        case .updateDaemonRequired:
            return String(localized: "Daemon update required")
        case .updateAppRequired:
            return String(localized: "Application update required")
        }
    }

    /// Labeled technical detail for the blocked connection state: the exact
    /// machine reason code, rendered by the shell as a secondary, selectable
    /// line so support requests keep the daemon's precise word (R-C1).
    /// nil for every other state — they carry no wire reason.
    public var statusTechnicalDetail: String? {
        guard case .blocked(let reason) = connectionState else { return nil }
        return CommunityDaemonReason(code: reason).technicalDetail
    }
}
