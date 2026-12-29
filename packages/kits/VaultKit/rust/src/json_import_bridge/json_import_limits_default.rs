use super::JsonImportLimits;

impl Default for JsonImportLimits {
    fn default() -> Self {
        Self {
            max_seed_file_bytes: 512 * 1024 * 1024,
            max_rows: 2_000_000,
        }
    }
}
