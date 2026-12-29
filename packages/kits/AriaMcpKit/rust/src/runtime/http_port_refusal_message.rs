use super::HttpPortRefusal;

impl HttpPortRefusal {
    /// Formats the fatal startup diagnostic for an invalid HTTP port.
    pub fn message(&self) -> String {
        format!(
            "{} fatal: MOOTX01_HTTP_PORT='{}' is not a valid TCP port (0–65535).",
            self.banner, self.value
        )
    }
}
