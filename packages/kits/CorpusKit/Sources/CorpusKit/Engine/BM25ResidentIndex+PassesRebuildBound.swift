extension BM25ResidentIndex {
    var passesRebuildBound: Bool {
        overlayDocumentCount + tombstoneCount > max(bm25RebuildBoundFloor, main.numDocs / 10)
    }
}
