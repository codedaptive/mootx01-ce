public enum LoRAGraphInputCheck {
    public static func check(_ base: LoRABaseManifest, inputs: [LoRAGraphInput],
                             graph: String) throws(LoRARefusal) {
        let byName = Dictionary(inputs.map { ($0.name, $0) }, uniquingKeysWith: { first, _ in first })
        for spec in base.adapterInputs {
            guard let input = byName[spec.name] else {
                throw .malformedBaseManifest(reason: "the \(graph) graph is missing adapter input \(spec.name)")
            }
            let prefix = "the \(graph) graph has adapter input \(spec.name)"
            guard input.shape == spec.shape else {
                throw .malformedBaseManifest(reason: "\(prefix) of shape \(input.shape); expected \(spec.shape)")
            }
            guard spec.dtype == LoRAInputSpec.float16, input.isFloat16 else {
                throw .malformedBaseManifest(reason: "\(prefix), which must be \(LoRAInputSpec.float16)")
            }
        }
    }
}
