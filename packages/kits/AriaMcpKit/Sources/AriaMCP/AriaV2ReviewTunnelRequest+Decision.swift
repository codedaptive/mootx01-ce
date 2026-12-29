// The allowed spellings of a `moot_review_tunnel` decision, echoed in its refusal.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import SubstrateTypes

extension AriaV2ReviewTunnelRequest.Decision {
    static let all = ["accept", "endorse", "reject"]
}
