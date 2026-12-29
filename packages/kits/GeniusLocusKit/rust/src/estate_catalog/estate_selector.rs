// EstateSelector: the split of a `--db <value>` into path and name.

use std::path::PathBuf;

use moot_product_identity::storage as identity;

use super::EstateCatalog;
use super::EstateCatalogError;
use super::normalize;

/// The split of a `--db <value>` or `register <value>` argument into the
/// path before the last component and the name that is the last component.
/// `~` expands; a relative pathname is relative to the working directory.
/// A value with no separator has no path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateSelector {
    pub name: String,
    pub path: Option<PathBuf>,
}

impl EstateSelector {
    pub fn parse(value: &str) -> Result<Self, EstateCatalogError> {
        let invalid = || EstateCatalogError::InvalidName(value.to_string());
        let expanded = expand_tilde(value);
        let trimmed = if expanded.len() > 1 && expanded.ends_with(is_separator) {
            &expanded[..expanded.len() - 1]
        } else {
            expanded.as_str()
        };
        if trimmed.is_empty() {
            return Err(invalid());
        }
        match trimmed.rfind(is_separator) {
            Some(slash) => {
                let name = &trimmed[slash + 1..];
                let dir = &trimmed[..slash];
                if !EstateCatalog::is_valid_name(name) {
                    return Err(invalid());
                }
                // A leading separator alone is the root; a relative pathname
                // is relative to the working directory.
                let base = if dir.is_empty() { PathBuf::from(std::path::MAIN_SEPARATOR.to_string()) } else { PathBuf::from(dir) };
                let base = if base.is_absolute() {
                    normalize(&base)
                } else {
                    normalize(&std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(base))
                };
                Ok(EstateSelector { name: name.to_string(), path: Some(base) })
            }
            None => {
                if !EstateCatalog::is_valid_name(trimmed) {
                    return Err(invalid());
                }
                Ok(EstateSelector { name: trimmed.to_string(), path: None })
            }
        }
    }

    /// `path/name/` when a path was given, none otherwise.
    pub fn directory(&self) -> Option<PathBuf> {
        self.path.as_ref().map(|p| normalize(&p.join(&self.name)))
    }
}

fn is_separator(c: char) -> bool {
    c == '/' || (cfg!(windows) && c == '\\')
}

/// `~` and `~/...` expand to the process home; anything else is unchanged.
fn expand_tilde(value: &str) -> String {
    if value == "~" {
        return identity::process_home().to_string_lossy().into_owned();
    }
    if let Some(rest) = value.strip_prefix("~/") {
        return identity::process_home().join(rest).to_string_lossy().into_owned();
    }
    value.to_string()
}
