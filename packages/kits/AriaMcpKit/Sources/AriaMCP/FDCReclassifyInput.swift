import EideticLib

/// Input to the parallel classify pass — content and kind only, no mutable state.
struct FDCReclassifyInput: Sendable {
    let content: String
    let contentKind: EideticContentKind
}
