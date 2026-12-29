use super::{FactQualificationRequest, FactQualificationResult};
use crate::FactExtractionError;

pub trait FactQualifier: Send + Sync {
    fn execution_identity(&self) -> Option<String> { None }
    fn package_id(&self) -> &str;
    fn provider_recipe_id(&self) -> &str;
    fn task_recipe_id(&self) -> &str;
    fn qualify(&self, request: &FactQualificationRequest)
        -> Result<FactQualificationResult, FactExtractionError>;
    fn template_catalog_id(&self) -> Option<&str> { None }
    /// Return focused template choices alongside the same classification pass.
    /// Existing broad qualifiers retain the full recipe for each selected shape.
    fn qualify_templates(&self, request: &FactQualificationRequest)
        -> Result<(FactQualificationResult, Option<Vec<String>>), FactExtractionError> {
        self.qualify(request).map(|result|(result,None))
    }
}
