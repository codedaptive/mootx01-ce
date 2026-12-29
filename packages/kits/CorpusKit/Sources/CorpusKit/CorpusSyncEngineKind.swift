/// Backend whose public initialization the standalone composition records.
/// The caller supplies the matching kind; engine identity is not inferred.
public enum CorpusSyncEngineKind: String, Sendable, Equatable, CaseIterable {
    case federation
    case cloudKit
}
