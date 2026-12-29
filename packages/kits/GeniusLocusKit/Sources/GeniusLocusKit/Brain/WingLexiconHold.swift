/// A wing-lexicon refusal held until the wing's cohort revision or the budget changes.
struct WingLexiconHold: Sendable, Equatable {
    let revision: String
    let budget: Int
}
