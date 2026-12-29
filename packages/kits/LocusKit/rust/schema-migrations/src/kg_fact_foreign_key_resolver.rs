use uuid::Uuid;

pub trait KGFactForeignKeyResolver {
    fn lineage_id(&self, stable_source_key: &str) -> Uuid;
}

impl<F: Fn(&str) -> Uuid> KGFactForeignKeyResolver for F {
    fn lineage_id(&self, stable_source_key: &str) -> Uuid {
        self(stable_source_key)
    }
}
