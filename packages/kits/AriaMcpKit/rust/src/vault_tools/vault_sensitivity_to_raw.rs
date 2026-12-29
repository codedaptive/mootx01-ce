/// Convert a frontmatter `sensitivity` label string to the raw i64 used by
/// `capture_dataset_handle`.
///
/// DrawerMapping omits the `sensitivity` key for Normal — absence maps to 0.
/// Raw values: Normal=0, Elevated=16, Restricted=32, Secret=48.
pub(super) fn vault_sensitivity_to_raw(label: Option<&str>) -> i64 {
    match label {
        Some("elevated") => 16,
        Some("restricted") => 32,
        Some("secret") => 48,
        _ => 0, // Normal (also: absent key)
    }
}
