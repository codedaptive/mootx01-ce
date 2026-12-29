import Foundation
import SubstrateTypes
import LocusKit

/// Drawer re-export so the public `capture` and `recall` return
/// types are nameable through the GLK module alone. Without this
/// typealias a caller using only `import GeniusLocusKit` could
/// invoke the verbs but not bind their results to a named type,
/// breaking the file's stated "single import" promise.
public typealias Drawer = LocusKit.Drawer
