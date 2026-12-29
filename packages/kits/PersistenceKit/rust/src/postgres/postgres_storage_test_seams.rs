use super::*;

impl PostgresStorage {
    #[cfg(feature = "test-support")]
    pub fn registered_schema_for_test(&self) -> Option<SchemaDeclaration> {
        self.schema.lock().unwrap_or_else(std::sync::PoisonError::into_inner).schema.clone()
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn set_skip_summary_sink(&self, sink: Option<Arc<dyn Fn(&str) + Send + Sync>>) {
        *self.skip_summary_sink.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = sink;
    }
}
