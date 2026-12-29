// CorpusContentEngineMode: the read-only report of a content engine's
// operating mode and index unit (S-589). Only the engine builds one, from the
// configuration it was opened with; callers read it through
// `CorpusContentEngine.engineMode`.

/// An engine's operating mode and index unit, as fixed when it was opened.
public struct CorpusContentEngineMode: Sendable, Equatable {
    /// Whether the engine is attached to an estate or standalone.
    public let mode: CorpusOperatingMode
    /// What one derived index entry covers: a whole content record (the only
    /// unit outside the `StandalonePassages` trait, which adds token passages).
    public let indexUnit: CorpusIndexUnitPolicy
}
