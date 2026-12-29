// GeniusLocusKit+dutyLimits.swift — install and read an estate's DutyLimits
// (GENIUSLOCUSKIT_SPEC § DUTY_LIFECYCLE).

import ContextDistillLib
import Foundation
import MootProductIdentity

public extension GeniusLocusKit {
    /// Install the limits for `handle`. Absent, `DutyLimits()` applies.
    func configureDutyLimits(_ limits: DutyLimits, for handle: EstateHandle) {
        dutyLimitsByHandle[handle] = limits
    }

    /// The limits in force for `handle`.
    func dutyLimits(for handle: EstateHandle) -> DutyLimits {
        dutyLimitsByHandle[handle] ?? DutyLimits()
    }
}
