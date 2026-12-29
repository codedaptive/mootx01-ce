import Foundation

/// Type-distinct enrollment provenance decoded by transport without granting
/// or choosing the authority represented by either case.
public enum DeviceCredentialEnrollmentProvenance:
    Sendable,
    Codable,
    Hashable
{
    case trustedDevice(TrustedDeviceEnrollmentAuthority)
    case globalRecovery(GlobalRecoveryEnrollmentAuthority)
}
