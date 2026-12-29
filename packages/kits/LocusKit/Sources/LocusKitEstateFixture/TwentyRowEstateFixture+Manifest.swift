import Foundation
import MootProductIdentity
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

extension TwentyRowEstateFixture {

    // MARK: - Manifest

    /// What `generate(at:)` produced. Consumers assert against these values
    /// rather than hardcoding 20/6/2, so changing the fixture's size does not
    /// silently invalidate a test that meant "all of them".
    public struct Manifest: Sendable, Equatable {
        /// Where the estate file was written.
        public let estateURL: URL
        /// Total drawers captured.
        public let drawerCount: Int
        /// Knowledge-graph facts captured, each with a `sourceDrawerID`.
        public let factCount: Int
        /// Tunnels captured.
        public let tunnelCount: Int
        /// Distinct wing display names used.
        public let wings: [String]
        /// Distinct room display names used.
        public let rooms: [String]
        /// Drawer id at each PROVENANCE sensitivity tier. Exactly one entry per
        /// tier, which is what lets a gate test pick "the restricted one"
        /// without scanning.
        public let drawerIDsByProvenanceTier: [Sensitivity: String]
        /// Every drawer id, in capture order.
        public let drawerIDs: [String]
        /// Fact ids, in capture order.
        public let factIDs: [String]
        /// Tunnel ids, in capture order.
        public let tunnelIDs: [String]
        /// The id of the tunnel carrying the `precedes` label.
        public let precedesTunnelID: String
    }
}
