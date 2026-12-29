import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public enum LatticeApplyDisposition: Sendable, Equatable { case applied, stale, refused }
