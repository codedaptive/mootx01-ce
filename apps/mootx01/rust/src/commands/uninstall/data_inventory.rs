use std::path::{Path, PathBuf};

/// One-line inventory of what the uninstall confirmation destroys, so the
/// user knows before typing yes. `None` when there is no user data worth
/// prompting about. The caller passes the catalog's view: the default
/// estate's database file and the named estates' database files; an estate
/// counts only when its database file exists. Pure over the filesystem.
pub(crate) fn data_inventory(
    default_database: Option<&Path>,
    named_databases: &[PathBuf],
    configuration: &Path,
) -> Option<String> {
    if !configuration.exists() {
        return None;
    }
    let default_estate = default_database.map(|p| p.exists()).unwrap_or(false);
    let named = named_databases.iter().filter(|p| p.exists()).count();
    let mgr = configuration.join("moot-mgr").join("stats.sqlite").exists();
    if !default_estate && named == 0 && !mgr {
        return None;
    }
    let mut parts: Vec<String> = Vec::new();
    if default_estate {
        parts.push("the default estate database".into());
    }
    if named > 0 {
        parts.push(format!("{named} named estate(s)"));
    }
    if mgr {
        parts.push("the moot-mgr history database".into());
    }
    Some(parts.join(", "))
}
