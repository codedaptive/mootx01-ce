/// The `extend_b` inputs for `tokens` at `start` with chunk length `length`
/// over a cache of `capacity` positions: the ids right-padded with 0 to
/// `length`, the cache mask admitting positions `< start` (`tinyStepMask` at
/// `start`), and `position`, the last real token's index within the chunk,
/// whose logits pick the next token.
func tinyExtendInputs(tokens: [Int32], start: Int, length: Int, capacity: Int)
    -> (inputIDs: [Int32], mask: [Int32], start: Int32, position: Int32) {
    precondition(!tokens.isEmpty && tokens.count <= length && start + length <= capacity)
    var ids = [Int32](repeating: 0, count: length)
    for index in tokens.indices { ids[index] = tokens[index] }
    return (ids, tinyStepMask(position: start, capacity: capacity), Int32(start), Int32(tokens.count - 1))
}
