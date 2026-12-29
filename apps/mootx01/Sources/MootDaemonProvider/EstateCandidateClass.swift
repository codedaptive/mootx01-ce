/// The census candidate classes. These are the CLASS LABELS census output and
/// logs carry — never raw foreign paths.
public enum EstateCandidateClass: String, CaseIterable, Sendable, Equatable {
    /// Sandboxed Pro app-local `Application Support/mootx01/mootx01.sqlite`
    /// (inside the Pro app's own container).
    case sandboxedPro = "sandboxed-pro"
    /// Unsandboxed Community `Application Support/mootx01/mootx01.sqlite`.
    case community
    /// Swift CLI legacy `Application Support/com.mootx01.ce/estate.sqlite`.
    case swiftCE = "swift-ce"
    /// Rust CLI legacy `Application Support/ai.mootx01.ce` default.
    case rustCE = "rust-ce"
    /// The canonical App Group default estate.
    case canonical
}
