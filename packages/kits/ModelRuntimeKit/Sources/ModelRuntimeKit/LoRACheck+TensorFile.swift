extension LoRACheck {
    public static func checkTensorFile(_ file: LoRATensorFile, against manifest: LoRAAdapterManifest) throws(LoRARefusal) {
        let adapter = manifest.adapterID
        try checkNames(adapter: adapter, expected: Set(manifest.tensors.map(\.name)), found: Set(file.tensors.keys))
        for spec in manifest.tensors {
            guard spec.dtype == LoRAInputSpec.float16 else {
                throw .unsupportedDType(adapter: adapter, tensor: spec.name, dtype: spec.dtype)
            }
            if let shape = file.tensors[spec.name]?.shape, shape != spec.shape {
                throw .shapeMismatch(adapter: adapter, tensor: spec.name, expected: spec.shape, found: shape)
            }
        }
    }
}
