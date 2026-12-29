import Foundation

public struct ResidentBaseLoadRecord: Sendable, Equatable {
    public static let advertisedMaximumInput = 2048

    public let kvMax: Int
    public let prefillInputLength: Int
    public let boundAdapterInputCount: Int
    public let boundAdapter: String
    public let advertisedMaximumInput: Int
    public let assets: [ResidentBaseAsset]
    public let runID: UUID

    public init(kvMax: Int, prefillInputLength: Int, boundAdapterInputCount: Int, boundAdapter: String,
                advertisedMaximumInput: Int, assets: [ResidentBaseAsset], runID: UUID) {
        self.kvMax = kvMax; self.prefillInputLength = prefillInputLength
        self.boundAdapterInputCount = boundAdapterInputCount; self.boundAdapter = boundAdapter
        self.advertisedMaximumInput = advertisedMaximumInput
        self.assets = assets; self.runID = runID
    }
}
