import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateLib

/// Embedding model ID stamped on all drawers created via the VaultKit
/// import path (JsonImportBridge, PalaceBridge, DrawerMapping). Drawers
/// with this ID carry no vector embedding — the import path does not run
/// the encode pipeline. It is the single source of truth for import writers.
public let importEmbeddingModelID = "vaultkit-noembed-v1"
