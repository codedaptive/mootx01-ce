// describeThrown.swift
//
// The printable form of a thrown error that CommunitySourceEstateAccessCipherCheckTests.swift and
// CommunitySourceEstateAccessOpenRoutingTests.swift share.

/// A printable form of what a call threw, or a note that nothing was thrown.
func describeThrown(_ thrown: (any Error)?) -> String {
    thrown.map { String(describing: $0) } ?? "no error (the call returned)"
}
