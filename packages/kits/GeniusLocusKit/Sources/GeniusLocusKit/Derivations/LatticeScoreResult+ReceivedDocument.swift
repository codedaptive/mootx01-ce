import LatticeLib

extension LatticeScoreResult: ReceivedDocument {
    static var receivedDocument: ReceivedJSON.Document { .latticeScore }
}
