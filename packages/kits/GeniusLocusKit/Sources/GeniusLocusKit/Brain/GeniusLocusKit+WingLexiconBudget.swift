extension GeniusLocusKit {
    func setWingLexiconBudgetForTests(_ documents: Int) {
        precondition(documents >= 3, "wing-lexicon budget must be at least 3 (the duty's range is 3...budget)")
        wingLexiconBudget = documents
        for handle in dutyCensusByHandle.keys {
            dutyCensusByHandle[handle]?.dirty.insert(.wingLexicon)
        }
    }
}
