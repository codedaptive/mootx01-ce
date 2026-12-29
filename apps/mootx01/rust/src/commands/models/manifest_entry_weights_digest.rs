use super::ManifestEntry;

impl ManifestEntry {
    pub fn weights_digest(&self) -> &str {
        self.weights_id.split_once('@').map_or("", |(_, digest)| digest)
    }
}
