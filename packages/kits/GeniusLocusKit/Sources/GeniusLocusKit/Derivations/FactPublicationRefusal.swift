import Foundation

/// A fact publication refused because the source changed between inference
/// and publication. The fact duty counts it as that source's outcome, keeps
/// the source's extraction debt and re-runs inference on a later pass; it
/// never ends the batch.
public enum FactPublicationRefusal: Error, Sendable, Equatable {
    /// The source's access adjectives (outside the state field) or its
    /// provenance changed since inference.
    case sourceChangedDuringExtraction
    /// The per-source reason the duty records for this refusal.
    public static let reason = "source_changed_during_extraction"
}
