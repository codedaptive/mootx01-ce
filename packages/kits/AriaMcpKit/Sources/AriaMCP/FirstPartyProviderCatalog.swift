import AriaMCPWire
import Foundation

/// The fixed operation contract for authenticated native applications.
///
/// This is deliberately separate from `AriaV2SelectedCatalog`: public MCP
/// selection may change with build capabilities, while a native application's
/// capture/read contract must remain independently versioned.  The authenticated
/// composition root supplies the selected estate and caller context; neither is
/// accepted from this catalog's tool arguments.
public enum FirstPartyProviderCatalog {
    private static let header = AriaCatalog.firstPartyLane.header
    private static let admittedOlder = AriaCatalogLane.required(header, "admitted_older", \.arrayValue)

    public static let providerName = AriaCatalogLane.required(header, "provider_name", \.stringValue)
    public static let contractVersion = AriaCatalogLane.required(header, "contract_version", \.stringValue)
    public static let previousContractVersion = olderTuple(0, "contract_version")
    public static let previousCapabilityDigest = olderTuple(0, "capability_digest")
    public static let priorContractVersion = olderTuple(1, "contract_version")
    public static let priorCapabilityDigest = olderTuple(1, "capability_digest")
    public static let legacyContractVersion = olderTuple(2, "contract_version")
    public static let legacyCapabilityDigest = olderTuple(2, "capability_digest")
    public static let supportedARIAVersion = AriaCatalogLane.required(header, "aria_supported_version", \.stringValue)
    static let reviewIntroducedVersion = "1.3.0"
    static let exportableIntroducedVersion = "1.2.0"
    static let additionsIntroducedVersion = "1.1.0"
    public static let capabilities = AriaCatalogLane.required(header, "capabilities") {
        $0.arrayValue?.compactMap(\.stringValue)
    }
    public static let descriptors = AriaCatalog.firstPartyLane.descriptors

    /// A registry has no public-build or environment inputs.  The fixed
    /// first-party lane is the only selection context for this contract.
    public static let registry: AriaV2EffectiveRegistry = try! .init(
        descriptors: descriptors,
        inputs: .init(
            buildID: "first-party-provider-contract-" + contractVersion.split(separator: ".").prefix(2).joined(separator: "."),
            lane: .firstParty,
            capabilities: []
        )
    )

    public static let capabilityDigest: String = try! AriaV2CapabilityDigest.digest(registry: registry)

    public static var projectedTools: [ProjectedTool] {
        registry.projectedTools
    }

    public static var discovery: FirstPartyProviderDiscovery {
        .init(
            providerName: providerName,
            contractVersion: contractVersion,
            ariaSupportedVersion: supportedARIAVersion,
            capabilities: capabilities,
            capabilityDigest: capabilityDigest
        )
    }

    private static func olderTuple(_ index: Int, _ field: String) -> String {
        AriaCatalogLane.required(
            AriaCatalogLane.required(admittedOlder[index], "admitted_older", \.objectValue), field, \.stringValue
        )
    }
}
