use super::*;

pub trait FactCoverageResolver: Send + Sync {
    fn resolve(&self, query: &FactQuery) -> Result<FactCoverage, String>;
}
