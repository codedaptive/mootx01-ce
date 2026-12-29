import Foundation

/// Fixed filing instant for charter hint drawers (2000-01-01T00:00:00Z).
///
/// Charters are reference documentation, not recent memories: stamping them
/// with the provision wall-clock would make them the newest rows in every
/// fresh estate, so they would win recency contests against real user
/// memories, and two estates built from one recipe would rank differently.
/// A fixed past date removes both effects: charters never outrank genuinely
/// recent content, and the stamp is a constant. The Rust port uses the same
/// instant, so both ports write the same row.
public let charterSeedDate: Date = Date(timeIntervalSince1970: 946_684_800) // 2000-01-01T00:00:00Z
