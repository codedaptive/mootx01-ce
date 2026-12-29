import Foundation
import SubstrateTypes

/// Feature-flag filter argument — alias for `DrawerFeatureFlags`
/// (bits 12–23 of `Drawer.operationalBitmap`). A filter matches when
/// any of the specified flags are set.
public typealias FeatureFlag = DrawerFeatureFlags
