use super::PalacePump;

impl PalacePump {
    /// Build a pump with the given per-item pacing delay. Zero = drain
    /// as fast as the server accepts.
    pub fn new(delay_per_item: std::time::Duration) -> Self {
        Self { delay_per_item }
    }
}
