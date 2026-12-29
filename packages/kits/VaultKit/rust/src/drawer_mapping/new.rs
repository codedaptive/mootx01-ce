use super::DrawerMapping;

impl DrawerMapping {
    pub fn new(added_by: impl Into<String>, embedding_model_id: impl Into<String>) -> Self {
        Self {
            added_by: added_by.into(),
            embedding_model_id: embedding_model_id.into(),
            fallback_udc: "000".to_owned(),
        }
    }
}
