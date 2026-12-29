public enum LoRAPrefillLength {
    public static func read(inputShape: [Int]) throws(LoRARefusal) -> Int {
        guard let length = inputShape.last, length > 0 else {
            throw .malformedBaseManifest(reason: "prefill length is not a positive static value in \(inputShape)")
        }
        return length
    }
}
