func tinyPrefillInputs(tokens: [Int32], length: Int) -> (inputIDs: [Int32], mask: [Int32], position: Int32) {
    (tokens + Array(repeating: 0, count: length - tokens.count),
     tinyStepMask(position: tokens.count, capacity: length),
     Int32(tokens.count - 1))
}
