use std::path::Path;

pub fn link_target_stays_in_lib(link_folder: &Path, target: &Path) -> bool {
    let text = target.to_string_lossy();
    let mut chars = text.chars();
    let rooted = match (chars.next(), chars.next()) {
        (None, _) | (Some('/' | '\\'), _) => true,
        (Some(first), Some(':')) => first.is_ascii_alphabetic(),
        _ => false,
    };
    if rooted || text.contains('\n') {
        return false;
    }
    let mut depth = link_folder.components().count();
    for part in text.split(['/', '\\']).filter(|part| !part.is_empty() && *part != ".") {
        if part == ".." {
            let Some(lower) = depth.checked_sub(1) else { return false };
            depth = lower;
        } else {
            depth += 1;
        }
    }
    true
}

#[cfg(test)]
#[path = "link_target_stays_in_lib_tests.rs"]
mod tests;
