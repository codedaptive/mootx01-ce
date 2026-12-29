// The GeniusLocusKit memory backend's capture (`moot_file_memory`).

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

extension AriaV2GeniusLocusMemoryBackend {
    public func file(_ request: AriaV2FileMemoryRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2MemoryRecord {
        try validateEstate(request.estateID, context: context)
        let frame = CaptureFrame(
            content: request.content,
            channel: .actuator,
            room: request.location,
            latticeAnchor: LatticeAnchor(udcCode: "000", udcFacets: nil, wikidataQID: nil, wikidataQidsSecondary: nil),
            addedBy: context.serverIdentity,
            embeddingModelID: "default",
            sensitivity: request.sensitivity.locusValue,
            kind: request.kind.locusValue,
            provenanceChannel: .mcpAgent,
            sourceType: .imported,
            eventTime: request.eventTime,
            exportability: request.exportability.locusValue,
            wing: request.wing ?? LocusKit.defaultWingName,
            subject: request.subject
        )
        let drawer = try await kit.capture(handle, frame, mode: request.impatient ? .impatient : .regular, now: context.now())
        return try await record(for: drawer, authorized: true)
    }
}
