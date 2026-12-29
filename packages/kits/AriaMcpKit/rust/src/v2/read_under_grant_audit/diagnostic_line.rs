use uuid::Uuid;

/// The stderr line for one failed audit, every id lowercase, `none` when the
/// grant has no id.
pub fn diagnostic_line(estate: Uuid, drawer: &str, grant: Option<Uuid>) -> String {
    let grant = grant.map_or_else(|| "none".to_owned(), |id| id.to_string());
    format!(
        "[aria-mcp] sensitivity read-under-grant audit failed: estate={estate} drawer={} grant={grant}",
        drawer.to_lowercase()
    )
}
