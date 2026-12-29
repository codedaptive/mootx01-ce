import Foundation

/// The parsed result of a `get_drawer` fetch: the drawer id MemPalace echoes
/// and its full verbatim content. Both present in a successful fetch.
public struct PalaceFetchedDrawer: Sendable, Equatable {
    /// The drawer id (echoed by `get_drawer`).
    public let drawerID: String
    /// The full verbatim content as stored (the envelope-bearing string the
    /// pump wrote).
    public let content: String

    public init(drawerID: String, content: String) {
        self.drawerID = drawerID
        self.content = content
    }
}
