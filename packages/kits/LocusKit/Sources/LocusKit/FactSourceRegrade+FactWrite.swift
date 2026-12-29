import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// What `write` did to one fact.
    enum FactWrite { case unchanged, regraded, demoted }
}
