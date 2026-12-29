import Foundation
import SubstrateTypes

/// Wing identifier — top-level namespace within the estate.
/// Free-form String; wing and room names are resolved through the node tree
/// via `DrawerStore.resolveNodeNames`.
public typealias WingID = String
