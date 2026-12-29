import Foundation
import GeniusLocusKit
import LocusKit

/// Direct provider over the public GeniusLocusKit and LocusKit surfaces.
public struct AriaV2GeniusLocusKnowledgeJournalBackend: AriaV2KnowledgeJournalBackend {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle

    public init(kit: GeniusLocusKit, handle: EstateHandle) {
        self.kit = kit
        self.handle = handle
    }

    func validateEstate(_ requested: UUID?, context: AriaV2MemoryOperationContext) throws {
        guard requested == nil || requested == context.estateID,
              context.estateID == handle.estateUUID else {
            throw AriaV2KnowledgeJournalRequest.invalid(path: "estate_id", message: "The requested estate is not available to this caller.")
        }
    }
}
