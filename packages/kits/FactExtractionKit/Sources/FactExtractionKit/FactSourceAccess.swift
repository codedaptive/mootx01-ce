import Foundation

/// The access posture of the source a candidate came from: what a judge
/// needs to decide whether the source's text may leave the device. Built by
/// the host from the source drawer's adjective bits (sensitivity at bits
/// 6-11, exportability at bits 12-17), its capture-time provenance
/// sensitivity (provenance bits 30-35) and whether it is vault-class
/// (operational bit 30 or LocusKit's vault-import rule); FactExtractionKit
/// reads the values, never the bitmaps. Rust twin: `fact_extraction_kit::FactSourceAccess`.
public struct FactSourceAccess: Equatable, Hashable, Sendable {
    /// The adjective sensitivity raw value: 0 normal, 16 elevated, 32
    /// restricted (the private tier), 48 secret.
    public let sensitivity: Int
    /// The adjective exportability raw value: 0 private (the default), 32
    /// public.
    public let exportability: Int
    /// The sensitivity recorded at capture (provenance bits 30-35), the same
    /// raw values as `sensitivity`. Independent of the adjective value, which
    /// can be changed after capture, so a source captured secret and later
    /// relabelled normal still stays on the device; every other gate that lets
    /// drawer text out reads it too.
    public let provenanceSensitivity: Int
    /// Whether the source is vault-class: the host sets it when LocusKit's
    /// vault-class flag (operational bit 30, `Drawer.isVaultClass`), which
    /// vault import writes on every drawer it captures, is set or when the
    /// drawer matches LocusKit's vault-import rule
    /// (`Drawer.matchesVaultImportRule`), so an unmarked vault drawer counts
    /// too. Vault text is never sent to Jev.
    public let vaultClass: Bool

    /// A posture over the four values.
    public init(sensitivity: Int, exportability: Int, provenanceSensitivity: Int, vaultClass: Bool) {
        self.sensitivity = sensitivity
        self.exportability = exportability
        self.provenanceSensitivity = provenanceSensitivity
        self.vaultClass = vaultClass
    }

    /// The posture of a request built without a source: nothing may leave.
    public static let localOnly = FactSourceAccess(sensitivity: 48, exportability: 0, provenanceSensitivity: 48,
                                                   vaultClass: true)

    /// Whether text from this source may be sent off the device: exportable
    /// (public), both the adjective and the capture-time sensitivity in the
    /// normal tier (normal or elevated; any other raw value, including one
    /// between the tiers, is not) and not vault-class.
    public var permitsLeavingDevice: Bool {
        exportability == 32 && Self.normalTier(sensitivity) && Self.normalTier(provenanceSensitivity) && !vaultClass
    }

    /// Whether a raw sensitivity value is normal (0) or elevated (16).
    private static func normalTier(_ raw: Int) -> Bool { raw == 0 || raw == 16 }
}
