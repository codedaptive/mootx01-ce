// Gate proof for the default ensemble: CorpusEnsemble.defaultEnsemble() holds
// only the RI model. The LSA lane's ranking proof is in LSAFloatNearestTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders

// MARK: - Default ensemble composition

@Suite("Default ensemble is exactly RI", .scratchDirectory)
struct DefaultEnsembleCompositionTests {

    /// INTERFACE:1684, :2260; twin: default_ensemble_recall_payoff_tests.rs:39.
    @Test func defaultEnsembleProviderVersion() {
        #expect(CorpusEnsemble.defaultEnsemble().map { $0.makeProvider().modelVersion } == ["1.1.0"])
    }

    @Test("default ensemble retains RI; wing LSA is maintained by GLK")
    func defaultEnsembleKeepsRIOnly() {
        let modelIDs = CorpusEnsemble.defaultEnsemble().map { $0.makeProvider().modelID }
        #expect(modelIDs == ["random-indexing-v1"])
    }

}
