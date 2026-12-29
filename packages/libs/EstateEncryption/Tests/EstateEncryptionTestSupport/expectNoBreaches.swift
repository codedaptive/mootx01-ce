import Testing

/// Fails the test with every breach listed, or passes when there are none.
public func expectNoBreaches(_ breaches: [String]) {
    #expect(breaches.isEmpty, "\(breaches.count) breach(es):\n\(breaches.joined(separator: "\n"))")
}
