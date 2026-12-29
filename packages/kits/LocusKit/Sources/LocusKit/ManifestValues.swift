import Foundation

/// A typed, read-only snapshot of the estate manifest.
/// Obtained via `DrawerStore.readManifest()`.
/// Consumed by `Estate.manifest`.
/// Per spec § 5.9 and § 7.8.1.
public struct ManifestValues: Sendable {

    // MARK: Required fields

    public let manifestVersion: String
    public let schemaVersion: String
    public let estateUUID: String
    public let estateName: String
    public let ownerIdentifier: String
    public let latticeCitation: String
    public let frameworkProfile: String
    public let frameworkProfileDefinition: String  // raw JSON string
    public let zoomWindowLow: Int
    public let zoomWindowHigh: Int
    public let accessPosture: Int64        // bitmap
    public let provenanceDefaults: Int64   // bitmap
    public let activeStorageMode: Int64    // bitmap
    public let tablesPresent: String       // comma-separated
    public let createdAt: Date
    public let lastModified: Date
    public let bitmapLayoutVersion: String
    public let provenanceBitmapVersion: String

    // MARK: Optional fields (nil = absent / not configured)

    public let federationGroupID: String?
    public let miningPatternsHash: String?
    public let tinyModelID: String?
    public let tinyModelTrainingCorpusSize: Int?
    public let operationalBitmapLayouts: String?   // raw JSON string or nil

    /// The estate's Ed25519 public key as raw 32-byte data (decoded
    /// from the manifest's base64 TEXT), or nil on an estate opened
    /// before the identity keypair was generated.
    public let ed25519PublicKey: Data?

    /// Raw bytes of the plaintext private key field, decoded from the manifest
    /// when an estate's manifest holds one.
    ///
    /// This field is never populated by current code and is never used for
    /// signing. The private key lives in the Keychain and is accessed via
    /// `Estate.signingKey()`. This field is preserved in
    /// `DrawerStore.readManifest()` for backward read-compatibility only.
    public let ed25519PrivateKeyWrapped: Data?

    /// Memberwise initializer. The two Ed25519 fields default to nil so
    /// callers that seed a manifest without an identity keypair (e.g.
    /// `Estate.create` seeding tests) compile unchanged; the keypair is
    /// generated lazily at open.
    public init(
        manifestVersion: String,
        schemaVersion: String,
        estateUUID: String,
        estateName: String,
        ownerIdentifier: String,
        latticeCitation: String,
        frameworkProfile: String,
        frameworkProfileDefinition: String,
        zoomWindowLow: Int,
        zoomWindowHigh: Int,
        accessPosture: Int64,
        provenanceDefaults: Int64,
        activeStorageMode: Int64,
        tablesPresent: String,
        createdAt: Date,
        lastModified: Date,
        bitmapLayoutVersion: String,
        provenanceBitmapVersion: String,
        federationGroupID: String?,
        miningPatternsHash: String?,
        tinyModelID: String?,
        tinyModelTrainingCorpusSize: Int?,
        operationalBitmapLayouts: String?,
        ed25519PublicKey: Data? = nil,
        ed25519PrivateKeyWrapped: Data? = nil
    ) {
        self.manifestVersion = manifestVersion
        self.schemaVersion = schemaVersion
        self.estateUUID = estateUUID
        self.estateName = estateName
        self.ownerIdentifier = ownerIdentifier
        self.latticeCitation = latticeCitation
        self.frameworkProfile = frameworkProfile
        self.frameworkProfileDefinition = frameworkProfileDefinition
        self.zoomWindowLow = zoomWindowLow
        self.zoomWindowHigh = zoomWindowHigh
        self.accessPosture = accessPosture
        self.provenanceDefaults = provenanceDefaults
        self.activeStorageMode = activeStorageMode
        self.tablesPresent = tablesPresent
        self.createdAt = createdAt
        self.lastModified = lastModified
        self.bitmapLayoutVersion = bitmapLayoutVersion
        self.provenanceBitmapVersion = provenanceBitmapVersion
        self.federationGroupID = federationGroupID
        self.miningPatternsHash = miningPatternsHash
        self.tinyModelID = tinyModelID
        self.tinyModelTrainingCorpusSize = tinyModelTrainingCorpusSize
        self.operationalBitmapLayouts = operationalBitmapLayouts
        self.ed25519PublicKey = ed25519PublicKey
        self.ed25519PrivateKeyWrapped = ed25519PrivateKeyWrapped
    }
}
