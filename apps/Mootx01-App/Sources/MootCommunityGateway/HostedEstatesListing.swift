/// A complete hosted-estates snapshot in the daemon's wire order.
public struct HostedEstatesListing: Sendable, Equatable {
    /// All listed estates, including closed estates, in wire order.
    public let estates: [HostedEstate]

    /// The default estate, identified by its first position rather than a flag.
    public var defaultEstate: HostedEstate? { estates.first }

    /// Create a listing without sorting or filtering its estates.
    public init(estates: [HostedEstate]) {
        self.estates = estates
    }
}
