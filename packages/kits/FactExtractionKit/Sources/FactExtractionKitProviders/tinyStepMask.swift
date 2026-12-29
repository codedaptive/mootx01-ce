/// The `decode_b` attention mask for a step at `position` over a cache of
/// `capacity` positions: 1 for every position before it, 0 for it and every
/// position after it. Positions past `position` may hold another prompt's
/// keys and values, so they stay closed.
func tinyStepMask(position: Int, capacity: Int) -> [Int32] {
    (0..<capacity).map { $0 < position ? 1 : 0 }
}
