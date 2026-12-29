enum NuExtractPrefillShape {
    static let defaultTokens = 1024

    static func resolve(receipt: Int?, inputShape: [Int]?) -> Int {
        if let receipt { return receipt }
        guard let inputShape, inputShape.count == 2, inputShape[0] == 1, inputShape[1] > 0 else { return defaultTokens }
        return inputShape[1]
    }
}
