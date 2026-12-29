//! Strips a leading UTF-8 BOM.

/// Strip a leading UTF-8 BOM (`\u{FEFF}`) if present. Some editors and Windows
/// tools — notably Windows PowerShell 5.1's `Set-Content -Encoding UTF8` —
/// prepend a BOM. serde_json, toml, and the YAML line probes all treat it as a
/// stray leading character (`str::trim` does NOT remove it — U+FEFF is not
/// Unicode White_Space), so every config reader strips it before parsing.
pub(crate) fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}
