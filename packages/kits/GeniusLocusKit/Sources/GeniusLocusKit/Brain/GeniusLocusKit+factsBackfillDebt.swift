extension GeniusLocusKit {
    func factsBackfillDebt(_ handle: EstateHandle) -> Int {
        factsBackfillCursors[handle] == nil ? 0 : 1
    }
}
