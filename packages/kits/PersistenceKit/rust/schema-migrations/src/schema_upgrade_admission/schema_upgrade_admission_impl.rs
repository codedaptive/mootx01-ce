use super::SchemaUpgradeAdmission;

impl SchemaUpgradeAdmission {
    pub(crate) const fn new() -> Self {
        Self { _sealed: () }
    }
}
