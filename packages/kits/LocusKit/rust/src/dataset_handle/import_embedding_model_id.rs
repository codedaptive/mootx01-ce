/// Embedding model ID stamped on all drawers created via the VaultKit
/// import path (JsonImportBridge, PalaceBridge, DrawerMapping). Drawers
/// with this ID carry no vector embedding — the import path does not run
/// the encode pipeline. Single source of truth for all import writers. The Swift
/// `importEmbeddingModelID` in `importEmbeddingModelID.swift` must hold the same value, so
/// both ports stamp the same id.
pub const IMPORT_EMBEDDING_MODEL_ID: &str = "vaultkit-noembed-v1";
