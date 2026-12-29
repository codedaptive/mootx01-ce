import Foundation
import MootCommunityGateway

/// Human labels for the estates reported by the authenticated resident daemon.
enum CommunityHostedEstatesPresentation {
    /// Describes availability without exposing wire state names or unknown values.
    static func mountLabel(_ state: HostedEstateMountState) -> String {
        switch state {
        case .mounted:
            String(localized: "hosted.estates.mount.mounted", defaultValue: "Estate is open")
        case .quiesced:
            String(localized: "hosted.estates.mount.quiesced", defaultValue: "Requests are paused")
        case .draining:
            String(localized: "hosted.estates.mount.draining", defaultValue: "Finishing active requests")
        case .closed:
            String(localized: "hosted.estates.mount.closed", defaultValue: "Estate is closed")
        case .unmounted:
            String(localized: "hosted.estates.mount.unmounted", defaultValue: "Estate is not mounted")
        case .unrecognized:
            String(localized: "hosted.estates.mount.unknown", defaultValue: "Mount status unavailable")
        }
    }

    /// Describes background work without exposing wire state names or unknown values.
    static func dutyLabel(_ state: HostedEstateDutyState) -> String {
        switch state {
        case .notStarted:
            String(localized: "hosted.estates.duty.notstarted", defaultValue: "Background work has not started")
        case .starting:
            String(localized: "hosted.estates.duty.starting", defaultValue: "Background work is starting")
        case .running:
            String(localized: "hosted.estates.duty.running", defaultValue: "Background work is active")
        case .stopped:
            String(localized: "hosted.estates.duty.stopped", defaultValue: "Background work is stopped")
        case .unhosted:
            String(localized: "hosted.estates.duty.unhosted", defaultValue: "Background work is not hosted")
        case .unrecognized:
            String(localized: "hosted.estates.duty.unknown", defaultValue: "Background work status unavailable")
        }
    }

    /// The first estate in wire order is the daemon's default estate.
    static var defaultBadge: String {
        String(localized: "hosted.estates.default", defaultValue: "Default estate")
    }

    /// Combines the name and both human states, naming the default only when requested.
    static func rowAccessibilityLabel(_ estate: HostedEstate, isDefault: Bool) -> String {
        let mount = mountLabel(estate.mountState)
        let duty = dutyLabel(estate.dutyState)
        if isDefault {
            return String(
                localized: "hosted.estates.row.default",
                defaultValue: "\(estate.estateName), \(mount), \(duty), \(defaultBadge)"
            )
        }
        return String(
            localized: "hosted.estates.row",
            defaultValue: "\(estate.estateName), \(mount), \(duty)"
        )
    }
}
