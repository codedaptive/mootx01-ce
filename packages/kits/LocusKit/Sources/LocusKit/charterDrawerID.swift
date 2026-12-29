import Foundation

/// Fixed drawer IDs for the seven default-wing charter hints, by position in
/// `defaultWings` (index 0 → …0001). Seed data carries well-known IDs so
/// charters are directly addressable and never take part in random-UUID
/// tie-breaks. A wing OUTSIDE the default roster (custom seeding) gets a
/// normal random UUID; only the seven canonical charters are pinned. The Rust
/// port derives the same IDs.
public func charterDrawerID(forWingIndex index: Int) -> String {
    String(format: "00000000-0000-0000-0000-%012X", index + 1)
}
