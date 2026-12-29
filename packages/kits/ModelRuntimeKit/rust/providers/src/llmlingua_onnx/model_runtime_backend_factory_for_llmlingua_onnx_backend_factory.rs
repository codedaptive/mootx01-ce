use super::*;

impl ModelRuntimeBackendFactory for LLMLinguaOnnxBackendFactory {
    /// Loads through `load_placed` and writes the placement to stderr once.
    fn load(&self, descriptor: &ModelPackageDescriptor) -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
        self.load_placed(descriptor).map(|(backend, placement)| {
            eprintln!("mootx01: fact model {placement}");
            backend
        })
    }
}
