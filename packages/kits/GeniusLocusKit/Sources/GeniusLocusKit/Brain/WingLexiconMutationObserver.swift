import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

/// Makes one collect-then-fold session per source transaction.
struct WingLexiconMutationObserver: DrawerSourceMutationObserver {
    let store: WingLexiconStore
    func makeSession() -> any DrawerSourceMutationSession { WingLexiconMutationSession(store: store) }
}
