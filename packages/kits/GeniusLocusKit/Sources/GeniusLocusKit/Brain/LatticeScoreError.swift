import Foundation
import LatticeLib
import LocusKit
import PersistenceKit
import SubstrateTypes

public enum LatticeScoreError: Error, Sendable { case invalidPolicy, invalidResult, unavailable }
