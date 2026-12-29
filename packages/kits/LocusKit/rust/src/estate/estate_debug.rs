use super::Estate;

impl std::fmt::Debug for Estate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Estate")
            .field("estate_uuid", &self.estate_uuid)
            .finish_non_exhaustive()
    }
}
