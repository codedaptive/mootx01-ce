import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// The default of each coordinator's `wingLexiconBudget`, the largest
    /// admitted cohort a wing lexicon is built for. The duty runs a wing of 3
    /// to the budget's sources; the census reports a larger wing as
    /// `budgetExceeded`, and the import tail skips and reports it the same way.
    public static let wingLexiconMaxDocuments = 4_096
}
