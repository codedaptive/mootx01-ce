public enum LoRACheck {
    public static func check(_ manifest: LoRAAdapterManifest, against base: LoRABaseManifest) throws(LoRARefusal) {
        let adapter = manifest.adapterID
        guard manifest.baseCheckpointSHA256 == base.checkpointSHA256 else {
            throw .baseChecksumMismatch(adapter: adapter, expected: base.checkpointSHA256,
                                        found: manifest.baseCheckpointSHA256)
        }
        guard manifest.projections == base.projections else {
            throw .projectionListMismatch(adapter: adapter, expected: base.projections, found: manifest.projections)
        }
        let expected = base.adapterInputs.map(\.name)
        let found = manifest.tensors.map(\.name)
        try checkNames(adapter: adapter, expected: Set(expected), found: Set(found))
        guard expected == found else {
            throw .malformedManifest(adapter: adapter, reason: "tensors are not in feed order")
        }
        for (input, tensor) in zip(base.adapterInputs, manifest.tensors) {
            for dtype in [input.dtype, tensor.dtype] where dtype != LoRAInputSpec.float16 {
                throw .unsupportedDType(adapter: adapter, tensor: input.name, dtype: dtype)
            }
            guard tensor.shape == input.shape else {
                throw .shapeMismatch(adapter: adapter, tensor: input.name, expected: input.shape, found: tensor.shape)
            }
        }
        for input in base.adapterInputs {
            guard (input.role == .a ? input.shape.first : input.shape.last) == manifest.rank else {
                throw .rankMismatch(adapter: adapter, tensor: input.name, rank: manifest.rank)
            }
        }
    }
}
