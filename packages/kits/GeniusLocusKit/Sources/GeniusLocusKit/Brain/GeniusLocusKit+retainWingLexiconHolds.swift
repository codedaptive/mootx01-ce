import Foundation

extension GeniusLocusKit {
    /// Keep only the wing-lexicon holds whose wing is still owed at the revision it was held at.
    func retainWingLexiconHolds(_ owed: [String: String], in handle: EstateHandle) {
        guard registry[handle] != nil, var census = dutyCensusByHandle[handle] else { return }
        census.wingLexiconHolds = census.wingLexiconHolds.filter { wing, hold in hold.revision == owed[wing] }
        dutyCensusByHandle[handle] = census
    }
}
