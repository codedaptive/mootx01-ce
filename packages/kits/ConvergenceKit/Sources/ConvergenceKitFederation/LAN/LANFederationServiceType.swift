// LANFederationServiceType.swift — ConvergenceKitFederation
//
// The Bonjour/mDNS service type for Mootx01 federation discovery.

// MARK: - Service Type Constant

/// Bonjour/mDNS service type for Mootx01 federation discovery.
/// Both NWBrowser and NWListener use this string. The "_tcp" suffix is
/// required by the Bonjour specification; the OS appends ".local." internally.
/// `NSBonjourServices` in Info.plist must declare this service type for
/// iOS/macOS App Store compliance — see project.yml.
public let LANFederationServiceType = "_mootx01-fed._tcp"
