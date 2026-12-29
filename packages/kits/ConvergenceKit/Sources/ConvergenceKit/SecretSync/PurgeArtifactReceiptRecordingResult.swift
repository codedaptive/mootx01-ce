import Foundation

/// Idempotent result of recording one artifact-category receipt.
public enum PurgeArtifactReceiptRecordingResult: Sendable, Hashable {
    case recorded
    case alreadyRecorded(PurgeArtifactCategoryReceipt)
}
