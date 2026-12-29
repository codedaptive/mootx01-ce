use std::path::Path;

pub(crate) fn runs_inside(text: &str, dir: &Path) -> bool {
    let dir = folded(&dir.to_string_lossy());
    folded(text).contains(&format!("{}/", dir.trim_end_matches('/')))
}

fn folded(text: &str) -> String {
    text.replace('\\', "/").to_ascii_lowercase()
}

#[cfg(test)]
#[path = "runs_inside_tests.rs"]
mod tests;
