import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The static limits and pooling mode a GLiClass finder member runs under, as
/// its `member_manifest.json` states them (`max_labels`, `sequence_length`,
/// `temperature`, `class_token_pooling`).
public struct GliclassRuntimeShape: Sendable, Equatable {
    /// Label rows the exported graph pools; requests may use fewer.
    public let labelCapacity: Int
    /// Token positions per window, specials and label block included.
    public let sequenceLength: Int
    /// Logits are divided by this before the sigmoid (1 leaves them as trained).
    public let temperature: Double
    /// The pooling operation applied to every label span.
    public let classTokenPooling: GliclassClassTokenPooling
    /// Creates a runtime shape with an explicitly selected pooling mode.
    public init(labelCapacity: Int, sequenceLength: Int, temperature: Double, classTokenPooling: GliclassClassTokenPooling) {
        self.labelCapacity = labelCapacity; self.sequenceLength = sequenceLength; self.temperature = temperature
        self.classTokenPooling = classTokenPooling
    }

    public static func forPackage(_ descriptor: ModelPackageDescriptor, runtime: String) throws -> GliclassRuntimeShape {
        try GliclassMemberManifest.forPackage(descriptor, runtime: runtime).shape
    }
}
