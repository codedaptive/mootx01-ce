import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateLib

// MARK: - Embedding model sentinel for dataset handles

/// Sentinel embeddingModelID for dataset handle drawers.
///
/// Dataset handles carry no vector embedding — there is no content blob
/// to embed. The sentinel satisfies `DrawerStore.addDrawer`'s non-empty
/// validation while making the intent explicit at the storage layer.
/// The SynapseKit encode pipeline skips drawers whose embeddingModelID
/// does not match a registered model, so no embedding is generated.
public let datasetHandleEmbeddingModelID = "dataset-handle"
